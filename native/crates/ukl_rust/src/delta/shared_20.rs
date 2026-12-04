//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `replace_group`.
pub(super) unsafe fn i680d4a9f40005e6f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8) {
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
		t4 = ic456bd3858f50895(l, lid0, splat(u32::MAX), arg0, x8);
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
		let t8 = ifbf7c7d56ed73c2c(l, lid0, splat(u32::MAX), arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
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
		let t13 = ifbf7c7d56ed73c2c(l, lid0, t9, arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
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
		let t19 = i1867a9775715ffec(l, lid0, splat(u32::MAX), arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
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
		let t24 = i1867a9775715ffec(l, lid0, t20, arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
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
			let t39 = ifbf7c7d56ed73c2c(l, lid0, t36, arg0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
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
			let t48 = ifbf7c7d56ed73c2c(l, lid0, t44, arg0, x8, x17, x2, a3, a1, x3, t47);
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
			let t54 = i1867a9775715ffec(l, lid0, t51, arg0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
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
			let t63 = i1867a9775715ffec(l, lid0, t59, arg0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = x15 + x23_4;
		x20 = x20.wrapping_add(x5);
	}
}

/// `phase_bloom_open`.
pub(super) unsafe fn i68316b089353d6af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, arg5: *const u8) {
    let a0: u32 = (x2.wrapping_add(220usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	x4 = 0u32;
	x5 = ie887d30dd9d84611(l, lid0, live, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = i86be5c68b4e5ff9a(l, lid0, splat(u32::MAX), a0);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = i86be5c68b4e5ff9a(l, lid0, t0, a0);
			t2 = splat(t7);
		}
		x6 = t2;
		x7 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 64u32, 64u32);
		let t8 = splat(8u32);
		let t9 = t8 * x6;
		let t10 = splat(64u32);
		x8 = i9768c76b245be2e4(l, lid0, t0, arg5, 1u32, t9, t10);
		let t11 = splat(4294967295u32);
		let t12 = ceq_r(x7, t11);
		let t13 = ceq_r(x8, t11);
		let t14 = t12 | t13;
		let t15 = t0 & t14;
		{
			live = live & !t15;
		}
		let t16 = t0 & live;
		if any(&t16) {
			let t17 = bits(&t16);
			if t17.count_ones() <= 2 {
				let t18 = words2(x7);
				let t19 = words2(x8);
				let t20 = words2(x6);
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x1, t18[j], t19[j], t20[j], 8u32);
				}
			} else {
				i56bee6919b727b41(l, lid0, t16, x1, x7, x8, x6, 8u32);
			}
			let t22: R<2>;
			let t23 = bits(&t16);
			if t23.count_ones() <= 2 {
				let mut t24 = [0u32; 8];
				let mut t25 = t23;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i189b1b28db1003b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
					t24[j] = t26;
				}
				t22 = regs2(t24);
			} else {
				let t27 = i189b1b28db1003b4(l, lid0, t16, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), x4);
				t22 = splat(t27);
			}
			let t28 = t8 * t22;
			let t29 = splat(400u32);
			let t30 = t29 + t28;
			let t31 = cat_w(lo(x7), Z2);
			let t32 = words2(t30);
			stj_u64(t16, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
		}
		let t33 = t0 & live;
		let t34 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `clif_f16_first_child`.
pub(super) unsafe fn i684e1b77499549c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 27], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i43a25736b1bd76fb(l, lid0, live, x0, &mut (*x1), x2);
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

/// `enc_region`.
pub(super) unsafe fn i68732970d93581a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(words2(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5 = t4 + x2;
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
	}
}

/// `sk_page_at`.
pub(super) unsafe fn i68763132ef77cfc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2 = t0 & t1;
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4 = t2 & t3;
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8: R<2> = lo(x2);
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = bsl_r(t7, t9, t5);
	}
	res = t5;
	return res;
}

/// `probe_may`.
pub(super) unsafe fn i6889341d54229121(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z2; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z4; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	x2 = i09ae6b003498f218(l, lid0, live, t1, x1);
	let t2 = addrs_w(x2, live);
	let t3 = x2 + splat64(432u64);
	let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(432u64 as u64 as usize));
	x3 = t3;
	let t5 = addrs_w(x3, live);
	x4 = 0u32;
	let t6 = x3 + splat64(24u64);
	let t7: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t7[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(x4);
		let t10 = clt_r(t9, x5);
		t8 = t8 & t10;
		if !any(&t8) { break; }
		let mut t11 = Z2;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t12 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t13: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
		let t14 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t16 = x3 + splat64(x6 as u64);
		let t17: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add((x6 as u64) as u64 as usize));
		let t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
		let t19 = splat(16u32);
		let t20 = t18 & t19;
		let t21 = Z2;
		let t22 = cne_r(t20, t21);
		let t23 = x0 + splat64(136u64);
		let t24: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26 = ceq_r(x7, t25);
		let t27 = t22 & t26;
		let t28 = ne64(x8, splat64(0u64));
		x9 = t27 & t28;
		x10 = 0u32;
		let mut t29 = t8;
		loop {
			let t30 = splat(x10);
			let t31 = clt_r(t30, x7);
			let t32 = t31 & x9;
			t29 = t29 & t32;
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<2>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let t38 = words4(x0);
				let mut t39 = [0u32; 8];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x10);
					t39[j] = t41;
				}
				t36 = regs2(t39);
			} else {
				let t42 = splat(x10);
				t36 = icf0024cbfeca44f8(l, lid0, t29, x0, t42);
			}
			let t43 = ceq_r(t35, t36);
			x9 = bsl_r(t29, t43, x9);
			let t44 = t29 & live;
			let t45 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t46 = !x9;
		let t47 = t8 & t46;
		if any(&t47) {
			t11 = t11 | t47;
		}
		let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t8[r], live[r]), t11[r])));
		if any(&t48) {
			let t49: R<4>;
			let t50 = bits(&t48);
			if t50.count_ones() <= 2 {
				let t51 = words4(x0);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, 0u32);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = regs4(t52);
			} else {
				t49 = i67f0783701390ef3(l, lid0, t48, x0, 0u32);
			}
			x11 = t49;
			let t56 = x0 + splat64(136u64);
			let t57: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
			let t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
			let t59 = splat(1u32);
			let t60 = cgt_r(t58, t59);
			let t61 = t48 & t60;
			{
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t62 = t61;
				loop {
					let t63 = x0 + splat64(136u64);
					let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
					let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
					let t66 = splat(x13);
					let t67 = clt_r(t66, t65);
					t62 = t62 & t67;
					if !any(&t62) { break; }
					let t68: R<4>;
					let t69 = bits(&t62);
					if t69.count_ones() <= 2 {
						let t70 = words4(x0);
						let mut t71 = [0u32; 16];
						let mut t72 = t69;
						while t72 != 0 {
							let j = t72.trailing_zeros() as usize;
							t72 &= t72 - 1;
							let t73 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t70[8 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, x13);
							let t74: u64 = t73 as u64;
							t71[j] = t74 as u32;
							t71[8 + j] = (t74 >> 32) as u32;
						}
						t68 = regs4(t71);
					} else {
						t68 = i67f0783701390ef3(l, lid0, t62, x0, x13);
					}
					let t75: R<4>;
					let t76 = bits(&t62);
					if t76.count_ones() <= 2 {
						let t77 = words4(x12);
						let t78 = words4(t68);
						let mut t79 = [0u32; 16];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t77[8 + j] as u64) << 32 | t77[j] as u64, (t78[8 + j] as u64) << 32 | t78[j] as u64);
							let t82: u64 = t81;
							t79[j] = t82 as u32;
							t79[8 + j] = (t82 >> 32) as u32;
						}
						t75 = regs4(t79);
					} else {
						let t83 = splat64(0u64);
						t75 = icc0936314fd6ce59(l, lid0, t62, t83, 0u32, x12, t68);
					}
					x12 = bsl_w(t62, t75, x12);
					let t84 = t62 & live;
					let t85 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t86: R<4>;
				let t87 = bits(&t61);
				if t87.count_ones() <= 2 {
					let t88 = words4(x12);
					let mut t89 = [0u32; 16];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t88[8 + j] as u64) << 32 | t88[j] as u64, 24301u64);
						let t92: u64 = t91;
						t89[j] = t92 as u32;
						t89[8 + j] = (t92 >> 32) as u32;
					}
					t86 = regs4(t89);
				} else {
					let t93 = splat64(0u64);
					let t94 = splat64(24301u64);
					t86 = icc0936314fd6ce59(l, lid0, t61, t93, 0u32, x12, t94);
				}
				x11 = bsl_w(t61, t86, x11);
			}
			let t95: R<2> = lo(x8);
			let t96: R<4>;
			let t97 = bits(&t48);
			if t97.count_ones() <= 2 {
				let t98 = words4(x11);
				let mut t99 = [0u32; 16];
				let mut t100 = t97;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i8e2182a05471c889(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[8 + j] as u64) << 32 | t98[j] as u64);
					let t102: u64 = t101;
					t99[j] = t102 as u32;
					t99[8 + j] = (t102 >> 32) as u32;
				}
				t96 = regs4(t99);
			} else {
				t96 = i25de595641eb1ce0(l, lid0, t48, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t103: R<2>;
			let t104 = bits(&t48);
			if t104.count_ones() <= 2 {
				let t105 = words4(x2);
				let t106 = words2(t95);
				let t107 = words4(t96);
				let mut t108 = [0u32; 8];
				let mut t109 = t104;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = idd8e6923d9c78178(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j], (t107[8 + j] as u64) << 32 | t107[j] as u64);
					t108[j] = t110;
				}
				t103 = regs2(t108);
			} else {
				t103 = i3a94647ffd1fbc72(l, lid0, t48, x2, t95, t96);
			}
			let t111 = ceq_r(t103, t21);
			let t112 = t48 & t111;
			{
				let t113 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t112, t113, res);
				live = live & !t112;
			}
		}
		let t114 = t8 & live;
		let t115 = x4;
		x4 = x4.wrapping_add(1u32);
		t8 = t8 & live;
	}
	if any(&live) {
		let t116 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t116, res);
		live = live & !live;
	}
	res
}

