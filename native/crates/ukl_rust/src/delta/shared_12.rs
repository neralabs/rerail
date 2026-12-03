//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_size_inner`.
pub(super) unsafe fn i4d89276d51bbca87(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x15, mut x18] = [Z2; 2];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		x15 = Z2;
		x16 = (arg2 as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<2>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = regs2(t14);
			} else {
				let t17 = ib088d4c63183690b(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x17);
			let t19 = clt_r(t18, t12);
			t11 = t11 & t19;
			if !any(&t11) { break; }
			let t20: R<2>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 3u32);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t29 = splat(6u32);
			let t30 = ceq_r(t28, t29);
			let t31 = t30 & t11;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t11);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 8];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 0u32);
						t34[j] = t36;
					}
					t32 = regs2(t34);
				} else {
					let t37 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 0u32);
					t32 = splat(t37);
				}
				let t38 = ix_on(t11, t32);
				let t39 = ld_u32(x11 as *const u8, t38, 1);
				let t40: R<2>;
				let t41 = bits(&t11);
				if t41.count_ones() <= 2 {
					let t42 = words2(t39);
					let mut t43 = [0u32; 8];
					let mut t44 = t41;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x12, t42[j], x16);
						t43[j] = t45;
					}
					t40 = regs2(t43);
				} else {
					let t46 = splat64(x12 as usize as u64);
					let t47 = splat(x16);
					t40 = ie16671381d69cfbf(l, lid0, t11, t46, t39, t47);
				}
				let t48: R<2>;
				let t49 = bits(&t11);
				if t49.count_ones() <= 2 {
					let t50 = words2(t40);
					let mut t51 = [0u32; 8];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x12, t50[j]);
						t51[j] = t53;
					}
					t48 = regs2(t51);
				} else {
					let t54 = splat64(x12 as usize as u64);
					t48 = icbe997ebadc373c4(l, lid0, t11, t54, t40);
				}
				x18 = t48;
				let t55 = x13;
				x13 = x13.wrapping_add(1u32);
				let t56 = cgt_r(x18, x15);
				let t57 = t56 & t11;
				if any(&t57) {
					x15 = bsl_r(t11, x18, x15);
				}
			}
			let t58 = t11 & live;
			let t59 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		let t60 = splat(8u32);
		let t61 = t60 * x15;
		let t62 = splat(x14);
		let t63 = t61 * t62;
		let t64 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		let t65 = t64 + t63;
		let t66 = cat_w(lo(t65), Z2);
		let t67 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 4u32, t66);
		if !(t67) {
			return;
		}
		x19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t68 = bits(&live);
		if t68 != 0 {
		    let j = 31 - t68.leading_zeros() as usize;
		    (x19.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x15)[j]);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 4u32.wrapping_mul(x14)) { break; }
			(x19.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t69 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
}

/// `atom_hash`.
pub(super) unsafe fn i4dba60c571212b6a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = idfd99ab8a85b85a5(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo(t13);
			let t18: R<2> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25: R<4>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words4(x2);
					let mut t29 = [0u32; 16];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t27[8 + j] as u64) << 32 | t27[j] as u64, (t28[8 + j] as u64) << 32 | t28[j] as u64);
						let t32: u64 = t31;
						t29[j] = t32 as u32;
						t29[8 + j] = (t32 >> 32) as u32;
					}
					t25 = regs4(t29);
				} else {
					t25 = i0a4e63736ece0b4f(l, lid0, t24, x1, x2);
				}
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t33 = t8 & live;
			let t34 = x7;
			x7 = x7.wrapping_add(1u32);
			let t35 = x6;
			x6 = x6 - t33;
		}
	}
	let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t37 = cne_r(t36, t1);
	let t38 = live & t37;
	{
		let t39: R<4>;
		let t40 = bits(&t38);
		if t40.count_ones() <= 2 {
			let t41 = words4(x1);
			let t42 = words4(x2);
			let mut t43 = [0u32; 16];
			let mut t44 = t40;
			while t44 != 0 {
				let j = t44.trailing_zeros() as usize;
				t44 &= t44 - 1;
				let t45 = i7d91501c8582fa84(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64, (t42[8 + j] as u64) << 32 | t42[j] as u64);
				let t46: u64 = t45;
				t43[j] = t46 as u32;
				t43[8 + j] = (t46 >> 32) as u32;
			}
			t39 = regs4(t43);
		} else {
			t39 = i0a4e63736ece0b4f(l, lid0, t38, x1, x2);
		}
		x1 = bsl_w(t38, t39, x1);
	}
	let t47 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t47);
	return res;
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn i4de9470dc72e4c0a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	res = x0 != 6u32;
	return res;
}

