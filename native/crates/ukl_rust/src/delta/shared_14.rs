//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `clif_f16_side`.
pub(super) unsafe fn ia506212ae8d56a3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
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
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t32 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<2> = lo(t32);
		t17 = bsl_r(t19, t33, t17);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35 = t34 * x11;
	let t36 = x7 + t35;
	let t37 = if09668606600aa7b(l, lid0, live, t36, x8);
	let t38 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = lo(t38);
	let t39 = t34 * x10;
	x14 = x7 + t39;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t40: R<2> = lo(x15);
	x17 = cat_w(t40, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42 = clt_r(x19, x13);
		t41 = t41 & t42;
		if !any(&t41) { break; }
		let t43 = x14 + x19;
		let t44: R<2>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let t47 = words2(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = if09668606600aa7b(l, lid0, t41, t43, x8);
		}
		x20 = i7156d73922a7b8ca(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = x13 - x19;
		let t60 = splat(8u32);
		let t61 = cge_r(x23, t60);
		let mut t62 = Z4;
		let t63 = t41 & t61;
		let t64 = t41 & !t61;
		{
			t62 = bsl_w(t63, x22, t62);
		}
		{
			let t65 = t60 * x23;
			let t66: R<2> = lo(t65);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = bsl_w(t64, t69, t62);
		}
		let t70: R<2>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = words4(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = regs2(t73);
		} else {
			t70 = i4b09f1674e15d1ae(l, lid0, t41, t62);
		}
		let t76 = x18 + t70;
		x18 = bsl_r(t41, t76, x18);
		let t77 = t41 & live;
		x19 = x19 + t60;
	}
	x12 = x18;
	let t78 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<2> = R(core::array::from_fn(|r| vshlq_u32(t78[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t80 = splat(15u32);
	x24 = t79 & t80;
	let t81 = splat(1u32);
	let t82 = x10 - t81;
	let t83 = t34 * t82;
	let t84 = x7 + t83;
	let t85 = if09668606600aa7b(l, lid0, live, t84, x8);
	let t86 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = lo(t86);
	let t87 = x14 + x25;
	let t88 = x12 * x24;
	let t89 = t87 + t88;
	x26 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t90 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn ia5437d59422c5b55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<2>; 16], x4: u32, x5: u32, x6: u32) -> R<2> {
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
		i24194648bf26ce5b(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33 = x8 + t32;
		let t34 = x8 + t24;
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36 = t34 + t35;
		let t37 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ia54a9013a1cc19ff(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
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
				let t54 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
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
		let t59 = ld_u64(x0b as *const u8, t58, 32);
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
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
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
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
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
						let t113 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = ia06205cb649db67e(l, lid0, t99, t101, t103, t105, 4u32);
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
					let t119 = ld_u64(x0b as *const u8, t118, 32);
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

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia55bd3c1762dd6cb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ic227eeac31c379bc(l, lid0, live, x0, &mut (*x1), x3);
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
		let t5 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i27659de0b5698625(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i7156d73922a7b8ca(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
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
				let t41 = ia743c294800091de(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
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

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ia56642b7aee7f135(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ia6a69e7343edbd01(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 160);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(52u64 as usize) as *const u8, t3, 160);
	let t5 = tst_r(t4, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 160);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 160);
		let t13 = x1 - t12;
		let t14: R<4>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let t16 = words4(t10);
			let t17 = words2(t13);
			let t18 = words2(x2);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t14 = regs4(t19);
		} else {
			t14 = i1c5ec8f209decd30(l, lid0, t7, t10, t13, x2);
		}
		t6 = bsl_w(t7, t14, t6);
	}
	if any(&t8) {
		let t23 = ix_on(t8, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 160);
		let t25: R<4>;
		let t26 = bits(&t8);
		if t26.count_ones() <= 2 {
			let t27 = words4(t24);
			let t28 = words2(x1);
			let t29 = words2(x2);
			let mut t30 = [0u32; 16];
			let mut t31 = t26;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j], t29[j]);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t25 = regs4(t30);
		} else {
			t25 = iafb2cfadabd7f763(l, lid0, t8, t24, x1, x2);
		}
		t6 = bsl_w(t8, t25, t6);
	}
	res = t6;
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn ia6dfdb76760e17b9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: R<4>, x3: u32) {
	let mut x6: u64 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = cat_w(live, live);
	let t1 = x1 & t0;
	let t2 = splat64(x0 as usize as u64) + t1;
	let t3 = splat64(x0 as usize as u64) + x1;
	let t4 = splat(7u32);
	let t5 = lo(t3) & t4;
	let t6: R<2> = lo(t5);
	x4 = t2 - cat_w(t6, Z2);
	let t7 = addrs_w(x4, live);
	let t8 = splat64(x0 as usize as u64) + x1;
	let t9 = lo(t8) & t4;
	let t10 = splat(8u32);
	x5 = t9 * t10;
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & splat64(x6);
	let t11 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
	let t12: R<2> = lo(x5);
	let t13 = shlv64(splat64(x6), t12);
	let t14 = !t13;
	let t15 = t11 & t14;
	let t16: R<2> = lo(x5);
	let t17 = shlv64(x2, t16);
	let t18 = t15 | t17;
	sta_u64(x4, live, t18);
	let t19 = Z2;
	let t20 = cne_r(x5, t19);
	let t21 = splat(x3);
	let t22 = x5 + t21;
	let t23 = splat(64u32);
	let t24 = cgt_r(t22, t23);
	let t25 = t20 & t24;
	let t26 = live & t25;
	{
		x7 = t23 - x5;
		let t27 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t28: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t29 = ldj_u64(|j| (t28[j] as *const u8) as *const u8);
		let t30: R<2> = lo(x7);
		let t31 = shrv64(splat64(x6), t30);
		let t32 = !t31;
		let t33 = t29 & t32;
		let t34: R<2> = lo(x7);
		let t35 = shrv64(x2, t34);
		let t36 = t33 | t35;
		let t37 = x4 + splat64(1u64.wrapping_mul(8u64));
		let t38: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		sta_u64(t37, t26, t36);
	}
}

/// `rel_claim_rows`.
pub(super) unsafe fn ia6eaced31a0ae74d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x7 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = splat(24u32);
	let t8 = x5 + t7;
	let t9 = splat64(x0 as usize as u64);
	x8 = i1c43e472eaa43ec5(l, lid0, live, t9, t8, 8u32);
	let t10 = splat(12u32);
	let t11 = x5 + t10;
	let t12 = ix_on(live, t11);
	x9 = ld_u32(x0 as *const u8, t12, 1);
	let mut t13 = live;
	loop {
		let t14: R<4>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x9);
			let t17 = words2(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t16[j], t17[j]);
				let t21: u64 = t20;
				t18[j] = t21 as u32;
				t18[8 + j] = (t21 >> 32) as u32;
			}
			t14 = regs4(t18);
		} else {
			t14 = ic32376666e416898(l, lid0, t13, x9, x6);
		}
		let t22: R<2> = lo(x4);
		let t23 = lt64(t14, cat_w(t22, Z2));
		t13 = t13 & t23;
		if !any(&t13) { break; }
		let t24: R<4>;
		let t25 = bits(&t13);
		if t25.count_ones() <= 2 {
			let t26 = words2(x9);
			let t27 = words2(x6);
			let mut t28 = [0u32; 16];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = iee58707c3c356a0e(l, lid0, splat(u32::MAX), t26[j], t27[j]);
				let t31: u64 = t30;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t24 = regs4(t28);
		} else {
			t24 = i7854d5b16008f027(l, lid0, t13, x9, x6);
		}
		x10 = lo(t24);
		x11 = 0u32;
		let mut t32 = t13;
		loop {
			let t33 = splat(x11);
			let t34 = clt_r(t33, x7);
			t32 = t32 & t34;
			if !any(&t32) { break; }
			let t35 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t35;
			let t36 = Z2;
			let t37 = x12 + t36;
			let t38 = ix_on(t32, t37);
			let t39 = ld_u32(x0 as *const u8, t38, 1);
			x13 = x10 * t39;
			let t40 = splat(16384u32);
			let t41 = cge_r(x13, t40);
			let mut t42 = Z2;
			let t43 = t32 & t41;
			let t44 = t32 & !t41;
			{
				t42 = bsl_r(t43, t40, t42);
			}
			{
				let t45 = splat(64u32);
				t42 = bsl_r(t44, t45, t42);
			}
			x14 = i9768c76b245be2e4(l, lid0, t32, arg5, x2, x13, t42);
			let t46 = splat(4294967295u32);
			let t47 = ceq_r(x14, t46);
			let t48 = t32 & t47;
			{
				let t49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t48, t49, res);
				live = live & !t48;
			}
			let t50 = t32 & live;
			if any(&t50) {
				let t51: R<2> = lo(x14);
				let t52: R<2> = lo(x12);
				let t53 = cat_w(t51, Z2) - cat_w(t52, Z2);
				let t54 = x12 + t1;
				let t55 = t1 * x9;
				let t56 = t54 + t55;
				let t57 = words2(t56);
				stj_u64(t50, t53, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
			}
			let t58 = t32 & live;
			let t59 = x11;
			x11 = x11.wrapping_add(1u32);
			t32 = t32 & live;
		}
		let t60 = t13 & live;
		if any(&t60) {
			let t61 = splat(1u32);
			let t62 = x9 + t61;
			let t63 = x5 + t10;
			let t64 = words2(t63);
			stj_u32(t60, t62, |j| (x0 as *mut u8).add(t64[j] as usize * 1));
			let t65 = x9 + t61;
			let t66: R<4>;
			let t67 = bits(&t60);
			if t67.count_ones() <= 2 {
				let t68 = words2(t65);
				let t69 = words2(x6);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = icf1c6ce9c599e276(l, lid0, splat(u32::MAX), t68[j], t69[j]);
					let t73: u64 = t72;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				t66 = ic32376666e416898(l, lid0, t60, t65, x6);
			}
			let t74: R<2> = lo(t66);
			let t75 = splat(4u32);
			let t76 = x5 + t75;
			let t77 = words2(t76);
			stj_u32(t60, t74, |j| (x0 as *mut u8).add(t77[j] as usize * 1));
		}
		let t78 = t13 & live;
		let t79 = splat(1u32);
		let t80 = x9 + t79;
		let t81 = x9;
		x9 = t80;
		t13 = t13 & live;
	}
	if any(&live) {
		let t82 = Z2;
		let t83 = x5 + t82;
		let t84 = ix_on(live, t83);
		let t85 = ld_u32(x0 as *const u8, t84, 1);
		let t86 = t85 + x4;
		let t87 = words2(t83);
		stj_u32(live, t86, |j| (x0 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t88, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ia743c294800091de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = 1u32.wrapping_add(x2);
	x5 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), t1, t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t2 = splat(1023u32);
	let t3 = x3 & t2;
	let t4 = t3 * x4;
	let t5 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t4, 8u32);
	x7 = t5 & x6;
	let t6 = eq64(x7, x6);
	let mut t7 = Z4;
	let t8 = live & t6;
	let t9 = live & !t6;
	if any(&t8) {
		let t10 = x2.wrapping_add(1u32);
		let t11 = ia506212ae8d56a3e(l, lid0, t8, x0, &mut (*x1), t10, x3);
		t7 = bsl_w(t8, t11, t7);
	}
	{
		t7 = bsl_w(t9, x7, t7);
	}
	res = t7;
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn ia759442367c80db3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i25de595641eb1ce0(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0);
	return res;
}