/// `uglycl_gate_run_inner`.
pub(super) unsafe fn i68b323057e6cc612(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16: [R<2>; 16] = [Z2; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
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
		x11 = (arg2 as *const u32).read_unaligned();
		x12 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
		x13 = 0u32;
		let mut t11: bool = 320u32.wrapping_add(4u32.wrapping_mul(x11)) > (arg5.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		if !t11 {
			t11 = 320u32.wrapping_add(4u32.wrapping_mul(x12)) > (arg5.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		}
		if t11 {
			x13 = 4u32;
		} else {
			x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t12 = live;
			let mut t13 = Z2;
			loop {
				let mut t14 = Z2;
				x17 = 0u32;
				x18 = 0u32;
				x13 = 0u32;
				't15: loop {
					if !(x18 < x11) { break; }
					't16: {
						x19 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned();
						let mut t17: bool = x19 == 1u32;
						if !t17 {
							t17 = x19 == 2u32;
						}
						let mut t18: bool = t17;
						if !t18 {
							t18 = x19 == 3u32;
						}
						if t18 {
							if (((x18).wrapping_add(1u32)) >= (x11)) {
								x13 = 2u32;
								break 't15;
							}
							x20 = (x14.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x18.wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned();
							x18 = x18.wrapping_add(2u32);
							if ((x19) == (3u32)) {
								if ((x17) == (0u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								if ((x20) >= (x12)) {
									x13 = 4u32;
									break 't15;
								}
								let t19 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t20 = bits(&t12);
								if t20 != 0 {
								    let j = 31 - t20.leading_zeros() as usize;
								    (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(words2(x16[t19])[j]);
								}
							} else {
								if ((x17) == (16u32)) {
									x13 = 3u32;
									break 't15;
								}
								let mut t21: bool = x19 == 2u32;
								if t21 {
									t21 = x20 >= x12;
								}
								if t21 {
									x13 = 4u32;
									break 't15;
								}
								let t22: u32;
								if ((x19) == (1u32)) {
									t22 = x20;
								} else {
									t22 = (x15.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned();
								}
								let t23 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t24 = splat(t22);
								x16[t23] = bsl_r(t12, t24, x16[t23]);
								x17 = x17.wrapping_add(1u32);
							}
							break 't16;
						}
						x18 = x18.wrapping_add(1u32);
						if ((x19) == (19u32)) {
							if ((x17) == (0u32)) {
								x13 = 3u32;
								break 't15;
							}
							let t25 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							let t26 = Z2;
							let t27 = ceq_r(x16[t25], t26);
							let mut t28 = Z2;
							let t29 = t12 & t27;
							let t30 = t12 & !t27;
							{
								let t31 = splat(1u32);
								t28 = bsl_r(t29, t31, t28);
							}
							{
								t28 = bsl_r(t30, t26, t28);
							}
							let t32 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
							x16[t32] = bsl_r(t12, t28, x16[t32]);
						} else {
							let mut t33: bool = x19 >= 4u32;
							if t33 {
								t33 = x19 <= 18u32;
							}
							if t33 {
								if ((x17) < (2u32)) {
									x13 = 3u32;
									break 't15;
								}
								x17 = x17.wrapping_sub(1u32);
								let t34 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								let t35 = (x17 as u64).wrapping_mul(4u64) as usize / 4;
								let t36: R<2>;
								let t37 = bits(&t12);
								if t37.count_ones() <= 2 {
									let t38 = words2(x16[t34]);
									let t39 = words2(x16[t35]);
									let mut t40 = [0u32; 8];
									let mut t41 = t37;
									while t41 != 0 {
										let j = t41.trailing_zeros() as usize;
										t41 &= t41 - 1;
										let t42 = ibfa86a326b842668(l, lid0, x19, t38[j], t39[j]);
										t40[j] = t42;
									}
									t36 = regs2(t40);
								} else {
									t36 = ib822cb8e5903bb85(l, lid0, t12, x19, x16[t34], x16[t35]);
								}
								let t43 = (x17.wrapping_sub(1u32) as u64).wrapping_mul(4u64) as usize / 4;
								x16[t43] = bsl_r(t12, t36, x16[t43]);
							} else {
								x13 = 1u32;
								break 't15;
							}
						}
					}
				}
				t12 = t12 & !t13;
				if any(&t12) {
					let t44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t12 = t12 & t44;
				}
				if !any(&t12) { break; }
			}
		}
		if ((x13) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x13);
		}
	}
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn i68dc39d6751bd531(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iefa17ee6a8d06f1b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iefa17ee6a8d06f1b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_open_items_inner`.
pub(super) unsafe fn i68de6772216a9174(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i34a60ddd1d2ce5d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i34a60ddd1d2ce5d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `house_hash_items_inner`.
pub(super) unsafe fn i69795218cc8fc068(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i89e4729458b60a54(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i89e4729458b60a54(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cache_sizes`.
pub(super) unsafe fn i69825a8425b8a772(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i69949aa638a9c874(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0cfeab65699c236e(l, lid0, live, x0);
	let t1 = splat(64u32);
	res = t1 - t0;
	return res;
}

/// `px_word`.
#[inline]
pub(super) unsafe fn i69957f11a11cb526(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ifecf60dd9925c101(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i69fb0dbee3ba0dd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4 = t0 & t3;
		if any(&t4) {
			t2 = t2 | t4;
		}
		let t5: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t5, t6, res);
				live = live & !t5;
			}
			let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t2[r])));
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = bsl_w(t7, t9, res);
				live = live & !t7;
			}
		}
		let t10 = t0 & live;
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t12, res);
		live = live & !live;
	}
	res
}

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i6a3e40a8a25e77f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id299990b2b7877f5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id299990b2b7877f5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_hash_row`.
pub(super) unsafe fn i6a4358f724cee2bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x2 | t0;
	let t2 = splat(2654435769u32);
	x4 = t2 ^ t1;
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))));
		let t4 = splat(1u32);
		let t5 = t3 & t4;
		let t6 = Z2;
		let t7 = cne_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<4>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = words4(x0);
				let t12 = words2(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = regs4(t13);
			} else {
				let t17 = splat(x5);
				t9 = i1c5ec8f209decd30(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<2>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = words2(x4);
				let t21 = words4(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				t18 = i025fb9e8d7c8f80d(l, lid0, t8, x4, t9);
			}
			x4 = bsl_r(t8, t18, x4);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x4 ^ t26;
	return res;
}

/// `wv_end`.
pub(super) unsafe fn i6a4693e6cc2f6804(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x6 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	x7 = ice037572c33bfb1c(l, lid0, live, x0, x6, x4);
	let t1 = if0a5a4c89b79c623(l, lid0, live, x0, x7);
	let t2 = i3abc32d4dd4c7f9e(l, lid0, live, t1);
	if !(t2) {
		res = splat(4294967295u32);
		return res;
	}
	let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x7);
	if ((t3) == (8u32)) {
		res = splat(4294967294u32);
		return res;
	}
	let t4 = splat(4294967295u32);
	x9 = t4;
	let t5 = ic9e63fa5ddec24e2(l, lid0, live, x0, x6);
	if ((t5) == (0u32)) {
		let t6 = i62155d9512bf46fa(l, lid0, live, x0, x6);
		x8 = splat((x0.wrapping_add((t6.wrapping_add(44u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t7 = i363b06b5ed58c25c(l, lid0, live, x0, x7);
		x9 = i2b9699e1792e407b(l, lid0, live, x1, t7);
		let t8 = ceq_r(x9, t4);
		let t9 = live & !t8;
		let mut t10: R<2> = t8;
		if any(&t9) {
			let t11: R<2>;
			let t12 = bits(&t9);
			if t12.count_ones() <= 2 {
				let t13 = words2(x9);
				let mut t14 = [0u32; 8];
				let mut t15 = t12;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t13[j], 4u32);
					t14[j] = t16;
				}
				t11 = regs2(t14);
			} else {
				let t17 = splat64(x1 as usize as u64);
				t11 = iac98e9ce7091c25a(l, lid0, t9, t17, x9, 4u32);
			}
			let t18 = ceq_r(t11, t4);
			t10 = bsl_r(t9, t18, t10);
		}
		let t19 = live & t10;
		{
			let t20 = splat(4294967293u32);
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		if any(&live) {
			let t21: R<2>;
			let t22 = bits(&live);
			if t22.count_ones() <= 2 {
				let t23 = words2(x9);
				let mut t24 = [0u32; 8];
				let mut t25 = t22;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t23[j], 4u32);
					t24[j] = t26;
				}
				t21 = regs2(t24);
			} else {
				let t27 = splat64(x1 as usize as u64);
				t21 = iac98e9ce7091c25a(l, lid0, live, t27, x9, 4u32);
			}
			x8 = t21;
		}
	}
	if any(&live) {
		let t28 = ceq_r(x8, t4);
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t30 = splat(x5);
		let t31 = cne_r(t29, t30);
		let t32 = t28 | t31;
		let t33 = live & t32;
		{
			res = bsl_r(t33, t4, res);
			live = live & !t33;
		}
		if any(&live) {
			let t34 = cne_r(x9, t4);
			let t35 = live & t34;
			let mut t36: R<2> = t34;
			if any(&t35) {
				let t37: R<2>;
				let t38 = bits(&t35);
				if t38.count_ones() <= 2 {
					let mut t39 = [0u32; 8];
					let mut t40 = t38;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, x7);
						t39[j] = if t41 { u32::MAX } else { 0 };
					}
					t37 = regs2(t39);
				} else {
					let t42 = i6e4935fbf878fea9(l, lid0, t35, x0, x7);
					t37 = splat(if t42 { u32::MAX } else { 0 });
				}
				t36 = bsl_r(t35, t37, t36);
			}
			let t43 = live & t36;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x9);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t46[j], 7u32);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x1 as usize as u64);
					t44 = iac98e9ce7091c25a(l, lid0, t43, t50, x9, 7u32);
				}
				x10 = t44;
				let t51 = ceq_r(x10, t4);
				let mut t52 = Z2;
				let t53 = t43 & t51;
				let t54 = t43 & !t51;
				{
					t52 = bsl_r(t53, t4, t52);
				}
				if any(&t54) {
					let t55: R<2>;
					let t56 = bits(&t54);
					if t56.count_ones() <= 2 {
						let t57 = words2(x10);
						let mut t58 = [0u32; 8];
						let mut t59 = t56;
						while t59 != 0 {
							let j = t59.trailing_zeros() as usize;
							t59 &= t59 - 1;
							let t60 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t57[j], 4u32);
							t58[j] = t60;
						}
						t55 = regs2(t58);
					} else {
						let t61 = splat64(x1 as usize as u64);
						t55 = iac98e9ce7091c25a(l, lid0, t54, t61, x10, 4u32);
					}
					t52 = bsl_r(t54, t55, t52);
				}
				x11 = t52;
				let t62 = ceq_r(x11, t4);
				let t63: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
				let t64 = splat(x5);
				let t65 = cne_r(t63, t64);
				let t66 = t62 | t65;
				let t67 = t43 & t66;
				{
					let t68 = splat(4294967292u32);
					res = bsl_r(t67, t68, res);
					live = live & !t67;
				}
			}
			if any(&live) {
				let t69: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
				res = bsl_r(live, t69, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i6a77f5b9a2577c76(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(48u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `delta_runs_slots`.
pub(super) unsafe fn i6a8e7296763d5c50(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i6ace19d42906bf5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x0, x1);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_atomic_store`.
#[inline]
pub(super) unsafe fn i6af184a55b33fc5a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	sta_u32(x0, live, x1);
}

