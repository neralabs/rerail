//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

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

/// `sk_group_add`.
pub(super) unsafe fn i5d7187ddfa3184e3(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x12 = Z2;
	let [mut x11, mut x14] = [Z4; 2];
	let mut live = splat(u32::MAX);
	x7 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), x1, x2);
	x8 = 0u32;
	loop {
		if !(x8 < x7) { break; }
		x9 = x4.wrapping_add(x8);
		x10 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
		let t0 = iota(x9);
		let t1 = splat(x7);
		let t2 = clt_r(t0, t1);
		let mut t3 = Z4;
		let t4 = !t2;
		if any(&t2) {
			let t5: R<4>;
			let t6 = bits(&t2);
			if t6.count_ones() <= 2 {
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), x1, x2, x9.wrapping_add(j as u32), x3);
					t7[j] = vgetq_lane_u32::<0>(t9[0]);
					t7[8 + j] = vgetq_lane_u32::<0>(t9[2]);
				}
				t5 = regs4(t7);
			} else {
				let t10 = splat64(x1 as usize as u64);
				let t11 = splat(x2);
				let t12 = splat(x3);
				t5 = i947fcedc5fa78b41(l, lid0, t2, t10, t11, t0, t12);
			}
			t3 = bsl_w(t2, t5, t3);
		}
		{
			let t13 = splat64(0i64 as u64);
			t3 = bsl_w(t4, t13, t3);
		}
		x11 = t3;
		let mut t14 = splat(if x10 == 3u32 { u32::MAX } else { 0 });
		if !(((x10) == (3u32))) {
			let mut t15 = splat(if x10 == 1u32 { u32::MAX } else { 0 });
			if (((x10) == (1u32))) {
				let t16 = splat(x7);
				let t17 = cge_r(t0, t16);
				let t18 = !t17;
				let mut t19: R<2> = t17;
				if any(&t18) {
					let t20: R<2>;
					let t21 = bits(&t18);
					if t21.count_ones() <= 2 {
						let t22 = words4(x11);
						let mut t23 = [0u32; 8];
						let mut t24 = t21;
						while t24 != 0 {
							let j = t24.trailing_zeros() as usize;
							t24 &= t24 - 1;
							let t25 = i5bb967b4933df6de(l, lid0, splat(u32::MAX), x0, ((t22[8 + j] as u64) << 32 | t22[j] as u64) as i64);
							t23[j] = t25;
						}
						t20 = regs2(t23);
					} else {
						t20 = i68763132ef77cfc5(l, lid0, t18, x0, x11);
					}
					let t26 = splat(4294967295u32);
					let t27 = cne_r(t20, t26);
					t19 = bsl_r(t18, t27, t19);
				}
				t15 = t19;
			}
			t14 = t15;
		}
		x12 = t14;
		let mut t28 = Z2;
		let t29 = !x12;
		{
			let t30 = splat(1u32);
			t28 = bsl_r(x12, t30, t28);
		}
		{
			let t31 = Z2;
			t28 = bsl_r(t29, t31, t28);
		}
		let t32 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t28, x4, x5, arg8);
		let t33 = splat(t32);
		let t34 = ie582e0d07ffefe09(l, lid0, splat(u32::MAX), t33, x4, arg8);
		x13 = t34 != 0u32;
		if x13 {
			let t35 = splat(x7);
			let t36 = clt_r(t0, t35);
			let mut t37 = Z4;
			let t38 = !t36;
			if any(&t36) {
				let t39 = i6fecfff11814710f(l, lid0, t36, x0, x11);
				t37 = bsl_w(t36, t39, t37);
			}
			{
				let t40 = splat64(0u64);
				t37 = bsl_w(t38, t40, t37);
			}
			x14 = t37;
			let t41 = splat(65535u32);
			let t42 = lo(x14) & t41;
			x15 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
			let t43 = shr64(x14, 16u64 as u32);
			let t44: R<2> = lo(t43);
			x16 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t44, x4, x5, arg8);
			let t45 = eq64(x14, splat64(1u64));
			let mut t46 = Z2;
			let t47 = !t45;
			{
				let t48 = splat(1u32);
				t46 = bsl_r(t45, t48, t46);
			}
			{
				let t49 = Z2;
				t46 = bsl_r(t47, t49, t46);
			}
			x17 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t46, x4, x5, arg8);
			if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
			} else {
				let t50 = iota(x4);
				let t51 = Z2;
				let t52 = ceq_r(t50, t51);
				let t53 = live & t52;
				{
					let t54: u32;
					if (((x7).wrapping_sub(x8)) < (x5)) {
						t54 = x7.wrapping_sub(x8);
					} else {
						t54 = x5;
					}
					if any(&t53) { (x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(t54 as u64)); }
					if ((x10) == (1u32)) {
						if any(&t53) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add((x15 as u64).wrapping_add((x16 as u64).wrapping_shl(16u64 as u32)))); }
						if any(&t53) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(x17 as u64)); }
					}
				}
			}
		} else {
			let t55 = iota(x4);
			let t56 = Z2;
			let t57 = ceq_r(t55, t56);
			if any(&t57) {
				let t58: u32;
				if (((x7).wrapping_sub(x8)) < (x5)) {
					t58 = x7;
				} else {
					t58 = x8.wrapping_add(x5);
				}
				let t59 = bits(&t57);
				let mut t60 = t59;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					icc00f4fb8c6e6f33(l, lid0, x0, x1, x2, x3, x8, t58);
				}
			}
		}
		i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
		x8 = x8.wrapping_add(x5);
	}
}