/// `probe_col`.
#[inline]
pub(super) unsafe fn ia7c2c411527f33aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(88usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `house_word`.
pub(super) unsafe fn ia800141171dd07c5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		let t3 = vld2q_u32((t1 as *const u32).add(8));
		t0 = R([t2.0, t3.0, t2.1, t3.1]);
	} else {
		let mut t4 = Z4;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 7 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t5 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t6 = (40u32 as usize) * 1;
			t4 = ldj_u64(|j| t5.add(j * t6) as *const u8);
		} else {
			let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(40u32))));
			let t8 = ix_on(live, t7);
			t4 = ld_u64(x0 as *const u8, t8, 1);
		}
		t0 = t4;
	}
	res = t0;
	return res;
}

/// `runs_set`.
#[inline]
pub(super) unsafe fn ia8276a87e970ddf6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `runs_index`.
pub(super) unsafe fn ia88977b638cc9115(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i58ce394256808edd(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67 = clt_r(t66, x10);
			let t68 = t67 & t59;
			if !any(&t68) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t71 & t59;
			if any(&t72) {
				t69 = t69 | t59;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t59[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t110[r]))));
	let t112 = t111 & live;
	if any(&t112) {
		x13 = 0u32;
		x14 = i61236e0dd72aa90f(l, lid0, live, x0);
		loop {
			let t113 = splat(x13);
			let t114 = clt_r(t113, x14);
			let t115 = t114 & live;
			if !any(&t115) { break; }
			let t116 = splat(x13);
			x15 = i1c5ec8f209decd30(l, lid0, live, x0, x1, t116);
			let t117 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t118 = lda_u8(t117, live);
			let t119 = splat(1u32);
			x16 = ceq_r(t118, t119);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t120 = Z2;
			let t121 = live & x16;
			let t122 = live & !x16;
			{
				let t123: R<2> = lo(x17);
				t120 = bsl_r(t121, t123, t120);
			}
			{
				let t124: R<2> = lo(x15);
				let t125 = splat(2147483648u32);
				let t126 = t124 ^ t125;
				t120 = bsl_r(t122, t126, t120);
			}
			x18 = t120;
			let mut t127 = Z2;
			let t128 = live & x16;
			let t129 = live & !x16;
			{
				let t130 = shr64(x17, 32u64 as u32);
				let t131: R<2> = lo(t130);
				t127 = bsl_r(t128, t131, t127);
			}
			{
				let t132 = Z2;
				t127 = bsl_r(t129, t132, t127);
			}
			x19 = t127;
			let t133 = x0 + splat64(776u64);
			x20 = t133 + splat64(16u32.wrapping_mul(x13) as u64);
			let t134 = addrs_w(x20, live);
			let t135 = ib6e985dd9d3ad122(l, lid0, live, x20);
			let t136 = clt_r(x18, t135);
			let t137 = live & t136;
			{
				let t138 = i30f3bc89144e4eaa(l, lid0, t137, x20, x18);
			}
			let t139 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t140: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t141 = ib6e985dd9d3ad122(l, lid0, live, t139);
			let t142 = cgt_r(x18, t141);
			let t143 = live & t142;
			{
				let t144 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t145: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t146 = i574d8ee121029aee(l, lid0, t143, t144, x18);
			}
			let t147 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t148: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t149 = ib6e985dd9d3ad122(l, lid0, live, t147);
			let t150 = clt_r(x19, t149);
			let t151 = live & t150;
			{
				let t152 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t153: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t154 = i30f3bc89144e4eaa(l, lid0, t151, t152, x19);
			}
			let t155 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t156: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t157 = ib6e985dd9d3ad122(l, lid0, live, t155);
			let t158 = cgt_r(x19, t157);
			let t159 = live & t158;
			{
				let t160 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t161: [usize; 8] = core::array::from_fn(|j| t134[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t162 = i574d8ee121029aee(l, lid0, t159, t160, x19);
			}
			let t163 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t164 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t165: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t166: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t167 = cat_w(t165, t166);
	let t168 = t164 + t167;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t168, x2);
	let t169 = ceq_r(x21, t110);
	let t170 = cne_r(x2, t110);
	let t171 = t169 & t170;
	let mut t172 = Z2;
	let t173 = live & t171;
	let t174 = live & !t171;
	{
		let t175 = splat(1i32 as u32);
		t172 = bsl_r(t173, t175, t172);
	}
	{
		t172 = bsl_r(t174, t110, t172);
	}
	let t176 = cne_r(x21, t110);
	let t177 = x21 + x2;
	let t178 = ceq_r(t177, t110);
	let t179 = t176 & t178;
	let mut t180 = Z2;
	let t181 = live & t179;
	let t182 = live & !t179;
	{
		let t183 = splat(1i32 as u32);
		t180 = bsl_r(t181, t183, t180);
	}
	{
		t180 = bsl_r(t182, t110, t180);
	}
	x22 = t172 - t180;
	let t184 = cne_r(x22, t110);
	let t185 = live & t184;
	{
		let t186 = x0 + splat64(644u64);
		let t187 = i1e5b5188ef48fa5e(l, lid0, t185, t186, x22);
	}
	let t188 = sx64(x2);
	x23 = x3 * t188;
	let t189 = x0 + splat64(636u64);
	let t190: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t189, t190);
	let t191: R<2> = lo(x23);
	let t192 = x24 + t191;
	let t193 = clt_r(t192, x24);
	let mut t194 = Z2;
	let t195 = live & t193;
	let t196 = live & !t193;
	{
		let t197 = splat(1u32);
		t194 = bsl_r(t195, t197, t194);
	}
	{
		let t198 = Z2;
		t194 = bsl_r(t196, t198, t194);
	}
	x25 = t194;
	let t199 = x0 + splat64(640u64);
	let t200 = shr64(x23, 32u64 as u32);
	let t201: R<2> = lo(t200);
	let t202 = t201 + x25;
	let t203 = i1e5b5188ef48fa5e(l, lid0, live, t199, t202);
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn ia8d9ae0d4eaa45d0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i302237a936e4d3b5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i302237a936e4d3b5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `phase_scan`.
pub(super) unsafe fn ia8da2ca4a706dc2d(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, arg8: *const u8) {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = splat(u32::MAX);
	x4 = ic154ae909c0be582(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(28usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	x5 = ic154ae909c0be582(l, lid0, (x0 as *const *const u8).read_unaligned(), (x0.wrapping_add(32usize) as *const u32).read_unaligned(), (x0.wrapping_add(12usize) as *const u32).read_unaligned(), x1, x2, arg8);
	if (((x1) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x1) as u64) || ((0u32) as u64) > ((x1) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(x1);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			let t4 = bits(&live);
			if t4 != 0 {
			    let j = 31 - t4.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(28usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(words2(x4)[j]);
			}
			let t5 = bits(&live);
			if t5 != 0 {
			    let j = 31 - t5.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(32usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul((x0.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) as usize) as *mut u32).write_unaligned(words2(x5)[j]);
			}
			let t6 = bits(&live);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(0usize) as *mut u32).write_unaligned(words2(x4)[j]);
			}
			let t7 = bits(&live);
			if t7 != 0 {
			    let j = 31 - t7.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(4usize) as *mut u32).write_unaligned(words2(x5)[j]);
			}
			let t8 = splat(4u32);
			let t9 = t8 * x4;
			let t10 = splat((x0.wrapping_add(48usize) as *const u32).read_unaligned());
			let t11 = t10 + t9;
			let t12 = words2(t11);
			stj_u32(live, x5, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t12[j] as usize * 1));
		}
	}
}