/// `refs_header_items_inner`.
pub(super) unsafe fn i6b6b5f9993e4db7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i17c745d6183412e9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i17c745d6183412e9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_of`.
pub(super) unsafe fn i6b77f5ac156c2257(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: *const u8) -> [u8; 168] {
	let mut x7 = [0u8; 168];
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = words4(t0);
	let t2 = bits(&live);
	if t2 != 0 { let j = 31 - t2.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t1[8 + j] as u64) << 32 | t1[j] as u64) as u64 as usize as *const u8); }
	let t3 = x2 + x3;
	let t4 = words4(t3);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as u64 as usize as *const u8); }
	let t6 = words4(x5);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	let t8: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	let t9 = splat64(t8 as usize as u64);
	let t10 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as usize as u64);
	i9b2a1f29c1efe9b5(l, lid0, live, t9, x4, t10);
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 168]).read_unaligned();
	return res;
}

/// `member_serves`.
pub(super) unsafe fn i6bab11052000fd37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0: i32;
	if a0 {
		t0 = ((a1.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul((x1 as u32) & 15u32)) as u64) as usize) as *const u64).read_unaligned() != 0u64) as i32;
	} else {
		let t1 = i9d3d6e130e646e21(l, lid0, live, x0, x1, x2);
		t0 = t1 as i32;
	}
	res = t0 != 0;
	return res;
}

/// `wv_holds`.
pub(super) unsafe fn i6bc203a7915a90af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<2> {
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ia1359a0fdae0f49b(l, lid0, live, x5, t0);
	let t2 = iota(x4);
	x6 = i93e420f144ec6cbe(l, lid0, live, x0, x1, x2, x3, t2, t1);
	let t3 = splat(1u32);
	let t4 = ia1359a0fdae0f49b(l, lid0, live, x5, t3);
	x7 = i93e420f144ec6cbe(l, lid0, live, x0, x1, x2, x3, t2, t4);
	let t5 = splat64(x0 as usize as u64);
	x8 = i64766a7a4af7cd88(l, lid0, live, t5, x5);
	let t6 = ceq_r(x8, t0);
	let t7 = live & t6;
	{
		let t8 = eq64(x6, x7);
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ceq_r(x8, t3);
		let t10 = live & t9;
		{
			let t11 = ne64(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15 = lt64s(x6, x7);
				res = bsl_r(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				let t16 = splat(3u32);
				let t17 = ceq_r(x8, t16);
				let t18 = live & t17;
				{
					let t19 = ge64s(x7, x6);
					res = bsl_r(t18, t19, res);
					live = live & !t18;
				}
				if any(&live) {
					let t20 = splat(4u32);
					let t21 = ceq_r(x8, t20);
					let t22 = live & t21;
					{
						let t23 = lt64s(x7, x6);
						res = bsl_r(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24 = ge64s(x6, x7);
						res = bsl_r(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `stats_of`.
pub(super) unsafe fn i6bcabdf1de04efc4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 120] {
	let mut x2 = [0u8; 120];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	if !any(&live) { return res; }
	x3 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 80); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iab27b13fd62717fc(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 120]).read_unaligned();
	return res;
}

/// `rl_cell`.
pub(super) unsafe fn i6bf107459ecff894(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x6 = i193d88961943e24a(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x6, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = ib22974c45b223b2c(l, lid0, t2, x0, x3, x4, x6);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = ib22974c45b223b2c(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = bsl_w(live, t5, x7[t6]);
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<2>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = iac98e9ce7091c25a(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = i2e52ad14c09d8424(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16 = !t15;
		let t17 = live & t16;
		{
			let t18 = splat64(0i64 as u64);
			res = bsl_w(t17, t18, res);
			live = live & !t17;
		}
		if any(&live) {
			let t19: R<4>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = words4(x0);
				let t22 = words2(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if760e5411abc21d8(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = regs4(t23);
			} else {
				t19 = i09ae6b003498f218(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28 = x9[1] + t27;
			let t29: R<2> = lo(t28);
			let t30 = t19 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z2);
			res = bsl_w(live, t32, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `seq_val`.
pub(super) unsafe fn i6c4a3188e424e46d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i542d66b5a4a13bb3(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13 = cge_r(t11, t12);
		let t14 = i636ba8dcf43a2c62(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<4>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words2(t9);
			let t18 = words4(x3);
			let t19 = words4(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = regs4(t20);
		} else {
			t15 = i442736a7501b38d7(l, lid0, t6, t9, x3, t14);
		}
		t5 = bsl_w(t6, t15, t5);
	}
	{
		t5 = bsl_w(t7, x3, t5);
	}
	res = t5;
	return res;
}

/// `wv_stride`.
#[inline]
pub(super) unsafe fn i6c8d9ff3a92adc0d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add((x0.wrapping_add(496usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn i6cd2522239985681(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = Z2;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i20806e5a1a1214f9(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `wv_key_lowest`.
pub(super) unsafe fn i6ce1b54b64f24803(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let mut x15 = [[0u8; 200]; 8];
	let mut x11: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x12, mut x13, mut x16, mut x17, mut x18, mut x20, mut x21] = [Z2; 10];
	let [mut x9, mut x10, mut x14] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = Z2;
		x6 = t3;
		x7 = t3;
		x8 = t3;
		let t4 = splat64(0i64 as u64);
		x9 = t4;
		x10 = t4;
		x11 = 0u32;
		let mut t5 = live;
		loop {
			let t6 = iota(x0i);
			let t7 = ix_on(t5, t6);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
			let t9: R<2>;
			let t10 = bits(&t5);
			if t10.count_ones() <= 2 {
				let t11 = words4(t8);
				let t12 = words2(x1);
				let mut t13 = [0u32; 8];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
					t13[j] = t15;
				}
				t9 = regs2(t13);
			} else {
				t9 = icbe997ebadc373c4(l, lid0, t5, t8, x1);
			}
			let t16 = splat(x11);
			let t17 = clt_r(t16, t9);
			let t18 = splat(2u32);
			let t19 = clt_r(x6, t18);
			let t20 = t17 & t19;
			t5 = t5 & t20;
			if !any(&t5) { break; }
			let mut t21 = Z2;
			let t22 = ix_on(t5, t6);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 112);
			let t24: R<2>;
			let t25 = bits(&t5);
			if t25.count_ones() <= 2 {
				let t26 = words4(t23);
				let t27 = words2(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j], x11);
					t28[j] = t30;
				}
				t24 = regs2(t28);
			} else {
				let t31 = splat(x11);
				t24 = i193d88961943e24a(l, lid0, t5, t23, x2, t31);
			}
			x12 = t24;
			let t32 = ix_on(t5, t6);
			let t33 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t32, 112);
			let t34: R<2>;
			let t35 = bits(&t5);
			if t35.count_ones() <= 2 {
				let t36 = words2(x1);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], x11);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = splat(x11);
				t34 = ia1359a0fdae0f49b(l, lid0, t5, x1, t40);
			}
			let t41: R<2> = lo(t34);
			let t42 = t33 + cat_w(t41, Z2);
			x13 = lda_u32(t42, t5);
			let t43 = ceq_r(x12, t0);
			let t44 = splat(1u32);
			let t45 = cne_r(x13, t44);
			let t46 = splat(4u32);
			let t47 = cne_r(x13, t46);
			let t48 = t45 & t47;
			let t49 = splat(5u32);
			let t50 = cne_r(x13, t49);
			let t51 = t48 & t50;
			let t52 = t43 | t51;
			let t53 = t5 & t52;
			if any(&t53) {
				t21 = t21 | t53;
			}
			let t54: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t21[r])));
			if any(&t54) {
				let t55 = ceq_r(x13, t44);
				let mut t56 = Z4;
				let t57 = t54 & t55;
				let t58 = t54 & !t55;
				if any(&t57) {
					let t59 = ix_on(t57, t6);
					let t60 = ld_u64(x0b as *const u8, t59, 112);
					let t61 = ix_on(t57, t6);
					let t62 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t61, 112);
					let t63 = splat(x11);
					let t64 = i6bf107459ecff894(l, lid0, t57, t60, t62, x2, x3, x4, t63);
					t56 = bsl_w(t57, t64, t56);
				}
				if any(&t58) {
					let t65 = ix_on(t58, t6);
					let t66 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t65, 112);
					let t67: R<2>;
					let t68 = bits(&t58);
					if t68.count_ones() <= 2 {
						let t69 = words2(x1);
						let mut t70 = [0u32; 8];
						let mut t71 = t68;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = i810d499c41928af9(l, lid0, splat(u32::MAX), t69[j], x11);
							t70[j] = t72;
						}
						t67 = regs2(t70);
					} else {
						let t73 = splat(x11);
						t67 = ia1359a0fdae0f49b(l, lid0, t58, x1, t73);
					}
					let t74: R<4>;
					let t75 = bits(&t58);
					if t75.count_ones() <= 2 {
						let t76 = words4(t66);
						let t77 = words2(t67);
						let mut t78 = [0u32; 16];
						let mut t79 = t75;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
							let t81: u64 = t80 as u64;
							t78[j] = t81 as u32;
							t78[8 + j] = (t81 >> 32) as u32;
						}
						t74 = regs4(t78);
					} else {
						t74 = i4cd05dd80ba711de(l, lid0, t58, t66, t67);
					}
					t56 = bsl_w(t58, t74, t56);
				}
				x14 = t56;
				let t82 = ceq_r(x6, t3);
				let t83 = t54 & t82;
				{
					x7 = bsl_r(t83, x12, x7);
					x9 = bsl_w(t83, x14, x9);
				}
				let t84 = t54 & !t82;
				{
					x8 = bsl_r(t84, x12, x8);
					x10 = bsl_w(t84, x14, x10);
				}
				let t85 = x6;
				x6 = x6 - t54;
			}
			let t86 = t5 & live;
			let t87 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		let t88 = iota(x0i);
		let t89 = ix_on(live, t88);
		let t90 = ld_u64(x0b as *const u8, t89, 112);
		let t91 = i861fa077bfc2d100(l, lid0, live, t90, x5);
		let t92 = words2(live);
		for j in 0..8 { if t92[j] != 0 { core::ptr::copy(((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x15.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		let t93 = iota(0u32);
		let t94 = words2(t93);
		stj_u32(live, x6, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t94[j] as usize * 200));
		let t95: R<2> = lo(x8);
		let t96 = shl64(cat_w(t95, Z2), 4u64 as u32);
		let t97: R<2> = lo(x7);
		let t98 = cat_w(t97, Z2) | t96;
		let t99 = words2(t93);
		stj_u64(live, t98, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t99[j] as usize * 200));
		let t100 = words2(t93);
		stj_u64(live, x9, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t100[j] as usize * 200));
		let t101 = words2(t93);
		stj_u64(live, x10, |j| ((x15.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t101[j] as usize * 200));
		x16 = t0;
		x17 = ifa0fd9df13f4070d(l, lid0, live, x15.as_mut_ptr() as *const u8, 0u32);
		let mut t102 = live;
		loop {
			let t103 = cne_r(x17, t0);
			t102 = t102 & t103;
			if !any(&t102) { break; }
			let mut t104 = Z2;
			let t105 = cge_r(x17, x16);
			let t106 = t102 & t105;
			if any(&t106) {
				t104 = t104 | t106;
			}
			let t107: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t102[r], live[r]), t104[r])));
			if any(&t107) {
				x18 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x19 = 0u32;
				let mut t108 = t107;
				loop {
					let t109 = ix_on(t108, t88);
					let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 112);
					let t111: R<2>;
					let t112 = bits(&t108);
					if t112.count_ones() <= 2 {
						let t113 = words4(t110);
						let t114 = words2(x1);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
							t115[j] = t117;
						}
						t111 = regs2(t115);
					} else {
						t111 = icbe997ebadc373c4(l, lid0, t108, t110, x1);
					}
					let t118 = splat(x19);
					let t119 = clt_r(t118, t111);
					let t120 = t119 & x18;
					t108 = t108 & t120;
					if !any(&t108) { break; }
					let t121: R<2>;
					let t122 = bits(&t108);
					if t122.count_ones() <= 2 {
						let t123 = words2(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t122;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = i810d499c41928af9(l, lid0, splat(u32::MAX), t123[j], x19);
							t124[j] = t126;
						}
						t121 = regs2(t124);
					} else {
						let t127 = splat(x19);
						t121 = ia1359a0fdae0f49b(l, lid0, t108, x1, t127);
					}
					x20 = t121;
					let t128 = ix_on(t108, t88);
					let t129 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t128, 112);
					let t130: R<2> = lo(x20);
					let t131 = t129 + cat_w(t130, Z2);
					x21 = lda_u32(t131, t108);
					let t132 = splat(3u32);
					let t133 = ceq_r(x21, t132);
					let t134 = t108 & t133;
					if any(&t134) {
						let t135 = ix_on(t134, t88);
						let t136 = ld_u64(x0b as *const u8, t135, 112);
						let t137 = ix_on(t134, t88);
						let t138 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t137, 112);
						let t139 = splat(x19);
						let t140 = i6bf107459ecff894(l, lid0, t134, t136, t138, x2, x5, x17, t139);
						let t141 = ix_on(t134, t88);
						let t142 = ld_u64(x0b as *const u8, t141, 112);
						let t143 = ix_on(t134, t88);
						let t144 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t143, 112);
						let t145 = ix_on(t134, t88);
						let t146 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t145, 112);
						let t147 = splat(4u32);
						let t148 = x20 + t147;
						let t149: R<2> = lo(t148);
						let t150 = t146 + cat_w(t149, Z2);
						let t151 = lda_u32(t150, t134);
						let t152: R<2> = R(core::array::from_fn(|r| vshlq_u32(t151[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
						let t153 = splat(255u32);
						let t154 = t152 & t153;
						let t155 = i6bf107459ecff894(l, lid0, t134, t142, t144, x2, x5, x17, t154);
						let t156 = eq64(t140, t155);
						x18 = bsl_r(t134, t156, x18);
					}
					let t157 = t108 & !t133;
					if any(&t157) {
						let t158 = splat(4u32);
						let t159 = ceq_r(x21, t158);
						let t160 = splat(5u32);
						let t161 = ceq_r(x21, t160);
						let t162 = t159 | t161;
						let t163 = t157 & t162;
						if any(&t163) {
							let t164 = ix_on(t163, t88);
							let t165 = ld_u64(x0b as *const u8, t164, 112);
							let t166 = ix_on(t163, t88);
							let t167 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t166, 112);
							let t168 = splat(x19);
							let t169 = i6bf107459ecff894(l, lid0, t163, t165, t167, x2, x5, x17, t168);
							let t170 = ix_on(t163, t88);
							let t171 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t170, 112);
							let t172: R<4>;
							let t173 = bits(&t163);
							if t173.count_ones() <= 2 {
								let t174 = words4(t171);
								let t175 = words2(x20);
								let mut t176 = [0u32; 16];
								let mut t177 = t173;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j]);
									let t179: u64 = t178 as u64;
									t176[j] = t179 as u32;
									t176[8 + j] = (t179 >> 32) as u32;
								}
								t172 = regs4(t176);
							} else {
								t172 = i4cd05dd80ba711de(l, lid0, t163, t171, x20);
							}
							let t180 = eq64(t169, t172);
							x18 = bsl_r(t163, t180, x18);
						}
						let t181 = t157 & !t162;
						if any(&t181) {
							let t182 = splat(1u32);
							let t183 = ceq_r(x21, t182);
							let t184 = t181 & t183;
							if any(&t184) {
								let t185 = ix_on(t184, t88);
								let t186 = ld_u64(x0b as *const u8, t185, 112);
								let t187 = ix_on(t184, t88);
								let t188 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t187, 112);
								let t189 = splat(x19);
								let t190 = i6bf107459ecff894(l, lid0, t184, t186, t188, x2, x5, x17, t189);
								let t191 = ix_on(t184, t88);
								let t192 = ld_u64(x0b as *const u8, t191, 112);
								let t193 = ix_on(t184, t88);
								let t194 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t193, 112);
								let t195 = splat(x19);
								let t196 = i6bf107459ecff894(l, lid0, t184, t192, t194, x2, x3, x4, t195);
								let t197 = eq64(t190, t196);
								x18 = bsl_r(t184, t197, x18);
							}
						}
					}
					let t198 = t108 & live;
					let t199 = x19;
					x19 = x19.wrapping_add(1u32);
				}
				let t200 = t107 & x18;
				{
					x16 = bsl_r(t200, x17, x16);
				}
			}
			let t201 = t102 & live;
			let t202 = ifa0fd9df13f4070d(l, lid0, t201, x15.as_mut_ptr() as *const u8, 0u32);
			x17 = bsl_r(t201, t202, x17);
		}
		res = bsl_r(live, x16, res);
		live = live & !live;
	}
	res
}

/// `wave_head_claim_items_inner`.
pub(super) unsafe fn i6cf4c98fc8f33ba6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i437ec60fb4d00375(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i437ec60fb4d00375(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_memo_counts`.
pub(super) unsafe fn i6d204e5f9f891431(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x4) >= (64u32)) {
		return;
	}
	x6 = 0u32;
	't0: loop {
		if !(x6 < x3) { break; }
		't1: {
			let t2 = i42df9b8a8d868343(l, lid0, live, x1, x6, 3u32);
			x7 = (x1.wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned();
			let t3 = i42df9b8a8d868343(l, lid0, live, x1, x6, 0u32);
			x8 = (x1.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned();
			let mut t4: bool = x7.wrapping_shr(28u32 as u32) != x5;
			if !t4 {
				t4 = x8 == 4294967295u32;
			}
			if t4 {
				break 't1;
			}
			x9 = 336u32.wrapping_add(1704u32.wrapping_mul(x8)).wrapping_add(4u32.wrapping_mul(x4));
			x10 = (x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *const u32).read_unaligned();
			let t5: u32;
			if ((x10) == (4294967295u32)) {
				t5 = x10;
			} else {
				t5 = x10.wrapping_add(1u32);
			}
			(x2.wrapping_add((x9.wrapping_add(424u32) as u64) as usize) as *mut u32).write_unaligned(t5);
			let t6 = i9568d7140582a59f(l, lid0, live, x0, x1, x6, x4);
			if !(t6) {
				x11 = ((x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_add((x7 & 268435455u32) as u64);
				let t7: u32;
				if ((x11) > (4294967295u64)) {
					t7 = 4294967295u32;
				} else {
					t7 = x11 as u32;
				}
				(x2.wrapping_add((x9.wrapping_add(680u32) as u64) as usize) as *mut u32).write_unaligned(t7);
			}
		}
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i6d69a71eb8b38c81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	res = t2 & x1;
	return res;
}

/// `wave_head_write_items_inner`.
pub(super) unsafe fn i6d93cd8200698ce1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib0b661c789cd88e0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib0b661c789cd88e0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_encruns_inner`.
pub(super) unsafe fn i6db7cde49bc4e4f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		id444f7ec7de6f59e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ch_measure`.
pub(super) unsafe fn i6defe990f8d8af16(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19] = [Z2; 12];
	let [mut x4, mut x5, mut x13, mut x14] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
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
		x6 = i2a5db1b8d6465127(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = ic5e006752864de91(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x15, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x13 = i13051206617fb895(l, lid0, t20, x0, x15);
			x14 = i01879d3765351561(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = i0c81ca542bd82f83(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = x8 - t20;
			let t24 = x9 + x16;
			x9 = bsl_r(t20, t24, x9);
			let t25 = splat(16u32);
			let t26 = cgt_r(x16, t25);
			let t27 = ceq_r(x11, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x11 = bsl_r(t29, t30, x11);
			}
			let t31 = splat(a2);
			let t32 = ib22974c45b223b2c(l, lid0, t20, t16, t31, x15, t2);
			let t33: R<4>;
			let t34 = bits(&t20);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t33 = regs4(t35);
			} else {
				let t39 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 26u32);
				t33 = splat64(t39 as u64);
			}
			let t40 = eq64(t32, t33);
			let t41 = t20 & t40;
			if any(&t41) {
				t22 = t22 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t42) {
				let t43 = x12;
				x12 = x12 - t42;
				let t44 = splat(5u32);
				let t45 = ib22974c45b223b2c(l, lid0, t42, t16, t31, x15, t44);
				let t46: R<2>;
				let t47 = bits(&t42);
				if t47.count_ones() <= 2 {
					let t48 = words4(t45);
					let t49 = words2(x16);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					let t53 = splat64(x1 as usize as u64);
					t46 = iec951196566f6949(l, lid0, t42, t53, t45, x16);
				}
				x17 = t46;
				let t54 = ceq_r(x17, t13);
				let t55 = t42 & t54;
				{
					let t56 = x10;
					x10 = x10 - t55;
				}
				let t57 = t42 & !t54;
				{
					let t58 = !x6;
					let t59 = splat(6u32);
					let t60 = cne_r(x17, t59);
					let t61 = t58 & t60;
					let t62 = ceq_r(x11, t0);
					let t63 = t61 & t62;
					let t64 = t57 & t63;
					{
						let t65 = splat(3u32);
						x11 = bsl_r(t64, t65, x11);
					}
				}
			}
			let t66 = t20 & live;
			let t67 = ic5e006752864de91(l, lid0, t66, x0, x4, x5, x7, x13, x14);
			x15 = bsl_r(t66, t67, x15);
		}
		let t68 = splat64(((-1i32) as i64) as u64);
		let t69 = splat64(((-1i32) as i64) as u64);
		x18 = i0c81ca542bd82f83(l, lid0, live, x0, x4, x5, t68, t69);
		let t70 = splat(64u32);
		let t71 = cgt_r(x8, t70);
		let t72 = live & t71;
		{
			x11 = bsl_r(t72, t18, x11);
		}
		let t73 = live & !t71;
		{
			let t74 = splat(16u32);
			let t75 = cgt_r(x18, t74);
			let t76 = ceq_r(x11, t0);
			let t77 = t75 & t76;
			let t78 = t73 & t77;
			{
				let t79 = splat(2u32);
				x11 = bsl_r(t78, t79, x11);
			}
		}
		let t80 = cne_r(x11, t0);
		let t81 = live & t80;
		if any(&t81) {
			let t82 = x3 + t8;
			let t83 = words2(t82);
			stj_u32(t81, x11, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			live = live & !t81;
		}
		if any(&live) {
			let mut t84 = Z2;
			let t85 = live & x6;
			let t86 = live & !x6;
			{
				t84 = bsl_r(t85, t0, t84);
			}
			{
				t84 = bsl_r(t86, t18, t84);
			}
			x19 = t84;
			let t87 = x8 + x19;
			let t88 = t87 + t18;
			let t89 = t5 * t88;
			let t90 = t8 + t89;
			let t91 = x9 + x18;
			let t92 = t2 * t91;
			let t93 = t90 + t92;
			let t94 = words2(x3);
			stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
			let mut t95 = Z2;
			let t96 = live & x6;
			let t97 = live & !x6;
			{
				t95 = bsl_r(t96, t18, t95);
			}
			{
				let t98 = splat(2u32);
				let t99 = t98 + x12;
				t95 = bsl_r(t97, t99, t95);
			}
			let t100 = x3 + t2;
			let t101 = words2(t100);
			stj_u32(live, t95, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = x8 + x19;
			let t103: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t104 = t102 | t103;
			let t105 = x3 + t5;
			let t106 = words2(t105);
			stj_u32(live, t104, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		}
	}
}

/// `one_level`.
pub(super) unsafe fn i6e10a9fd34fb3376(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i2e072b96e0843f13(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i2e072b96e0843f13(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62 = t61 * x8;
		let t63 = t60 + t62;
		let t64: R<2> = lo(t63);
		let t65 = t58 + cat_w(t64, Z2);
		let t66 = lda_u32(t65, t54);
		let t67 = ceq_r(t66, t1);
		let t68 = t56 & t67;
		let t69 = t54 & t68;
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t69, t70, res);
			live = live & !t69;
		}
		let t71 = t54 & live;
		let t72 = x8 + t1;
		let t73 = x8;
		x8 = t72;
		t54 = t54 & live;
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 48);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t76, 48);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 48);
		let t80 = icb6a1a6b7f22f2eb(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = ifa0fd9df13f4070d(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83 = cne_r(x10, t82);
			t81 = t81 & t83;
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 48);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t86, 48);
			x11 = ib22974c45b223b2c(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89 = clt_r(x13, x6);
				let t90 = !x12;
				let t91 = t89 & t90;
				t88 = t88 & t91;
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97 = t96 * x13;
				let t98 = t95 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t93 + cat_w(t99, Z2);
				let t101 = lda_u32(t100, t88);
				let t102 = cne_r(t101, t1);
				let t103 = t88 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109 = t96 * x13;
					let t110 = t108 + t109;
					let t111: R<2> = lo(t110);
					let t112 = t106 + cat_w(t111, Z2);
					let t113 = lda_u32(t112, t103);
					let t114 = ie4a0f46a45b6f16d(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = bsl_r(t103, t115, t104);
				}
				x12 = bsl_r(t88, t104, x12);
				let t116 = t88 & live;
				let t117 = x13;
				x13 = x13 - t116;
			}
			let t118 = !x12;
			let t119 = t81 & t118;
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t119, t120, res);
				live = live & !t119;
			}
			let t121 = t81 & live;
			x10 = ifa0fd9df13f4070d(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = t81 & live;
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t122, res);
			live = live & !live;
		}
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i6e3b84fd150c9c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ief9a5e5d927dcf60(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i28cd41d04e698da9(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `st_counted`.
#[inline]
pub(super) unsafe fn i6e4935fbf878fea9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i6e6ec539398cf4ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = i407ac983444e93e1(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i6e833c30df1d3e1e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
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