/// `replace_group`.
pub(super) unsafe fn i5dac30955e495e88(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8) {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x10, mut x15, mut x18, mut x22, mut x19_0, mut x23_0, mut x19_4, mut x23_4] = [Z2; 8];
	let mut live = splat(u32::MAX);
	x8 = a0 as u32;
	let t0: u32;
	if ((a1) != (0u32)) {
		t0 = 0u32;
	} else {
		t0 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x2);
	}
	x9 = t0;
	let t1 = Z2;
	x10 = t1;
	let mut t2: bool = a2 != 0u32;
	if !t2 {
		t2 = a1 != 0u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x8 != 4294967295u32;
	}
	let t4: u32;
	if t3 {
		t4 = i890160bc7df05311(l, lid0, splat(u32::MAX), arg0, x8);
	} else {
		t4 = 0u32;
	}
	x11 = t4;
	x12 = x4;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7 = clt_r(t5, t6);
		if !all(&t7) { break; }
		let t8 = ia98998a8dd1ea5f4(l, lid0, splat(u32::MAX), arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		x10 = x10 + t8;
		x12 = x12.wrapping_add(x5);
	}
	let mut t9 = live;
	loop {
		let t10 = iota(x12);
		let t11 = splat(x11);
		let t12 = clt_r(t10, t11);
		t9 = t9 & t12;
		if !any(&t9) { break; }
		let t13 = ia98998a8dd1ea5f4(l, lid0, t9, arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		let t14 = x10 + t13;
		x10 = bsl_r(t9, t14, x10);
		let t15 = t9 & live;
		x12 = x12.wrapping_add(x5);
	}
	x13 = x4;
	loop {
		let t16 = iota(x13);
		let t17 = splat(x9);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = ibef0be2402ef3a34(l, lid0, splat(u32::MAX), arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		x10 = x10 + t19;
		x13 = x13.wrapping_add(x5);
	}
	let mut t20 = live;
	loop {
		let t21 = iota(x13);
		let t22 = splat(x9);
		let t23 = clt_r(t21, t22);
		t20 = t20 & t23;
		if !any(&t20) { break; }
		let t24 = ibef0be2402ef3a34(l, lid0, t20, arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25 = x10 + t24;
		x10 = bsl_r(t20, t25, x10);
		let t26 = t20 & live;
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x10, x4, x5, arg8);
	x10 = splat(t27);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29 = ceq_r(t28, t1);
		let t30 = live & t29;
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = ifdd8b38b53c3bef1(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t32)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x15 = t1;
	x16 = 0u32;
	loop {
		if !(x16 < x11) { break; }
		x17 = x4.wrapping_add(x16);
		let t34 = iota(x17);
		let t35 = splat(x11);
		let t36 = clt_r(t34, t35);
		let mut t37 = Z2;
		let t38 = !t36;
		if any(&t36) {
			let t39 = ia98998a8dd1ea5f4(l, lid0, t36, arg0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = bsl_r(t36, t39, t37);
		}
		{
			t37 = bsl_r(t38, t1, t37);
		}
		x18 = t37;
		let t40 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x18, x4, x5, arg8);
		let t41 = iota(0u32);
		x19_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x19_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42 = cne_r(x18, t1);
		let t43 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t44 = t42 & t43;
		if any(&t44) {
			let t45 = splat(x14);
			let t46 = t45 + x15;
			let t47 = t46 + x19_0;
			let t48 = ia98998a8dd1ea5f4(l, lid0, t44, arg0, x8, x17, x2, a3, a1, x3, t47);
		}
		x15 = x15 + x19_4;
		x16 = x16.wrapping_add(x5);
	}
	x20 = 0u32;
	loop {
		if !(x20 < x9) { break; }
		x21 = x4.wrapping_add(x20);
		let t49 = iota(x21);
		let t50 = splat(x9);
		let t51 = clt_r(t49, t50);
		let mut t52 = Z2;
		let t53 = !t51;
		if any(&t51) {
			let t54 = ibef0be2402ef3a34(l, lid0, t51, arg0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = bsl_r(t51, t54, t52);
		}
		{
			t52 = bsl_r(t53, t1, t52);
		}
		x22 = t52;
		let t55 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x22, x4, x5, arg8);
		let t56 = iota(0u32);
		x23_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x23_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		let t57 = cne_r(x22, t1);
		let t58 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t59 = t57 & t58;
		if any(&t59) {
			let t60 = splat(x14);
			let t61 = t60 + x15;
			let t62 = t61 + x23_0;
			let t63 = ibef0be2402ef3a34(l, lid0, t59, arg0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = x15 + x23_4;
		x20 = x20.wrapping_add(x5);
	}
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

/// `probe_cmp_at`.
#[inline]
pub(super) unsafe fn i5fc391e069907879(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + splat64(16u64);
	let t1 = i6d58e900e564e886(l, lid0, live, x0, x1);
	res = i897a13b4373eab69(l, lid0, live, x0, t0, t1, x2);
	return res;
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

/// `ix_place_pass`.
pub(super) unsafe fn i60202f55ef180494(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: R<2>, x7: u32) {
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
	let t7 = ic70191cbe3147f15(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = splat(x9);
	let t11 = t10 + t9;
	let t12 = words2(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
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

/// `ic_get`.
pub(super) unsafe fn i606e855b67d5c0dc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z2; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x2, t4);
	let t6 = live & t5;
	{
		res = bsl_w(t6, x5, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = splat(1u32);
		let t8 = ceq_r(x2, t7);
		let t9 = live & t8;
		if any(&t9) {
			let t10: R<4>;
			let t11 = bits(&t9);
			if t11.count_ones() <= 2 {
				let t12 = words4(x0);
				let mut t13 = [0u32; 16];
				let mut t14 = t11;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
					let t16: u64 = t15 as usize as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t10 = regs4(t13);
			} else {
				t10 = i6a77f5b9a2577c76(l, lid0, t9, x0);
			}
			let t17: R<2> = lo(x1);
			let t18: R<2> = lo(x3);
			let t19 = cat_w(t17, Z2) * cat_w(t18, Z2);
			let t20: R<4>;
			let t21 = bits(&t9);
			if t21.count_ones() <= 2 {
				let t22 = words2(x3);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = regs4(t23);
			} else {
				t20 = i8f3062660cf2841b(l, lid0, t9, x3);
			}
			let t27: R<4>;
			let t28 = bits(&t9);
			if t28.count_ones() <= 2 {
				let t29 = words4(t10);
				let t30 = words4(t19);
				let t31 = words4(t20);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, (t30[8 + j] as u64) << 32 | t30[j] as u64, (t31[8 + j] as u64) << 32 | t31[j] as u64);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t27 = regs4(t32);
			} else {
				t27 = if686c342a652ee2a(l, lid0, t9, t10, t19, t20);
			}
			let t36 = x5 + t27;
			res = bsl_w(t9, t36, res);
			live = live & !t9;
		}
		if any(&live) {
			let t37 = splat(2u32);
			let t38 = ceq_r(x2, t37);
			let t39 = live & t38;
			if any(&t39) {
				x6 = t4;
				let t40 = x0 + splat64(16u64);
				x7 = lda_u32(t40, t39);
				let mut t41 = t39;
				loop {
					let t42 = x7 - x6;
					let t43 = cgt_r(t42, t7);
					t41 = t41 & t43;
					if !any(&t41) { break; }
					let t44 = x6 + x7;
					x8 = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32(-1))));
					let t45: R<2>;
					let t46 = bits(&t41);
					if t46.count_ones() <= 2 {
						let t47 = words4(x0);
						let t48 = words2(x8);
						let mut t49 = [0u32; 8];
						let mut t50 = t46;
						while t50 != 0 {
							let j = t50.trailing_zeros() as usize;
							t50 &= t50 - 1;
							let t51 = ia8b423c11546ccb5(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
							t49[j] = t51;
						}
						t45 = regs2(t49);
					} else {
						t45 = id3dcf45f96c227e1(l, lid0, t41, x0, x8);
					}
					let t52 = cle_r(t45, x1);
					let t53 = t41 & t52;
					{
						x6 = bsl_r(t53, x8, x6);
					}
					let t54 = t41 & !t52;
					{
						x7 = bsl_r(t54, x8, x7);
					}
				}
				let t55: R<4>;
				let t56 = bits(&t39);
				if t56.count_ones() <= 2 {
					let t57 = words4(x0);
					let mut t58 = [0u32; 16];
					let mut t59 = t56;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8);
						let t61: u64 = t60 as usize as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t55 = regs4(t58);
				} else {
					t55 = i6a77f5b9a2577c76(l, lid0, t39, x0);
				}
				let t62: R<2> = lo(x6);
				let t63: R<2> = lo(x3);
				let t64 = cat_w(t62, Z2) * cat_w(t63, Z2);
				let t65: R<4>;
				let t66 = bits(&t39);
				if t66.count_ones() <= 2 {
					let t67 = words2(x3);
					let mut t68 = [0u32; 16];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t67[j]);
						let t71: u64 = t70;
						t68[j] = t71 as u32;
						t68[8 + j] = (t71 >> 32) as u32;
					}
					t65 = regs4(t68);
				} else {
					t65 = i8f3062660cf2841b(l, lid0, t39, x3);
				}
				let t72: R<4>;
				let t73 = bits(&t39);
				if t73.count_ones() <= 2 {
					let t74 = words4(t55);
					let t75 = words4(t64);
					let t76 = words4(t65);
					let mut t77 = [0u32; 16];
					let mut t78 = t73;
					while t78 != 0 {
						let j = t78.trailing_zeros() as usize;
						t78 &= t78 - 1;
						let t79 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, (t75[8 + j] as u64) << 32 | t75[j] as u64, (t76[8 + j] as u64) << 32 | t76[j] as u64);
						let t80: u64 = t79;
						t77[j] = t80 as u32;
						t77[8 + j] = (t80 >> 32) as u32;
					}
					t72 = regs4(t77);
				} else {
					t72 = if686c342a652ee2a(l, lid0, t39, t55, t64, t65);
				}
				let t81 = x5 + t72;
				res = bsl_w(t39, t81, res);
				live = live & !t39;
			}
			if any(&live) {
				let t82 = splat(3u32);
				let t83 = ceq_r(x2, t82);
				let t84 = live & t83;
				if any(&t84) {
					let t85 = ceq_r(x3, t4);
					let mut t86 = Z4;
					let t87 = t84 & t85;
					let t88 = t84 & !t85;
					{
						let t89 = splat64(0u64);
						t86 = bsl_w(t87, t89, t86);
					}
					if any(&t88) {
						let t90: R<4>;
						let t91 = bits(&t88);
						if t91.count_ones() <= 2 {
							let t92 = words4(x0);
							let mut t93 = [0u32; 16];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8);
								let t96: u64 = t95 as usize as u64;
								t93[j] = t96 as u32;
								t93[8 + j] = (t96 >> 32) as u32;
							}
							t90 = regs4(t93);
						} else {
							t90 = i6a77f5b9a2577c76(l, lid0, t88, x0);
						}
						let t97: R<2> = lo(x1);
						let t98: R<2> = lo(x3);
						let t99 = cat_w(t97, Z2) * cat_w(t98, Z2);
						let t100: R<4>;
						let t101 = bits(&t88);
						if t101.count_ones() <= 2 {
							let t102 = words2(x3);
							let mut t103 = [0u32; 16];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t102[j]);
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[8 + j] = (t106 >> 32) as u32;
							}
							t100 = regs4(t103);
						} else {
							t100 = i8f3062660cf2841b(l, lid0, t88, x3);
						}
						let t107: R<4>;
						let t108 = bits(&t88);
						if t108.count_ones() <= 2 {
							let t109 = words4(t90);
							let t110 = words4(t99);
							let t111 = words4(t100);
							let mut t112 = [0u32; 16];
							let mut t113 = t108;
							while t113 != 0 {
								let j = t113.trailing_zeros() as usize;
								t113 &= t113 - 1;
								let t114 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, (t110[8 + j] as u64) << 32 | t110[j] as u64, (t111[8 + j] as u64) << 32 | t111[j] as u64);
								let t115: u64 = t114;
								t112[j] = t115 as u32;
								t112[8 + j] = (t115 >> 32) as u32;
							}
							t107 = regs4(t112);
						} else {
							t107 = if686c342a652ee2a(l, lid0, t88, t90, t99, t100);
						}
						t86 = bsl_w(t88, t107, t86);
					}
					x9 = t86;
					let t116 = x0 + splat64(32u64);
					let t117 = lda_u64(t116, t84);
					let t118: R<4>;
					let t119 = bits(&t84);
					if t119.count_ones() <= 2 {
						let t120 = words2(x1);
						let t121 = words4(t117);
						let mut t122 = [0u32; 16];
						let mut t123 = t119;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124 = i65def697ce86e620(l, lid0, splat(u32::MAX), t120[j], ((t121[8 + j] as u64) << 32 | t121[j] as u64) as i64);
							let t125: u64 = t124 as u64;
							t122[j] = t125 as u32;
							t122[8 + j] = (t125 >> 32) as u32;
						}
						t118 = regs4(t122);
					} else {
						t118 = i3a0e1f38775a9b72(l, lid0, t84, x1, t117);
					}
					let t126 = x5 + t118;
					let t127 = x0 + splat64(40u64);
					let t128 = lda_u64(t127, t84);
					let t129 = t126 + t128;
					let t130 = t129 + x9;
					res = bsl_w(t84, t130, res);
					live = live & !t84;
				}
				if any(&live) {
					let t131 = splat(4u32);
					let t132 = ceq_r(x2, t131);
					let t133 = live & t132;
					if any(&t133) {
						let t134: R<4>;
						let t135 = bits(&t133);
						if t135.count_ones() <= 2 {
							let t136 = words4(x0);
							let mut t137 = [0u32; 16];
							let mut t138 = t135;
							while t138 != 0 {
								let j = t138.trailing_zeros() as usize;
								t138 &= t138 - 1;
								let t139 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8);
								let t140: u64 = t139 as usize as u64;
								t137[j] = t140 as u32;
								t137[8 + j] = (t140 >> 32) as u32;
							}
							t134 = regs4(t137);
						} else {
							t134 = i33587c85458ef7c7(l, lid0, t133, x0);
						}
						x10 = t134;
						let t141 = addrs_w(x10, t133);
						x11 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))));
						let t142 = x0 + splat64(16u64);
						let t143 = lda_u32(t142, t133);
						let t144: R<4>;
						let t145 = bits(&t133);
						if t145.count_ones() <= 2 {
							let t146 = words2(t143);
							let t147 = words2(x3);
							let mut t148 = [0u32; 16];
							let mut t149 = t145;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = ic5274842bcb4f6c2(l, lid0, splat(u32::MAX), (t146[j] as usize).wrapping_mul(1) as u64, t147[j]);
								let t151: u64 = t150;
								t148[j] = t151 as u32;
								t148[8 + j] = (t151 >> 32) as u32;
							}
							t144 = regs4(t148);
						} else {
							t144 = i866b976066f8d2a7(l, lid0, t133, core::ptr::null::<u8>(), t143, x3);
						}
						x12 = t144 * splat64(64u64);
						let t152: R<2> = lo(x11);
						let t153: R<2> = lo(x3);
						let t154 = cat_w(t152, Z2) * cat_w(t153, Z2);
						let t155: R<4>;
						let t156 = bits(&t133);
						if t156.count_ones() <= 2 {
							let t157 = words2(x3);
							let mut t158 = [0u32; 16];
							let mut t159 = t156;
							while t159 != 0 {
								let j = t159.trailing_zeros() as usize;
								t159 &= t159 - 1;
								let t160 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t157[j]);
								let t161: u64 = t160;
								t158[j] = t161 as u32;
								t158[8 + j] = (t161 >> 32) as u32;
							}
							t155 = regs4(t158);
						} else {
							t155 = i8f3062660cf2841b(l, lid0, t133, x3);
						}
						let t162: R<4>;
						let t163 = bits(&t133);
						if t163.count_ones() <= 2 {
							let t164 = words4(x10);
							let t165 = words4(t154);
							let t166 = words4(t155);
							let mut t167 = [0u32; 16];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t164[8 + j] as u64) << 32 | t164[j] as u64) as usize as *const u8, (t165[8 + j] as u64) << 32 | t165[j] as u64, (t166[8 + j] as u64) << 32 | t166[j] as u64);
								let t170: u64 = t169;
								t167[j] = t170 as u32;
								t167[8 + j] = (t170 >> 32) as u32;
							}
							t162 = regs4(t167);
						} else {
							t162 = if686c342a652ee2a(l, lid0, t133, x10, t154, t155);
						}
						x13 = t162;
						let t171: R<2> = lo(x11);
						let t172: R<2> = lo(x4);
						let t173 = cat_w(t171, Z2) * cat_w(t172, Z2);
						let t174 = x12 + t173;
						let t175: R<4>;
						let t176 = bits(&t133);
						if t176.count_ones() <= 2 {
							let t177 = words2(x4);
							let mut t178 = [0u32; 16];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t177[j]);
								let t181: u64 = t180;
								t178[j] = t181 as u32;
								t178[8 + j] = (t181 >> 32) as u32;
							}
							t175 = regs4(t178);
						} else {
							t175 = i8f3062660cf2841b(l, lid0, t133, x4);
						}
						let t182: R<4>;
						let t183 = bits(&t133);
						if t183.count_ones() <= 2 {
							let t184 = words4(x10);
							let t185 = words4(t174);
							let t186 = words4(t175);
							let mut t187 = [0u32; 16];
							let mut t188 = t183;
							while t188 != 0 {
								let j = t188.trailing_zeros() as usize;
								t188 &= t188 - 1;
								let t189 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8, (t185[8 + j] as u64) << 32 | t185[j] as u64, (t186[8 + j] as u64) << 32 | t186[j] as u64);
								let t190: u64 = t189;
								t187[j] = t190 as u32;
								t187[8 + j] = (t190 >> 32) as u32;
							}
							t182 = regs4(t187);
						} else {
							t182 = if686c342a652ee2a(l, lid0, t133, x10, t174, t175);
						}
						x14 = t182;
						let t191 = splat(127u32);
						x15 = lo(x14) & t191;
						let t192: R<4>;
						let t193 = bits(&t133);
						if t193.count_ones() <= 2 {
							let t194 = words4(x0);
							let mut t195 = [0u32; 16];
							let mut t196 = t193;
							while t196 != 0 {
								let j = t196.trailing_zeros() as usize;
								t196 &= t196 - 1;
								let t197 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8);
								let t198: u64 = t197 as usize as u64;
								t195[j] = t198 as u32;
								t195[8 + j] = (t198 >> 32) as u32;
							}
							t192 = regs4(t195);
						} else {
							t192 = i6a77f5b9a2577c76(l, lid0, t133, x0);
						}
						let t199 = shr64(x14, 7u64 as u32);
						let t200 = x1 & t191;
						let t201: R<2> = lo(t200);
						let t202: R<2> = lo(x15);
						let t203 = cat_w(t201, Z2) * cat_w(t202, Z2);
						let t204 = t199 + t203;
						let t205: R<4>;
						let t206 = bits(&t133);
						if t206.count_ones() <= 2 {
							let t207 = words2(x15);
							let mut t208 = [0u32; 16];
							let mut t209 = t206;
							while t209 != 0 {
								let j = t209.trailing_zeros() as usize;
								t209 &= t209 - 1;
								let t210 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t207[j]);
								let t211: u64 = t210;
								t208[j] = t211 as u32;
								t208[8 + j] = (t211 >> 32) as u32;
							}
							t205 = regs4(t208);
						} else {
							t205 = i8f3062660cf2841b(l, lid0, t133, x15);
						}
						let t212: R<4>;
						let t213 = bits(&t133);
						if t213.count_ones() <= 2 {
							let t214 = words4(t192);
							let t215 = words4(t204);
							let t216 = words4(t205);
							let mut t217 = [0u32; 16];
							let mut t218 = t213;
							while t218 != 0 {
								let j = t218.trailing_zeros() as usize;
								t218 &= t218 - 1;
								let t219 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t214[8 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, (t215[8 + j] as u64) << 32 | t215[j] as u64, (t216[8 + j] as u64) << 32 | t216[j] as u64);
								let t220: u64 = t219;
								t217[j] = t220 as u32;
								t217[8 + j] = (t220 >> 32) as u32;
							}
							t212 = regs4(t217);
						} else {
							t212 = if686c342a652ee2a(l, lid0, t133, t192, t204, t205);
						}
						x16 = t212;
						let t221 = x5 + x13;
						let t222 = t221 + x16;
						res = bsl_w(t133, t222, res);
						live = live & !t133;
					}
					if any(&live) {
						let t223: R<4>;
						let t224 = bits(&live);
						if t224.count_ones() <= 2 {
							let t225 = words4(x0);
							let mut t226 = [0u32; 16];
							let mut t227 = t224;
							while t227 != 0 {
								let j = t227.trailing_zeros() as usize;
								t227 &= t227 - 1;
								let t228 = i4d701c88fb99c125(l, lid0, splat(u32::MAX), ((t225[8 + j] as u64) << 32 | t225[j] as u64) as usize as *const u8);
								let t229: u64 = t228 as usize as u64;
								t226[j] = t229 as u32;
								t226[8 + j] = (t229 >> 32) as u32;
							}
							t223 = regs4(t226);
						} else {
							t223 = i6a77f5b9a2577c76(l, lid0, live, x0);
						}
						let t230: R<2> = lo(x1);
						let t231: R<2> = lo(x4);
						let t232 = cat_w(t230, Z2) * cat_w(t231, Z2);
						let t233: R<4>;
						let t234 = bits(&live);
						if t234.count_ones() <= 2 {
							let t235 = words2(x4);
							let mut t236 = [0u32; 16];
							let mut t237 = t234;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t235[j]);
								let t239: u64 = t238;
								t236[j] = t239 as u32;
								t236[8 + j] = (t239 >> 32) as u32;
							}
							t233 = regs4(t236);
						} else {
							t233 = i8f3062660cf2841b(l, lid0, live, x4);
						}
						let t240: R<4>;
						let t241 = bits(&live);
						if t241.count_ones() <= 2 {
							let t242 = words4(t223);
							let t243 = words4(t232);
							let t244 = words4(t233);
							let mut t245 = [0u32; 16];
							let mut t246 = t241;
							while t246 != 0 {
								let j = t246.trailing_zeros() as usize;
								t246 &= t246 - 1;
								let t247 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, (t243[8 + j] as u64) << 32 | t243[j] as u64, (t244[8 + j] as u64) << 32 | t244[j] as u64);
								let t248: u64 = t247;
								t245[j] = t248 as u32;
								t245[8 + j] = (t248 >> 32) as u32;
							}
							t240 = regs4(t245);
						} else {
							t240 = if686c342a652ee2a(l, lid0, live, t223, t232, t233);
						}
						x17 = t240;
						let t249: R<4>;
						let t250 = bits(&live);
						if t250.count_ones() <= 2 {
							let t251 = words4(x0);
							let mut t252 = [0u32; 16];
							let mut t253 = t250;
							while t253 != 0 {
								let j = t253.trailing_zeros() as usize;
								t253 &= t253 - 1;
								let t254 = i29b115a976c7bf8e(l, lid0, splat(u32::MAX), ((t251[8 + j] as u64) << 32 | t251[j] as u64) as usize as *const u8);
								let t255: u64 = t254 as usize as u64;
								t252[j] = t255 as u32;
								t252[8 + j] = (t255 >> 32) as u32;
							}
							t249 = regs4(t252);
						} else {
							t249 = i33587c85458ef7c7(l, lid0, live, x0);
						}
						let t256: R<2> = lo(x3);
						let t257 = x17 * cat_w(t256, Z2);
						let t258: R<4>;
						let t259 = bits(&live);
						if t259.count_ones() <= 2 {
							let t260 = words2(x3);
							let mut t261 = [0u32; 16];
							let mut t262 = t259;
							while t262 != 0 {
								let j = t262.trailing_zeros() as usize;
								t262 &= t262 - 1;
								let t263 = i7f6e73bf88b6e7ad(l, lid0, splat(u32::MAX), t260[j]);
								let t264: u64 = t263;
								t261[j] = t264 as u32;
								t261[8 + j] = (t264 >> 32) as u32;
							}
							t258 = regs4(t261);
						} else {
							t258 = i8f3062660cf2841b(l, lid0, live, x3);
						}
						let t265: R<4>;
						let t266 = bits(&live);
						if t266.count_ones() <= 2 {
							let t267 = words4(t249);
							let t268 = words4(t257);
							let t269 = words4(t258);
							let mut t270 = [0u32; 16];
							let mut t271 = t266;
							while t271 != 0 {
								let j = t271.trailing_zeros() as usize;
								t271 &= t271 - 1;
								let t272 = i2227fffacd1c5c72(l, lid0, splat(u32::MAX), ((t267[8 + j] as u64) << 32 | t267[j] as u64) as usize as *const u8, (t268[8 + j] as u64) << 32 | t268[j] as u64, (t269[8 + j] as u64) << 32 | t269[j] as u64);
								let t273: u64 = t272;
								t270[j] = t273 as u32;
								t270[8 + j] = (t273 >> 32) as u32;
							}
							t265 = regs4(t270);
						} else {
							t265 = if686c342a652ee2a(l, lid0, live, t249, t257, t258);
						}
						let t274 = x5 + t265;
						res = bsl_w(live, t274, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sort_items`.
pub(super) unsafe fn i60cf6e3c2e5b27a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i0b330979f772dc9c(l, lid0, live, x0);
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

/// `ix_of`.
pub(super) unsafe fn i6111554c931ebeae(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 224]; 8] {
	let mut x2 = [[0u8; 224]; 8];
	let mut live = k;
	let mut res: [[u8; 224]; 8] = [[0u8; 224]; 8];
	if !any(&live) { return res; }
	let t0 = i47b8dec055706346(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(224)) as *mut u8, 208); } }
	let t2 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t3 = splat(t2);
	let t4 = iota(0u32);
	let t5 = words2(t4);
	stj_u32(live, t3, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(208u64 as usize) as *mut u8).add(t5[j] as usize * 224));
	let t6 = ix_on(live, t4);
	let t7 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(208u64 as usize) as *const u8, t6, 224);
	let t8 = i299ded9202e9e976(l, lid0, live, x1, t7);
	let t9 = words2(t4);
	stj_u32(live, t8, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(212u64 as usize) as *mut u8).add(t9[j] as usize * 224));
	let t10 = ix_on(live, t4);
	let t11 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(208u64 as usize) as *const u8, t10, 224);
	let t12 = splat(8u32);
	let t13 = t11 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x1 as *const u8, t14, 1);
	let t16 = words2(t4);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(216u64 as usize) as *mut u8).add(t16[j] as usize * 224));
	let t17 = splat(1u32);
	let t18 = words2(t4);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t18[j] as usize * 224));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t4);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t20, 224);
		let t22 = ix_on(t19, t4);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(212u64 as usize) as *const u8, t22, 224);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t4);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *const u8, t25, 224);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t4);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(220u64 as usize) as *mut u8).add(t29[j] as usize * 224));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(224)) as *const [u8; 224]).read_unaligned(); } }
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

/// `phase_sketch`.
pub(super) unsafe fn i615c28d0708d982b(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z2;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = if760e5411abc21d8(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i73dce52077d13813(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		i8658ba6f8ff7fb00(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x15 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x1);
	x16 = ieae8c45a690e4b58(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z2;
		let t6 = ceq_r(t4, t5);
		let t7 = live & t6;
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<2>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 8];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ie2e650408f56415c(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = regs2(t13);
				t10 = !t11;
			}
			let t16 = t10 & t7;
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	i5d7187ddfa3184e3(l, lid0, x9, x1, x15, x3, x4, x5, arg8);
	iea7cb5f1aa6c0ca8(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = iee8fcca0b7354292(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t19 = iota(x4);
		let t20 = Z2;
		let t21 = ceq_r(t19, t20);
		let t22 = live & t21;
		{
			let t23 = splat(8u32);
			let t24 = i9768c76b245be2e4(l, lid0, t22, arg5, 1u32, x17, t23);
			let t25 = bits(&t22);
			if t25 != 0 {
			    let j = 31 - t25.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t26 = iee8fcca0b7354292(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t27 = iota(x4);
		let t28 = Z2;
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		{
			let t31: R<2>;
			let t32 = bits(&t30);
			let mut t33 = [0u32; 8];
			let mut t34 = t32;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t33[j] = t35;
			}
			t31 = regs2(t33);
			let t36 = splat(8u32.wrapping_mul(x3));
			let t37 = t31 + t36;
			let t38 = bits(&t30);
			let t39 = words2(t37);
			let t40 = words2(x17);
			let mut t41 = t38;
			while t41 != 0 {
				let j = t41.trailing_zeros() as usize;
				t41 &= t41 - 1;
				i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t39[j], x18, t40[j], 1u32);
			}
		}
	}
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

/// `named_blocks_named_blocks_inner`.
pub(super) unsafe fn i61d4aaf686f49285(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	x22 = i890160bc7df05311(l, lid0, splat(u32::MAX), arg0, x18);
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
			let t26 = i19ece12495d34511(l, lid0, t22, t24, t25, t20);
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
			let t28 = ia7388085fa63ee08(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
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
			let t61 = i45243cba92d5a8ce(l, lid0, x28, t58, t59, t20, t60);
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
	let t66 = i907c2facb54ef97c(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = i907c2facb54ef97c(l, lid0, x17, x20, x9, x10, arg8);
}

/// `consolidate_stats_items_inner`.
pub(super) unsafe fn i61fde7082733377a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id07cb0710a1caeb7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id07cb0710a1caeb7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `packed_perm`.
pub(super) unsafe fn i628b15295eef7236(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `k0_item`.
pub(super) unsafe fn i62c0f5c96a482c4c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4: &mut [R<4>; 25], x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t1 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i4083ba1e28798da7(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = bsl_w(live, t15, (*x4)[0]);
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = bsl_w(live, t17, (*x4)[1]);
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = bsl_w(live, t19, (*x4)[2]);
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = bsl_w(live, t21, (*x4)[3]);
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = bsl_w(live, t23, (*x4)[4]);
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = bsl_w(live, t25, (*x4)[5]);
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = bsl_w(live, t27, (*x4)[6]);
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = bsl_w(live, t29, (*x4)[7]);
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = bsl_w(live, t31, (*x4)[8]);
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = bsl_w(live, t33, (*x4)[9]);
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = bsl_w(live, t35, (*x4)[10]);
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = bsl_w(live, t37, (*x4)[11]);
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = bsl_w(live, t39, (*x4)[12]);
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = bsl_w(live, t41, (*x4)[13]);
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = bsl_w(live, t43, (*x4)[14]);
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = bsl_w(live, t45, (*x4)[15]);
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = bsl_w(live, t47, (*x4)[16]);
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = bsl_w(live, t49, (*x4)[17]);
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = bsl_w(live, t51, (*x4)[18]);
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = bsl_w(live, t53, (*x4)[19]);
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = bsl_w(live, t55, (*x4)[20]);
	let t56 = i0f38248479890c42(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	(*x4)[21] = bsl_w(live, t56, (*x4)[21]);
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = bsl_w(live, t57, (*x4)[22]);
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = bsl_w(live, t58, (*x4)[23]);
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = bsl_w(live, t59, (*x4)[24]);
	let t60 = ia4ac07dfdbc72a06(l, lid0, live, x9);
	let t61 = i1bb0b02f9dad0f9f(l, lid0, live, x6, x9);
	let t62 = t2 * x3;
	let t63 = splat(1u32);
	let t64 = t62 + t63;
	let t65 = t6 * t64;
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67 = t66 + t65;
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i62c9fa80473e30d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = id48588353f6918e6(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = tst_r(t8, t8);
	let mut t9 = Z2;
	let t10 = live & x3;
	let t11 = live & !x3;
	{
		let t12 = splat((-1i32) as u32);
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let mut t13 = Z2;
		let t14 = t11 & x4_64;
		let t15 = t11 & !x4_64;
		if any(&t14) {
			let t16 = x2 - x4_44;
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(x4_0);
				let t20 = words2(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = regs2(t21);
			} else {
				t17 = i3a9a1e2bf6fa96be(l, lid0, t14, x4_0, t16);
			}
			t13 = bsl_r(t14, t17, t13);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = bsl_r(t15, t24, t13);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i634a554b1170625f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic5c78929f8acc955(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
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
				let t8 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i9e044b8f013a640e(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10 = clt_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i63bfed21941c735e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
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
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i4f31b190a959fbb2(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i9950b5e15d73cffb(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `n_out`.
pub(super) unsafe fn i64061235876550ca(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `docs_len`.
#[inline]
pub(super) unsafe fn i6416d751ff0676a5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i643aab572f1ef094(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn i6480e056465cad7e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = i71ceda5bf5278232(l, lid0, live, x0, x4, x6);
	let t0: R<4>;
	let t1 = bits(&live);
	let mut t2 = [0u32; 16];
	let mut t3 = t1;
	while t3 != 0 {
		let j = t3.trailing_zeros() as usize;
		t3 &= t3 - 1;
		let t4 = ic8eea3aa1b823a87(l, lid0, x0, x8, x7, x5);
		t2[j] = vgetq_lane_u32::<0>(t4[0]);
		t2[8 + j] = vgetq_lane_u32::<0>(t4[2]);
	}
	t0 = regs4(t2);
	x9 = t0;
	res = x9;
	return res;
}

/// `sk_sign`.
#[inline]
pub(super) unsafe fn i64c2240d64edb36c(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0: i32;
	if ((((x0) & (1u64))) == (0u64)) {
		t0 = 1i32;
	} else {
		t0 = -1i32;
	}
	res = t0;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i65137e85482f52db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: u32, x5: R<2>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t0] & t1;
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4 = x2 + t3;
		let t5 = Z2;
		let t6 = t4 + t5;
		let t7 = words2(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t8], t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = bsl_r(t13, t15, t11);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17 = x2 + t16;
		let t18 = splat(4u32);
		let t19 = t17 + t18;
		let t20 = words2(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23 = x1 + t22;
	let t24 = words2(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26 = x1 + t25;
	let t27 = splat(x4);
	let t28 = words2(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30 = x1 + t29;
	let t31 = splat(x4);
	i56bee6919b727b41(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `item_digest`.
pub(super) unsafe fn i65153baf4cbd29c5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x3);
		let t4 = ic855b66f2442ba49(l, lid0, t0, x0b, x0i, x1, t3);
		let t5: R<4>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = words4(x2);
			let t8 = words4(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t7[8 + j] as u64) << 32 | t7[j] as u64, (t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12: u64 = t11;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t5 = regs4(t9);
		} else {
			let t13 = splat64(0u64);
			t5 = icc0936314fd6ce59(l, lid0, t0, t13, 0u32, x2, t4);
		}
		x2 = bsl_w(t0, t5, x2);
		let t14 = t0 & live;
		let t15 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	let t16 = splat64(0u64);
	let t17 = splat64(24301u64);
	res = icc0936314fd6ce59(l, lid0, live, t16, 0u32, x2, t17);
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn i6516f4dc095add19(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = ib9507f17ac7b4be4(l, lid0, live, x2);
		x5 = iab27b13fd62717fc(l, lid0, live, x2, t0);
		let t1 = ieae8c45a690e4b58(l, lid0, live, x2);
		x6 = iab27b13fd62717fc(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = i9d514009506246fc(l, lid0, live, x2);
		let t3 = iab27b13fd62717fc(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = if760e5411abc21d8(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i09079509f58307b1(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = i068e497978ae1f36(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = ib982d6185cf64269(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i651f2d853389d5f5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = ib2d51d75a7597e02(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `intern_place`.
pub(super) unsafe fn i6539dc1390e92472(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		i77a37cc8c881b22a(l, lid0, x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	ifd980862627f80c9(l, lid0, x0, 56u32, x4.wrapping_add(x3));
	ifd980862627f80c9(l, lid0, x0, 40u32, x5.wrapping_add(x6));
	ifd980862627f80c9(l, lid0, x0, 32u32, x2.wrapping_add(x3));
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn i65bc2b0545fc8d99(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia061ef9dd1b68524(l, lid0, live, x0, &mut (*x1), x2);
	res = ibd647075d33c4e84(l, lid0, live, x0, &mut (*x1), x2, t0);
	return res;
}