/// `enc_region`.
pub(super) unsafe fn i4e0b5e16c8068612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `phase_freeze`.
pub(super) unsafe fn i4e17779b8e3251a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t1 = i506ec0c0a150216d(l, lid0, live, x0);
	i5593c94f1575f9de(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i84a6dbccb467aa3f(l, lid0, live, x0, x1);
	let t3 = id0f7700759e2e227(l, lid0, live, t2.as_ptr());
	let t4 = ib9507f17ac7b4be4(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = i9d514009506246fc(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = ieae8c45a690e4b58(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `rl`.
#[inline]
pub(super) unsafe fn i4e5e03d51a50f3d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `i128_line`.
pub(super) unsafe fn i4e9a4694a0dd4863(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<2> = lo(x0);
	x2 = cat_w(t0, Z2) * x1;
	let t1 = cat_w(lo(x0), Z2);
	let t2 = i384f727807f98c14(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = cat_w(lo(x0), Z2);
		t4 = bsl_w(t5, t7, t4);
	}
	{
		let t8 = splat64(0u64);
		t4 = bsl_w(t6, t8, t4);
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = words4(x4_0);
	let t13 = words4(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i4eeba803173490f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `wv_claimant`.
pub(super) unsafe fn i4f375a4b4ae62b3d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<2> {
	let [mut x11, mut x12] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x6, x8, 3u32);
	let mut t1 = splat(if (x6.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned().wrapping_shr(28u32 as u32) != 6u32 { u32::MAX } else { 0 });
	if !(((((x6.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()).wrapping_shr((28u32) as u32)) != (6u32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x1, x4, x6, x8, x9);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	let t4 = live & t1;
	{
		let t5 = splat(4294967295u32);
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, x8, 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = i42df9b8a8d868343(l, lid0, live, x6, x8, 0u32);
			t6 = splat(t11);
		}
		let t12 = ix_on(live, t6);
		let t13 = ld_u32(x6 as *const u8, t12, 1);
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words2(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x1, t16[j], x9);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x1 as usize as u64);
			let t21 = splat(x9);
			t14 = i72803df6c5acb82f(l, lid0, live, t20, t13, t21);
		}
		x11 = t14;
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let mut t24 = [0u32; 8];
			let mut t25 = t23;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i32d0bf47eaa29f4a(l, lid0, splat(u32::MAX), x1, x4, x6, x8, x9, x10);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t22 = regs2(t24);
		} else {
			t22 = i32d0bf47eaa29f4a(l, lid0, live, x1, x4, x6, x8, x9, x10);
		}
		let t27 = splat(x8);
		x12 = ie222e5d85f2e6b8b(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t27, x11, t22, x9, x10);
		let t28 = splat(4294967295u32);
		let t29 = cne_r(x12, t28);
		let t30 = splat(4u32);
		let t31 = t30 * x12;
		let t32 = Z2;
		let t33 = t31 + t32;
		let t34 = t30 * t33;
		let t35 = splat(384u32);
		let t36 = t35 + t34;
		let t37 = ix_on(live, t36);
		let t38 = ld_u32(x7 as *const u8, t37, 1);
		let t39 = splat(x8.wrapping_add(1u32));
		let t40 = ceq_r(t38, t39);
		let t41 = t29 & t40;
		let mut t42 = Z2;
		let t43 = live & t41;
		let t44 = live & !t41;
		{
			t42 = bsl_r(t43, x12, t42);
		}
		{
			t42 = bsl_r(t44, t28, t42);
		}
		res = bsl_r(live, t42, res);
		live = live & !live;
	}
	res
}

/// `wv_first`.
pub(super) unsafe fn i4f3a1ee378bc4d7b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (1u32)) {
		res = splat(x2);
		return res;
	}
	if ((x1) == (2u32)) {
		res = i9eb8b08daae6946a(l, lid0, live, x0, x2);
		return res;
	}
	if ((x1) == (3u32)) {
		res = Z2;
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `wv_counts`.
pub(super) unsafe fn i4f49256f8d20c8e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i76649c5a99dbdd2d(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3, 0u32);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i42df9b8a8d868343(l, lid0, t2, x2, x3, 0u32);
			t4 = splat(t9);
		}
		let t10 = ix_on(t2, t4);
		let t11 = ld_u32(x2 as *const u8, t10, 1);
		let t12: R<2>;
		let t13 = bits(&t2);
		if t13.count_ones() <= 2 {
			let t14 = words2(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t14[j], x4);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			let t19 = splat(x4);
			t12 = i72803df6c5acb82f(l, lid0, t2, t18, t11, t19);
		}
		let t20: R<2>;
		let t21 = bits(&t2);
		if t21.count_ones() <= 2 {
			let t22 = words2(t12);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t22[j]);
				t23[j] = if t25 { u32::MAX } else { 0 };
			}
			t20 = regs2(t23);
		} else {
			let t26 = splat64(x0 as usize as u64);
			t20 = ib20786128e90e4c4(l, lid0, t2, t26, t12);
		}
		let t27 = !t20;
		t3 = bsl_r(t2, t27, t3);
	}
	let t28 = live & t3;
	{
		res = bsl_r(t28, t0, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x5);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t31[j], 7u32);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			t29 = iac98e9ce7091c25a(l, lid0, live, t35, x5, 7u32);
		}
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `wv_value`.
pub(super) unsafe fn i4f520bfce9a59f11(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = x5 & 255u32;
	x7 = x5.wrapping_shr(8u32 as u32) & 255u32;
	x8 = x5.wrapping_shr(16u32 as u32) & 255u32;
	if ((x7) == (255u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	let mut t0: bool = x7 == 6u32;
	if !t0 {
		t0 = x6 == 255u32;
	}
	let t1: u32;
	if t0 {
		t1 = 0u32;
	} else {
		let t2 = i42df9b8a8d868343(l, lid0, live, x3, x4, 4u32.wrapping_add(x6));
		t1 = (x3.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
	}
	x9 = t1;
	res = ib4fd1cc397b0ff6f(l, lid0, live, x0, x1, x2, x7, x9, x8);
	return res;
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn i4f9b07f8504f0ee2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 8];
	let mut x19 = [[0u8; 136]; 8];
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
		x14 = i00a54850ffeba4b5(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i6416d751ff0676a5(l, lid0, live, x16);
		let t12 = words2(live);
		for j in 0..8 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t14 = Z2;
		let t15 = iota(0u32);
		let t16 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words2(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words2(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words2(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t26 = ia4ac07dfdbc72a06(l, lid0, live, x18);
			let t27: R<2>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))));
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words2(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 136));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words2(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 136));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = i5d718e50cc62c181(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `rec_a`.
#[inline]
pub(super) unsafe fn i4fb2673becf516c2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i4fb7f6b3b6655369(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ibddd6bdb488dd3d3(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i4ffa883fc754e496(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i456c95713523fd2f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib73db6aaa2da783c(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = if1ec18b7a096dad7(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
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

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `ch_first2`.
pub(super) unsafe fn i501f45b7e52fd6e9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: R<4>) -> R<2> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = idb88899c82cb6d22(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	res = ifa0fd9df13f4070d(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	return res;
}

/// `keys_of`.
pub(super) unsafe fn i506ec0c0a150216d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i0b6ba7e4077188ea(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i0b6ba7e4077188ea(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `ch_view_arity`.
pub(super) unsafe fn i513bcf6c9d7ca284(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `wv_terms_from`.
pub(super) unsafe fn i519535595313cd10(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `wv_first`.
pub(super) unsafe fn i51f2c41b8f3cb64b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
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
				let t8 = words4(x0);
				let t9 = words2(x2);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = regs2(t10);
			} else {
				t6 = i72547d548afc46df(l, lid0, t5, x0, x2);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t13 = splat(3u32);
			let t14 = ceq_r(x1, t13);
			let t15 = live & t14;
			{
				let t16 = Z2;
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = splat(4294967295u32);
				res = bsl_r(live, t17, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn i51fcfb813d3d8df5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i06ea902436709e22(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `wave_join_write_items_n`.
#[inline]
pub(super) unsafe fn i5291b4b61331818a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_sign`.
#[inline]
pub(super) unsafe fn i529b6981f76f2f69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_hex`.
pub(super) unsafe fn i529bc149396b3b04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = t6 & live;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x1 + t8;
		let t10 = x1;
		x1 = t9;
	}
	let t11 = ceq_r(x1, x2);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14 = clt_r(x1, x2);
		t13 = t13 & t14;
		if !any(&t13) { break; }
		let t15: R<2> = lo(x1);
		let t16 = x0 + cat_w(t15, Z2);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18 = x4 - t17;
		let t19 = splat(10u32);
		let t20 = clt_r(t18, t19);
		let mut t21 = Z2;
		let t22 = t13 & t20;
		let t23 = t13 & !t20;
		{
			let t24 = x4 - t17;
			t21 = bsl_r(t22, t24, t21);
		}
		{
			let t25 = splat(32u32);
			let t26 = x4 | t25;
			let t27 = splat(97u32);
			let t28 = t26 - t27;
			let t29 = splat(6u32);
			let t30 = clt_r(t28, t29);
			let mut t31 = Z2;
			let t32 = t23 & t30;
			let t33 = t23 & !t30;
			{
				let t34 = x4 | t25;
				let t35 = t34 - t27;
				let t36 = t35 + t19;
				t31 = bsl_r(t32, t36, t31);
			}
			{
				let t37 = splat(16u32);
				t31 = bsl_r(t33, t37, t31);
			}
			t21 = bsl_r(t23, t31, t21);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39 = ceq_r(x5, t38);
		let t40 = t39 & t13;
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = bsl_r(t13, t41, res);
			live = live & !t13;
		}
		let t42 = t13 & live;
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<2> = lo(x5);
			let t45 = t43 + cat_w(t44, Z2);
			x3 = bsl_w(t13, t45, x3);
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47 = t46 & t13;
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = bsl_r(t13, t48, res);
				live = live & !t13;
			}
		}
		let t49 = t13 & live;
		let t50 = splat(1u32);
		let t51 = x1 + t50;
		let t52 = x1;
		x1 = t51;
		t13 = t13 & live;
	}
	if any(&live) {
		let t53: R<2> = lo(x3);
		res = bsl_r(live, t53, res);
		return res;
	}
	res
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i52b2d9e8950f5c65(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x1[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x1[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = ib6e985dd9d3ad122(l, lid0, live, t4);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i52ed38ac1854ad4a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = iafd14c18336caf38(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = icc0936314fd6ce59(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i225409e879c226f2(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<2> = lo(x3);
	x7 = t13 & x6;
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = t14 & t15;
		if !any(&t14) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<2>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = words4(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = ib6e985dd9d3ad122(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z2;
		let t27 = ceq_r(x8, t26);
		let t28 = t14 & t27;
		{
			let t29 = splat(0i32 as u32);
			res = bsl_r(t28, t29, res);
			live = live & !t28;
		}
		let t30 = t14 & live;
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[r])));
				t31 = t31 & t32;
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36 = x8 - t35;
				let t37: R<4>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t34);
					let t40 = words2(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = regs4(t41);
				} else {
					let t45 = splat(x10);
					t37 = i1c5ec8f209decd30(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = iafd14c18336caf38(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = bsl_r(t31, t48, x9);
				let t49 = t31 & live;
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51 = t30 & x9;
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<2>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = words4(t53);
					let t57 = words2(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = regs2(t58);
				} else {
					t54 = i52b2d9e8950f5c65(l, lid0, t51, t53, x7);
				}
				res = bsl_r(t51, t54, res);
				live = live & !t51;
			}
		}
		let t61 = t14 & live;
		let t62 = splat(1u32);
		let t63 = x7 + t62;
		x7 = t63 & x6;
		t14 = t14 & live;
	}
	res
}

/// `square_map_inner`.
pub(super) unsafe fn i530d280061fd4d3c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), uint32x4x2_t(t16[0], t16[2]));
			vst2q_u32((t17 as *mut u32).add(8), uint32x4x2_t(t16[1], t16[3]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `wv_rhead`.
pub(super) unsafe fn i5346cbd8ff03a08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = iac98e9ce7091c25a(l, lid0, live, t0, x1, 4u32);
	let t2 = splat(4294967295u32);
	let t3 = cne_r(t1, t2);
	let t4 = live & t3;
	if any(&t4) {
		let t5: R<2>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), a0, t7[j], 2u32);
				t8[j] = t10;
			}
			t5 = regs2(t8);
		} else {
			t5 = iac98e9ce7091c25a(l, lid0, t4, t0, x1, 2u32);
		}
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), x0.wrapping_add(40usize));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			let t16 = i42e73497ad22bcfd(l, lid0, live, x0.wrapping_add(40usize));
			t11 = splat(if t16 { u32::MAX } else { 0 });
		}
		let t17 = !t11;
		let t18 = live & t17;
		if any(&t18) {
			let t19: R<2>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = words2(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), a0, t21[j], 3u32);
					t22[j] = t24;
				}
				t19 = regs2(t22);
			} else {
				t19 = iac98e9ce7091c25a(l, lid0, t18, t0, x1, 3u32);
			}
			res = bsl_r(t18, t19, res);
			live = live & !t18;
		}
		if any(&live) {
			let t25: R<2>;
			let t26 = bits(&live);
			if t26.count_ones() <= 2 {
				let t27 = words2(x1);
				let t28 = words2(x2);
				let t29 = words2(x3);
				let mut t30 = [0u32; 8];
				let mut t31 = t26;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = id36ce466eb85d1b0(l, lid0, splat(u32::MAX), a0, t27[j], t28[j], t29[j] as i32);
					t30[j] = t32;
				}
				t25 = regs2(t30);
			} else {
				t25 = ibb919bbb73ddef64(l, lid0, live, t0, x1, x2, x3);
			}
			res = bsl_r(live, t25, res);
			live = live & !live;
		}
	}
	res
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `wv_flips`.
pub(super) unsafe fn i53b0e286e11e0306(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 88);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 88);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = ib722b294b1af29d5(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = ib722b294b1af29d5(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i53c6808f93654530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `entry_col`.
#[inline]
pub(super) unsafe fn i5420a553dc7525b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `enc_min`.
#[inline]
pub(super) unsafe fn i5448c2ef59dd0f74(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `sk_decode_in`.
pub(super) unsafe fn i544b2f19d30962d2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `refs_header_inner`.
pub(super) unsafe fn i5454dc71762dab82(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `phase_enc`.
pub(super) unsafe fn i545abd91cc59a365(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<4>; 6] = [Z4; 6];
	let mut x10: [R<4>; 6] = [Z4; 6];
	let mut x11: [R<4>; 6] = [Z4; 6];
	let mut x12: [R<4>; 6] = [Z4; 6];
	let mut x13: [R<4>; 6] = [Z4; 6];
	let mut x14: [R<4>; 6] = [Z4; 6];
	let mut x16: [R<4>; 6] = [Z4; 6];
	let mut x15: [R<4>; 6] = [Z4; 6];
	let mut x17: [R<4>; 6] = [Z4; 6];
	let mut x18: [R<2>; 6] = [Z2; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z2; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z4; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 184);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 184);
	x4 = ia873f8fd66bbafc9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t9, x2);
	let t10 = Z2;
	let t11 = ceq_r(x4, t10);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 184);
		let t15 = splat(2u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat(128u32);
			let t21 = x3 * t20;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t21[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
			t17 = bsl_r(t18, t22, t17);
		}
		{
			t17 = bsl_r(t19, t10, t17);
		}
		let t23 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25 = x3 * t24;
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = t25 - t28;
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31 = x6 + t24;
		x7 = i3fbb7c903d16894b(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = ceq_r(x4, t32);
		x19 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36 = t34 - t35;
		x21 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39 = t38 - t35;
		x22 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = cgt_r(x6, t10);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z4;
		let t41 = live & x23;
		let t42 = live & !x23;
		if any(&t41) {
			let t43 = x6 - t35;
			let t44 = iae6bf2aa31b99726(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = bsl_w(t41, t44, t40);
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = bsl_w(t42, t45, t40);
		}
		x25 = t40;
		let mut t46 = Z4;
		let t47 = live & x23;
		let t48 = live & !x23;
		if any(&t47) {
			let t49 = x6 - t35;
			let t50 = i6b492f5d116eee6d(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = bsl_w(t47, t50, t46);
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = bsl_w(t48, t51, t46);
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54 = clt_r(t53, x4);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x19);
				let t58 = words4(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x27);
				t55 = i442736a7501b38d7(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = bsl_w(t52, t55, x9[t64]);
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<4>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = words4(x21);
				let t69 = words4(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				let t74 = splat(x27);
				t66 = i442736a7501b38d7(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<4>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = words4(x9[t65]);
				let t80 = words4(t66);
				let t81 = words2(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = regs4(t82);
			} else {
				t77 = ib8bc61976d86f639(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = bsl_w(t52, t77, x10[t86]);
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = bsl_w(t52, t88, x11[t87]);
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = bsl_w(t52, t90, x12[t89]);
			let t91: R<4>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = words4(x25);
				let t94 = words4(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = regs4(t95);
			} else {
				let t99 = splat(x27);
				t91 = i442736a7501b38d7(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = bsl_w(t52, t91, x13[t100]);
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = bsl_w(t52, t102, x14[t101]);
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = bsl_w(t52, t104, x16[t103]);
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = bsl_w(t52, t106, x15[t105]);
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = bsl_w(t52, t108, x17[t107]);
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = bsl_r(t52, t10, x18[t109]);
			let t110 = t52 & live;
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113 = clt_r(x28, x7);
			t112 = t112 & t113;
			if !any(&t112) { break; }
			x29 = iae6bf2aa31b99726(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i6b492f5d116eee6d(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118 = x8 & t117;
			let t119 = x24 | t118;
			x24 = bsl_r(t112, t119, x24);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122 = clt_r(t121, x4);
				t120 = t120 & t122;
				if !any(&t120) { break; }
				let t123: R<4>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = words4(x29);
					let t126 = words4(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = regs4(t127);
				} else {
					let t131 = splat(x32);
					t123 = i442736a7501b38d7(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z4;
				let t135 = t120 & t133;
				let t136 = t120 & !t133;
				{
					t134 = bsl_w(t135, x33, t134);
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = bsl_w(t136, x11[t137], t134);
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = bsl_w(t120, t134, x11[t138]);
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z4;
				let t142 = t120 & t140;
				let t143 = t120 & !t140;
				{
					t141 = bsl_w(t142, x33, t141);
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = bsl_w(t143, x12[t144], t141);
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = bsl_w(t120, t141, x12[t145]);
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147 = !x23;
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150 = t147 | t149;
				let mut t151 = Z2;
				let t152 = t120 & t150;
				let t153 = t120 & !t150;
				{
					t151 = bsl_r(t152, t35, t151);
				}
				{
					t151 = bsl_r(t153, t10, t151);
				}
				let t154 = x18[t146] + t151;
				x18[t146] = bsl_r(t120, t154, x18[t146]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = bsl_w(t120, x33, x13[t155]);
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = i3d2399c3f172273a(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = words4(x35_0);
				let t165 = words4(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = i9d36d878d8d1dbaf(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = words4(x36_0);
				let t171 = words4(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i1d982a365fc955e1(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = bsl_w(t120, x35_0, x14[t175]);
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = bsl_w(t120, x35_8, x16[t176]);
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = bsl_w(t120, x36_0, x15[t177]);
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = bsl_w(t120, x36_8, x17[t178]);
				let t179 = t120 & live;
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181 = t112 & live;
			let t182 = x28 + t35;
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186 = clt_r(t185, x4);
			t184 = t184 & t186;
			if !any(&t184) { break; }
			let t187: R<2>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = words2(x2);
				let t190 = words2(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
					let t194 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = regs2(t191);
			} else {
				let t195 = splat(x37);
				t187 = i9dc3d0eee19dc4fc(l, lid0, t184, x0b.wrapping_add(72u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t197, 184);
			let t199: R<2> = lo(x38);
			let t200 = t198 + cat_w(t199, Z2);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t202, 184);
			let t204 = splat(8u32);
			let t205 = x38 + t204;
			let t206: R<2> = lo(t205);
			let t207 = t203 + cat_w(t206, Z2);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t209, 184);
			let t211 = splat(16u32);
			let t212 = x38 + t211;
			let t213: R<2> = lo(t212);
			let t214 = t210 + cat_w(t213, Z2);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t216, 184);
			let t218 = splat(24u32);
			let t219 = x38 + t218;
			let t220: R<2> = lo(t219);
			let t221 = t217 + cat_w(t220, Z2);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t223, 184);
			let t225 = splat(32u32);
			let t226 = x38 + t225;
			let t227: R<2> = lo(t226);
			let t228 = t224 + cat_w(t227, Z2);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t230, 184);
			let t232 = splat(40u32);
			let t233 = x38 + t232;
			let t234: R<2> = lo(t233);
			let t235 = t231 + cat_w(t234, Z2);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[r])));
			let mut t238 = Z2;
			let t239 = t184 & t237;
			let t240 = t184 & !t237;
			{
				let t241 = splat(65536u32);
				t238 = bsl_r(t239, t241, t238);
			}
			{
				t238 = bsl_r(t240, t10, t238);
			}
			let t242 = x18[t236] | t238;
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t243, 184);
			let t245 = splat(56u32);
			let t246 = x38 + t245;
			let t247: R<2> = lo(t246);
			let t248 = t244 + cat_w(t247, Z2);
			sta_u32(t248, t184, t242);
			let t249 = t184 & live;
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `ch_bound`.
pub(super) unsafe fn i54bcb1da4862f156(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(12u32);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x4, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(2u32);
		let t3 = x4 + t2;
		let t4 = splat(4u32);
		let t5 = t4 * t3;
		let t6 = x1 + t5;
		let t7 = ix_on(t0, t6);
		x5 = ld_u32(x0 as *const u8, t7, 1);
		x6 = 0u32;
		let mut t8 = t0;
		loop {
			let t9 = splat(x6);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11 = splat(8u32);
			let t12 = x4 + t11;
			let t13 = splat(4u32.wrapping_mul(x6));
			x7 = t12 + t13;
			let t14 = cge_r(x7, x2);
			let t15 = t8 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t8 & live;
			if any(&t17) {
				let t18 = t4 * x7;
				let t19 = x1 + t18;
				let t20 = ix_on(t17, t19);
				let t21 = ld_u32(x0 as *const u8, t20, 1);
				let t22 = splat(1u32);
				let t23 = ceq_r(t21, t22);
				let t24 = t17 & t23;
				let mut t25: R<2> = t23;
				if any(&t24) {
					let t26 = x7 + t2;
					let t27: R<4>;
					let t28 = bits(&t24);
					if t28.count_ones() <= 2 {
						let t29 = words2(x1);
						let t30 = words2(t26);
						let mut t31 = [0u32; 16];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x0, t29[j], t30[j]);
							let t34: u64 = t33 as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t27 = regs4(t31);
					} else {
						t27 = i89189c3cbb151930(l, lid0, t24, x0, x1, t26);
					}
					let t35 = eq64(t27, x3);
					t25 = bsl_r(t24, t35, t25);
				}
				let t36 = t17 & t25;
				{
					res = bsl_r(t36, x7, res);
					live = live & !t36;
				}
			}
			let t37 = t8 & live;
			let t38 = x6;
			x6 = x6.wrapping_add(1u32);
			t8 = t8 & live;
		}
		let t39 = t0 & live;
		if any(&t39) {
			let t40 = t4 * x5;
			let t41 = splat(8u32);
			let t42 = t41 + t40;
			x4 = x4 + t42;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t43 = splat(4294967295u32);
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_header_items_inner`.
pub(super) unsafe fn i54c942f5d2e1aa94(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7d95f306e190d22a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7d95f306e190d22a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_is_statement`.
pub(super) unsafe fn i54e2463060880eb8(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		let t2 = Z2;
		t0 = ceq_r(t1, t2);
	}
	let mut t3: R<2> = t0;
	if any(&t0) {
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i634a554b1170625f(l, lid0, t0, x0, x1);
		}
		t3 = bsl_r(t0, t4, t3);
	}
	res = t3;
	return res;
}

/// `fx_runs`.
pub(super) unsafe fn i5529e19255337dce(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i09ae6b003498f218(l, lid0, live, x0, t4);
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i552b0d9febbf6820(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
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
		let t14 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t13, 40);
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
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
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
							let t123 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
							t121[j] = t123;
						}
						t119 = regs2(t121);
					} else {
						t119 = i44320737b8ba6a8a(l, lid0, t118, x0b, x0i);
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
						let t134 = i29f65ca31f6a7bd9(l, lid0, t124, x0b, x0i, x16, t133);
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

/// `ix_less`.
pub(super) unsafe fn i552f5e98072c429a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x8, mut x9, mut x11, mut x14, mut x15] = [Z2; 8];
	let [mut x6, mut x7, mut x12, mut x13] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t1, 112);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t4, 112);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = cne_r(x3, x4);
	let t8 = live & t7;
	{
		let t9 = clt_r(x3, x4);
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 112);
		let t12 = cge_r(x3, t11);
		let t13 = live & t12;
		if any(&t13) {
			let t14 = ix_on(t13, t0);
			let t15 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t14, 112);
			let t16 = ix_on(t13, t0);
			let t17 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t16, 112);
			let t18 = x3 - t17;
			let t19: R<2>;
			let t20 = bits(&t13);
			if t20.count_ones() <= 2 {
				let t21 = words4(t15);
				let t22 = words2(t18);
				let mut t23 = [0u32; 8];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ife423366230c8253(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					t23[j] = t25;
				}
				t19 = regs2(t23);
			} else {
				t19 = i01c3737e505defc3(l, lid0, t13, t15, t18);
			}
			x5 = t19;
			let t26 = ix_on(t13, t0);
			let t27 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t26, 112);
			let mut t28x = [0u32; 8];
			let mut t28y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t28x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t28y.as_mut_ptr().add(4 * r), t27[r]); }
			for j in 0..8 { t28x[j] = (t28x[j] as u32).checked_rem(t28y[j] as u32).unwrap_or(0) as u32; }
			let t29: R<2> = R([vld1q_u32(t28x.as_ptr().add(0)), vld1q_u32(t28x.as_ptr().add(4))]);
			x6 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t29, x5);
			let t30 = ix_on(t13, t0);
			let t31 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t30, 112);
			let mut t32x = [0u32; 8];
			let mut t32y = [0u32; 8];
			for r in 0..2 { vst1q_u32(t32x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t32y.as_mut_ptr().add(4 * r), t31[r]); }
			for j in 0..8 { t32x[j] = (t32x[j] as u32).checked_rem(t32y[j] as u32).unwrap_or(0) as u32; }
			let t33: R<2> = R([vld1q_u32(t32x.as_ptr().add(0)), vld1q_u32(t32x.as_ptr().add(4))]);
			x7 = i86475c2069432f04(l, lid0, t13, x0b.wrapping_add(40u64 as usize), x0i, t33, x5);
			let t34 = ne64(x6, x7);
			let mut t35 = Z2;
			let t36 = t13 & t34;
			let t37 = t13 & !t34;
			{
				let t38 = lt64s(x6, x7);
				let t39: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
				t35 = bsl_r(t36, t39, t35);
			}
			{
				let t40 = clt_r(x1, x2);
				let t41: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
				t35 = bsl_r(t37, t41, t35);
			}
			let t42 = tst_r(t35, t35);
			res = bsl_r(t13, t42, res);
			live = live & !t13;
		}
		if any(&live) {
			let t43 = ix_on(live, t0);
			let t44 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t43, 112);
			let t45 = cge_r(x3, t44);
			let t46 = live & t45;
			if any(&t46) {
				let t47 = ix_on(t46, t0);
				let t48 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t47, 112);
				let t49 = splat(120u32);
				let t50 = x3 * t49;
				x8 = t48 + t50;
				let t51 = ix_on(t46, t0);
				let t52 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t51, 112);
				let t53 = Z2;
				let t54 = x8 + t53;
				let t55: R<2> = lo(t54);
				let t56 = t52 + cat_w(t55, Z2);
				x9 = lda_u32(t56, t46);
				x10 = 0u32;
				let mut t57 = t46;
				loop {
					let t58 = splat(x10);
					let t59 = clt_r(t58, x9);
					t57 = t57 & t59;
					if !any(&t57) { break; }
					let t60 = ix_on(t57, t0);
					let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 112);
					let t62: R<2> = lo(x8);
					let t63 = t61 + cat_w(t62, Z2);
					let t64 = t63 + splat64(8u64);
					let t65 = t64 + splat64(2u32.wrapping_mul(x10) as u64);
					x11 = lda_u16(t65, t57);
					let t66 = ix_on(t57, t0);
					let t67 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t66, 112);
					let mut t68x = [0u32; 8];
					let mut t68y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t68x.as_mut_ptr().add(4 * r), x1[r]); vst1q_u32(t68y.as_mut_ptr().add(4 * r), t67[r]); }
					for j in 0..8 { t68x[j] = (t68x[j] as u32).checked_rem(t68y[j] as u32).unwrap_or(0) as u32; }
					let t69: R<2> = R([vld1q_u32(t68x.as_ptr().add(0)), vld1q_u32(t68x.as_ptr().add(4))]);
					x12 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t69, x11);
					let t70 = ix_on(t57, t0);
					let t71 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t70, 112);
					let mut t72x = [0u32; 8];
					let mut t72y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t72x.as_mut_ptr().add(4 * r), x2[r]); vst1q_u32(t72y.as_mut_ptr().add(4 * r), t71[r]); }
					for j in 0..8 { t72x[j] = (t72x[j] as u32).checked_rem(t72y[j] as u32).unwrap_or(0) as u32; }
					let t73: R<2> = R([vld1q_u32(t72x.as_ptr().add(0)), vld1q_u32(t72x.as_ptr().add(4))]);
					x13 = i86475c2069432f04(l, lid0, t57, x0b.wrapping_add(40u64 as usize), x0i, t73, x11);
					let t74 = ne64(x12, x13);
					let t75 = t57 & t74;
					{
						let t76 = lt64s(x12, x13);
						res = bsl_r(t75, t76, res);
						live = live & !t75;
					}
					let t77 = t57 & live;
					let t78 = x10;
					x10 = x10.wrapping_add(1u32);
					t57 = t57 & live;
				}
				let t79 = t46 & live;
				if any(&t79) {
					let t80 = clt_r(x1, x2);
					res = bsl_r(t79, t80, res);
					live = live & !t79;
				}
			}
			if any(&live) {
				let t81 = ix_on(live, t0);
				let t82 = ld_u64(x0b as *const u8, t81, 112);
				let t83 = ix_on(live, t0);
				let t84 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
				let t85 = splat(8u32);
				let t86 = t85 * x1;
				let t87 = t84 + t86;
				let t88: R<2> = lo(t87);
				let t89 = t82 + cat_w(t88, Z2);
				let t90 = lda_u64(t89, live);
				let t91: R<2> = lo(t90);
				let t92 = ix_on(live, t0);
				let t93 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t92, 112);
				x14 = t91 & t93;
				let t94 = ix_on(live, t0);
				let t95 = ld_u64(x0b as *const u8, t94, 112);
				let t96 = ix_on(live, t0);
				let t97 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t96, 112);
				let t98 = t85 * x2;
				let t99 = t97 + t98;
				let t100: R<2> = lo(t99);
				let t101 = t95 + cat_w(t100, Z2);
				let t102 = lda_u64(t101, live);
				let t103: R<2> = lo(t102);
				let t104 = ix_on(live, t0);
				let t105 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t104, 112);
				x15 = t103 & t105;
				let t106 = cne_r(x14, x15);
				let t107 = live & t106;
				{
					let t108 = clt_r(x14, x15);
					res = bsl_r(t107, t108, res);
					live = live & !t107;
				}
				if any(&live) {
					let t109 = clt_r(x1, x2);
					res = bsl_r(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_lost`.
pub(super) unsafe fn i55481fb557eee282(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	res = t1;
	return res;
}

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