/// `src_place`.
pub(super) unsafe fn ia8f8061f83d83ac5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t2x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(4 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<2> = R([vld1q_u32(t2x.as_ptr().add(0)), vld1q_u32(t2x.as_ptr().add(4))]);
	let t4 = splat(x6);
	x7 = t3 * t4;
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<2> = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t8 = splat(x4);
	x8 = t7 * t8;
	let t9: R<2>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(4 * r))));
	} else {
		let mut t11 = Z2;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16 = t0 - x8;
	x10 = x7 + t16;
	let t17 = splat(x3);
	let t18 = t17 - x7;
	let t19 = splat(x6);
	let t20 = clt_r(t18, t19);
	let mut t21 = Z2;
	let t22 = live & t20;
	let t23 = live & !t20;
	{
		let t24 = splat(x3);
		t21 = bsl_r(t22, t24, t21);
	}
	{
		let t25 = splat(x6);
		let t26 = x7 + t25;
		t21 = bsl_r(t23, t26, t21);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28 = clt_r(x12, x11);
		t27 = t27 & t28;
		if !any(&t27) { break; }
		let mut t29 = Z2;
		let t30 = ceq_r(x12, x8);
		let t31 = t27 & t30;
		if any(&t31) {
			t29 = t29 | t31;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t27[r], live[r]), t29[r])));
		if any(&t32) {
			x13 = x12;
			let t33 = x11 - x12;
			let t34 = splat(x4);
			let t35 = clt_r(t33, t34);
			let mut t36 = Z2;
			let t37 = t32 & t35;
			let t38 = t32 & !t35;
			{
				t36 = bsl_r(t37, x11, t36);
			}
			{
				let t39 = splat(x4);
				let t40 = x12 + t39;
				t36 = bsl_r(t38, t40, t36);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42 = clt_r(x13, x14);
				t41 = t41 & t42;
				if !any(&t41) { break; }
				let t43 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t43[r], vdupq_n_s32(-1))));
				let t44 = splat(4u32);
				let t45 = t44 * x15;
				let t46 = splat(x2);
				let t47 = t46 + t45;
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = ie9345aef98dbe605(l, lid0, t41, x0, t49, x9);
				let t51 = t41 & t50;
				{
					let t52 = splat(1u32);
					let t53 = x15 + t52;
					x13 = bsl_r(t51, t53, x13);
				}
				let t54 = t41 & !t50;
				{
					x14 = bsl_r(t54, x15, x14);
				}
			}
			let t55 = x13 - x12;
			let t56 = x10 + t55;
			x10 = bsl_r(t32, t56, x10);
		}
		let t57 = t27 & live;
		let t58 = splat(x4);
		let t59 = x12 + t58;
		x12 = bsl_r(t57, t59, x12);
	}
	res = x10;
	return res;
}

/// `src_place_pass`.
pub(super) unsafe fn ia99547eec0bb7570(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ice860f928a9372d0(l, lid0, live, x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ia8f8061f83d83ac5(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `room_add`.
pub(super) unsafe fn ia9e6a71d72176419(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: &mut [R<2>; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i9555d3234c65c3ee(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		live = live & !t2;
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = x3 + t3;
		let t5 = ix_on(live, t4);
		x5 = ld_u32(x0 as *const u8, t5, 1);
		let mut t6 = live;
		loop {
			let t7 = splat(x4);
			let t8 = clt_r(t7, x5);
			let t9 = splat(if x4 < 8u32 { u32::MAX } else { 0 });
			let t10 = t8 & t9;
			t6 = t6 & t10;
			if !any(&t6) { break; }
			let t11 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = splat(32u32);
			let t13 = x3 + t12;
			let t14 = splat(4u32.wrapping_mul(x4));
			let t15 = t13 + t14;
			let t16 = ix_on(t6, t15);
			let t17 = ld_u32(x0 as *const u8, t16, 1);
			let t18 = (*x2)[t11] + t17;
			(*x2)[t11] = bsl_r(t6, t18, (*x2)[t11]);
			let t19 = t6 & live;
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
		}
	}
}

/// `bloom_word_at`.
pub(super) unsafe fn iaa2e5ca8a5046d51(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0x = [0u32; 8];
	let mut t0y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t0y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t0x[j] = (t0x[j] as u32).checked_div(t0y[j] as u32).unwrap_or(0) as u32; }
	let t1: R<2> = R([vld1q_u32(t0x.as_ptr().add(0)), vld1q_u32(t0x.as_ptr().add(4))]);
	let t2 = i5a32681aaaa7bed7(l, lid0, live, x1, t1);
	let t3 = splat(8u32);
	let t4 = t3 * t2;
	let t5 = splat(400u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0 as *const u8, t7, 1);
	x4 = lo(t8);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i1c43e472eaa43ec5(l, lid0, live, t9, x4, 8u32);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_rem(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<2> = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let t13 = t3 * t12;
	res = t10 + t13;
	return res;
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn iaa8bc8382d37db10(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ida27b0ab8e4707d0(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i92f8f03b57cbd435(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i92f8f03b57cbd435(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `state_owner`.
pub(super) unsafe fn iaaba674d07652b52(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = iba6d37877cd003e1(l, lid0, live, x0, x3);
		x4_32 = (t1.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t1.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t1.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		if ((x2) >= (x4_32)) {
			let t2: u32;
			if ((x2) < (x4_36)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_40;
	}
	res = 4294967295u32;
	return res;
}

/// `rel_own_len`.
#[inline]
pub(super) unsafe fn iab27b13fd62717fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rel_end`.
#[inline]
pub(super) unsafe fn iab637e69ae2fad5d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ied1a1717c6a5b3c8(l, lid0, live, x0);
	let t1 = i00e4ed150a744ef1(l, lid0, live, x0, 0u32);
	res = t0 + t1;
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn iac0b07085c522e7f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t2, 160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = ifa5cb9c6555a0e80(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 64);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 64);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t48, 160);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 64);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = ifa5cb9c6555a0e80(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 64);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `anti_rows_header_inner`.
pub(super) unsafe fn iac2d9d5893731a05(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `live_row`.
pub(super) unsafe fn iac41807b45d0cb2a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 != 4294967295u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = iba6d37877cd003e1(l, lid0, t0, a0, x3);
		x5 = i1019c768c3c058ca(l, lid0, t0, x0, t2.as_ptr(), x2);
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		let t5 = t0 & t4;
		let mut t6: R<2> = t4;
		if any(&t5) {
			let t7 = ieaee8db7364b1c0d(l, lid0, t5, a0, x1, x5);
			t6 = bsl_r(t5, t7, t6);
		}
		let t8 = t0 & t6;
		{
			res = bsl_r(t8, x5, res);
			live = live & !t8;
		}
		let t9 = t0 & live;
		if any(&t9) {
			x3 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		}
		let t10 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `layer_get`.
pub(super) unsafe fn iac5b5141c10e8571(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	i44c231b308580042(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
	let t5 = tst_r(t4, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b as *const u8, t9, 64);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t11, 64);
		let t13 = x1 - t12;
		let t14: R<4>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let t16 = words4(t10);
			let t17 = words2(t13);
			let t18 = words2(x2);
			let mut t19 = [0u32; 16];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t14 = regs4(t19);
		} else {
			t14 = i1c5ec8f209decd30(l, lid0, t7, t10, t13, x2);
		}
		t6 = bsl_w(t7, t14, t6);
	}
	if any(&t8) {
		let t23 = ix_on(t8, t0);
		let t24 = ld_u64(x0b as *const u8, t23, 64);
		let t25: R<4>;
		let t26 = bits(&t8);
		if t26.count_ones() <= 2 {
			let t27 = words4(t24);
			let t28 = words2(x1);
			let t29 = words2(x2);
			let mut t30 = [0u32; 16];
			let mut t31 = t26;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j], t29[j]);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t25 = regs4(t30);
		} else {
			t25 = iafb2cfadabd7f763(l, lid0, t8, t24, x1, x2);
		}
		t6 = bsl_w(t8, t25, t6);
	}
	res = t6;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn iac702371a18b1e77(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i24d851fed0fb3c4f(l, lid0, t0, &mut (*x0), x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = sx64(x3);
		let t6 = cat_w(lo(x2), Z2);
		i84242feded63909a(l, lid0, live, x1b, x1i, 1u32, (*x0)[21], t6, t5, (-1i32) as i64, x4, x7);
		x9 = ic314471a03fce3c3(l, lid0, live, &mut (*x0), x5, 30u32);
		let t7 = splat(4294967295u32);
		let t8 = ceq_r(x9, t7);
		let mut t9 = Z2;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_r(t10, t7, t9);
		}
		if any(&t11) {
			let t12 = i938d5e58117d0718(l, lid0, t11, &mut (*x0), x1b, x1i, x2, x3, x9, &mut (*x6));
			t9 = bsl_r(t11, t12, t9);
		}
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn iac9fa283c5a82b22(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `due_to_merge`.
pub(super) unsafe fn iad63764615a907d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x2;
	x4 = 1u32;
	x5 = x1;
	't0: loop {
		if !(x5 != 4294967295u32) { break; }
		x6 = if760e5411abc21d8(l, lid0, live, x0, x5);
		x7 = (x6.wrapping_add(360usize) as *const u32).read_unaligned().wrapping_add((x6.wrapping_add(364usize) as *const u32).read_unaligned());
		if ((x3) <= ((x7).checked_div(2u32).unwrap_or(0))) {
			break 't0;
		}
		x3 = x3.wrapping_add(x7);
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
		let t2 = iba6d37877cd003e1(l, lid0, live, x0, x5);
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = x4;
	return res;
}

/// `runs_index`.
pub(super) unsafe fn iae650d0a29f9a758(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i58ce394256808edd(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67 = clt_r(t66, x10);
			let t68 = t67 & t59;
			if !any(&t68) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t71 & t59;
			if any(&t72) {
				t69 = t69 | t59;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t59[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t110[r]))));
	let t112 = live & t111;
	{
		x13 = 0u32;
		let t113: R<2>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = words4(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = regs2(t116);
		} else {
			t113 = i61236e0dd72aa90f(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120 = clt_r(t119, x14);
			let t121 = t120 & t112;
			if !any(&t121) { break; }
			let t122: R<4>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = words4(x0);
				let t125 = words2(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = regs4(t126);
			} else {
				let t130 = splat(x13);
				t122 = i1c5ec8f209decd30(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = ceq_r(t132, t133);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z2;
			let t135 = t112 & x16;
			let t136 = t112 & !x16;
			{
				let t137: R<2> = lo(x17);
				t134 = bsl_r(t135, t137, t134);
			}
			{
				let t138: R<2> = lo(x15);
				let t139 = splat(2147483648u32);
				let t140 = t138 ^ t139;
				t134 = bsl_r(t136, t140, t134);
			}
			x18 = t134;
			let mut t141 = Z2;
			let t142 = t112 & x16;
			let t143 = t112 & !x16;
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<2> = lo(t144);
				t141 = bsl_r(t142, t145, t141);
			}
			{
				let t146 = Z2;
				t141 = bsl_r(t143, t146, t141);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<2>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = words4(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = regs2(t152);
			} else {
				t149 = ib6e985dd9d3ad122(l, lid0, t112, x20);
			}
			let t155 = clt_r(x18, t149);
			let t156 = t112 & t155;
			{
				let t157 = i30f3bc89144e4eaa(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<2>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = words4(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = regs2(t163);
			} else {
				t160 = ib6e985dd9d3ad122(l, lid0, t112, t158);
			}
			let t166 = cgt_r(x18, t160);
			let t167 = t112 & t166;
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i574d8ee121029aee(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<2>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = words4(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = regs2(t176);
			} else {
				t173 = ib6e985dd9d3ad122(l, lid0, t112, t171);
			}
			let t179 = clt_r(x19, t173);
			let t180 = t112 & t179;
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = i30f3bc89144e4eaa(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<2>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = words4(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = regs2(t189);
			} else {
				t186 = ib6e985dd9d3ad122(l, lid0, t112, t184);
			}
			let t192 = cgt_r(x19, t186);
			let t193 = t112 & t192;
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i574d8ee121029aee(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t199: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t200: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t202, x2);
	let t203 = ceq_r(x21, t110);
	let t204 = cne_r(x2, t110);
	let t205 = t203 & t204;
	let mut t206 = Z2;
	let t207 = live & t205;
	let t208 = live & !t205;
	{
		let t209 = splat(1i32 as u32);
		t206 = bsl_r(t207, t209, t206);
	}
	{
		t206 = bsl_r(t208, t110, t206);
	}
	let t210 = cne_r(x21, t110);
	let t211 = x21 + x2;
	let t212 = ceq_r(t211, t110);
	let t213 = t210 & t212;
	let mut t214 = Z2;
	let t215 = live & t213;
	let t216 = live & !t213;
	{
		let t217 = splat(1i32 as u32);
		t214 = bsl_r(t215, t217, t214);
	}
	{
		t214 = bsl_r(t216, t110, t214);
	}
	x22 = t206 - t214;
	let t218 = cne_r(x22, t110);
	let t219 = live & t218;
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i1e5b5188ef48fa5e(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t223, t224);
	let t225: R<2> = lo(x23);
	let t226 = x24 + t225;
	let t227 = clt_r(t226, x24);
	let mut t228 = Z2;
	let t229 = live & t227;
	let t230 = live & !t227;
	{
		let t231 = splat(1u32);
		t228 = bsl_r(t229, t231, t228);
	}
	{
		let t232 = Z2;
		t228 = bsl_r(t230, t232, t228);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<2> = lo(t234);
	let t236 = t235 + x25;
	let t237 = i1e5b5188ef48fa5e(l, lid0, live, t233, t236);
}

/// `k0_own`.
pub(super) unsafe fn iaea155dbcabd9965(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i69825a8425b8a772(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn iaeda6d3dce6dac8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 40u32);
	let t1 = ib57f0828891081c7(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = ie952ef4b7529861b(l, lid0, live, x0, x1, 4u32);
	x5 = i27dadecff22edf84(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = ib57f0828891081c7(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `merge_ranges_items_n`.
pub(super) unsafe fn iaf7f3d358e081130(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i07b2affc66bceb04(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i9aad7ab56b3e501b(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i20fd5c7dce12d036(l, lid0, live, t0.as_ptr());
		let t6 = i7175223e6453d0d0(l, lid0, live, t0.as_ptr());
		let t7 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t5.wrapping_add(8u32), (t6.as_ptr() as *const u32).read_unaligned().wrapping_mul(t7));
	}
	res = t4;
	return res;
}

/// `same_key`.
pub(super) unsafe fn iafab83d0462d7e84(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x5 < x2 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		x6 = (x1.wrapping_shr((4u32.wrapping_mul(x5) as u64) as u32) as u32) & 15u32;
		let t2 = splat(x6);
		let t3 = iffcc4acc9643f229(l, lid0, t0, x0, x3, t2);
		let t4 = splat(x6);
		let t5 = iffcc4acc9643f229(l, lid0, t0, x0, x4, t4);
		let t6 = ne64(t3, t5);
		let t7 = t0 & t6;
		{
			let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn iafb2cfadabd7f763(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i86f245fc0d0797d7(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `sk_atomic_less`.
pub(super) unsafe fn iaff159e42d515186(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) {
	let [mut x2, mut x3] = [Z2; 2];
	let mut x1 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x0i[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x0i[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z2;
		let t6 = cne_r(x2, t5);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8 = x2 - t7;
		x3 = ife9d57c6dc79fc4e(l, lid0, t4, x1, x2, t8);
		let t9 = ceq_r(x3, x2);
		let t10 = t4 & t9;
		{
			live = live & !t10;
		}
		let t11 = t4 & live;
		if any(&t11) {
			x2 = x3;
		}
		let t12 = t4 & live;
		t4 = t4 & live;
	}
}

/// `sk_cell`.
pub(super) unsafe fn ib0878767ac240d2f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2 = clt_r(x1, t0);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, x1, t3);
	}
	{
		t3 = bsl_r(t5, t0, t3);
	}
	let t6 = t1 + t3;
	let t7 = splat(1u32);
	res = t6 - t7;
	return res;
}

/// `clif_f16_get`.
#[inline(never)]
pub(super) unsafe fn ib08d0af99551e023(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	x4 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, x2);
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	x5 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 1u32.wrapping_add(x2), t0);
	x6 = icaf6156530ff21ea(l, lid0, live, x4);
	let t1 = splat(1023u32);
	let t2 = x3 & t1;
	let t3 = t2 * x4;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, x5, t3, 8u32);
	x7 = t4 & x6;
	let t5 = eq64(x7, x6);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9: R<4>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = words4(x0);
			let t12 = words4(x1);
			let t13 = words2(x3);
			let mut t14 = [0u32; 16];
			let mut t15 = t10;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9ffe2023ea0d1fe7(l, lid0, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x2.wrapping_add(1u32), t13[j]);
				let t17: u64 = t16;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t9 = regs4(t14);
		} else {
			t9 = if4624b6b32bf87eb(l, lid0, t7, x0, x1, x2.wrapping_add(1u32), x3);
		}
		t6 = bsl_w(t7, t9, t6);
	}
	{
		t6 = bsl_w(t8, x7, t6);
	}
	res = t6;
	return res;
}

/// `consolidate_place_items_inner`.
pub(super) unsafe fn ib0efa69084ac0972(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie176d99cc89077c5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie176d99cc89077c5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_docs`.
#[inline]
pub(super) unsafe fn ib13af61765e5a2b3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = if760e5411abc21d8(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `atoms_span`.
#[inline]
pub(super) unsafe fn ib161abb0e61ee47a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn ib1aa4692930c7f40(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() & 255u32);
		let t0: i32;
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (65540u32)) {
			t0 = -2147483648i32;
		} else {
			t0 = 0i32;
		}
		(x0.wrapping_add((x2.wrapping_add(x6.wrapping_mul(776u32)).wrapping_add(4u32) as u64) as usize) as *mut i32).write_unaligned(t0);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	(x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	(x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	i44cba45c1a449cc7(l, lid0, live, x0, x1.wrapping_add(24u32), x2, x4, 8u32);
}

/// `change_rows_header_items_inner`.
pub(super) unsafe fn ib1e8da55d13401a7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2466e90fdbd8e40f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2466e90fdbd8e40f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_part`.
pub(super) unsafe fn ib2681b627c3889d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i155e2e3d3c310fd2(l, lid0, live, a0);
	x2 = splat(t0);
	let t1 = i75e0822080ef6781(l, lid0, live, a0);
	x3 = splat(t1);
	x4 = x3;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x2, x3);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-1))));
		let t5: R<4>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = words2(x5);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t7[j], 0u32);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
				t8[8 + j] = vgetq_lane_u32::<0>(t10[2]);
			}
			t5 = regs4(t8);
		} else {
			let t11 = splat64(a0 as usize as u64);
			let t12 = Z2;
			t5 = iafb2cfadabd7f763(l, lid0, t2, t11, x5, t12);
		}
		let t13 = lt64s(t5, x1);
		let t14 = t2 & t13;
		{
			let t15 = splat(1u32);
			let t16 = x5 + t15;
			x2 = bsl_r(t14, t16, x2);
		}
		let t17 = t2 & !t13;
		{
			x3 = bsl_r(t17, x5, x3);
		}
	}
	let t18 = clt_r(x2, x4);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21: R<4>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words2(x2);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t23[j], 0u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
				t24[8 + j] = vgetq_lane_u32::<0>(t26[2]);
			}
			t21 = regs4(t24);
		} else {
			let t27 = splat64(a0 as usize as u64);
			let t28 = Z2;
			t21 = iafb2cfadabd7f763(l, lid0, t19, t27, x2, t28);
		}
		let t29 = eq64(t21, x1);
		t20 = bsl_r(t19, t29, t20);
	}
	let mut t30 = Z2;
	let t31 = live & t20;
	let t32 = live & !t20;
	{
		t30 = bsl_r(t31, x2, t30);
	}
	{
		let t33 = splat(4294967295u32);
		t30 = bsl_r(t32, t33, t30);
	}
	res = t30;
	return res;
}

/// `clif_f16_first_child`.
pub(super) unsafe fn ib28a0df4955f9cdd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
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

/// `sk_atomic_register`.
pub(super) unsafe fn ib2ebf4934e4a0fa4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!3u32);
	let t1 = x1 & t0;
	let t2: R<2> = lo(t1);
	let t3 = splat64(x0.wrapping_add(80usize) as usize as u64) + cat_w(t2, Z2);
	x3 = cat_w(lo(t3), hi(t3));
	let t4 = addrs_w(x3, live);
	let t5 = splat(3u32);
	let t6 = x1 & t5;
	let t7 = splat(8u32);
	x4 = t7 * t6;
	x5 = ldj_u32(|j| (t4[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(if true { u32::MAX } else { 0 });
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31)))))));
		let t11 = splat(255u32);
		let t12 = t10 & t11;
		let t13 = cge_r(t12, x2);
		let t14 = t8 & t13;
		{
			live = live & !t14;
		}
		let t15 = t8 & live;
		if any(&t15) {
			let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(t11[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t17 = !t16;
			let t18 = x5 & t17;
			let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vreinterpretq_s32_u32(vandq_u32(x4[r], vdupq_n_u32(31))))));
			let t20 = t18 | t19;
			x6 = ife9d57c6dc79fc4e(l, lid0, t15, x3, x5, t20);
			let t21 = ceq_r(x6, x5);
			let t22 = t15 & t21;
			{
				live = live & !t22;
			}
			let t23 = t15 & live;
			if any(&t23) {
				x5 = x6;
			}
		}
		let t24 = t8 & live;
		t8 = t8 & live;
	}
}

