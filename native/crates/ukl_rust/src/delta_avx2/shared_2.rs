//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_stats_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06159ce0cc29b6e4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib593f34075ff0641(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	let t23 = ia66e7d43388637c2(l, lid0, splat(u32::MAX), t15.as_ptr() as *const u8, 0u32, x17);
	ia10fb468e451b7fb(l, lid0, x17, t22.as_ptr() as *const u8, 0u32, t23.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `wv_xprobe`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061af30df395c2ed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> [[u8; 184]; 8] {
	let mut x12 = [[0u8; 184]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10, mut x11] = [Z1; 5];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = Z1;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
		let t6: R<1>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t5);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i6b371e870e33c626(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14: R<1> = R([vcltq_u32(t13[0], t6[0])]);
		let t15 = splat(2u32);
		let t16: R<1> = R([vcltq_u32(x4[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(t14[0], t16[0])]);
		t2 = R([vandq_u32(t2[0], t17[0])]);
		if !any(&t2) { break; }
		let mut t18 = Z1;
		let t19: R<1>;
		let t20 = bits(&t2);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t21[j], x9);
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat(x9);
			t19 = i76407ef7fb0397e1(l, lid0, t2, x1, t25);
		}
		x10 = t19;
		let t26 = ix_on(t2, t3);
		let t27 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t26, 88);
		let t28: R<1>;
		let t29 = bits(&t2);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ie84852a50376faf2(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x9);
				t32[j] = t34;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			let t35 = splat(x9);
			t28 = i7c5854f00846a4b7(l, lid0, t2, t27, x2, t35);
		}
		x11 = t28;
		let t36 = splat(4294967295u32);
		let t37: R<1> = R([vceqq_u32(x11[0], t36[0])]);
		let t38: R<1> = R([vbicq_u32(t2[0], t37[0])]);
		let mut t39: R<1> = t37;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t40, 88);
			let t42: R<1>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t42 = i8923314ba697ade8(l, lid0, t38, t41, x10);
			}
			let t49: R<1> = R([vmvnq_u32(t42[0])]);
			t39 = R([vbslq_u32(t38[0], t49[0], t39[0])]);
		}
		let t50: R<1> = R([vandq_u32(t2[0], t39[0])]);
		if any(&t50) {
			t18 = R([vorrq_u32(t18[0], t50[0])]);
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t18[0])]);
		if any(&t51) {
			let t52: R<1> = R([vceqq_u32(x4[0], t0[0])]);
			let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
			if any(&t53) {
				x5 = R([vbslq_u32(t53[0], x11[0], x5[0])]);
				let t54 = i678579dfbef33d32(l, lid0, t53, x0b, x0i, x10);
				x7 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t54[r], x7[r])));
			}
			let t55: R<1> = R([vbicq_u32(t51[0], t52[0])]);
			if any(&t55) {
				x6 = R([vbslq_u32(t55[0], x11[0], x6[0])]);
				let t56 = i678579dfbef33d32(l, lid0, t55, x0b, x0i, x10);
				x8 = R(core::array::from_fn(|r| vbslq_u32(t55[0], t56[r], x8[r])));
			}
			let t57 = x4;
			x4 = R([vsubq_u32(x4[0], t51[0])]);
		}
		let t58: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t60 = iota(x0i);
	let t61 = ix_on(live, t60);
	let t62 = ld_u64(x0b as *const u8, t61, 88);
	let t63 = ib2b2d3ebf762a722(l, lid0, live, t62, x3);
	let t64 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
	let t65 = iota(0u32);
	let t66 = words1(t65);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t66[j] as usize * 184));
	let t67: R<1> = R([x6[0]]);
	let t68 = shl64(cat_w(t67, Z1), 4u64 as u32);
	let t69: R<1> = R([x5[0]]);
	let t70 = cat_w(t69, Z1) | t68;
	let t71 = words1(t65);
	stj_u64(live, t70, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t71[j] as usize * 184));
	let t72 = words1(t65);
	stj_u64(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t72[j] as usize * 184));
	let t73 = words1(t65);
	stj_u64(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t73[j] as usize * 184));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i061bd83fd2f3be87(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i063dfadfd87d1465(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: u32 = 0;
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	x2 = (x0 as *const u32).read_unaligned();
	x3 = x0.wrapping_add(8usize);
	x4 = 0u32;
	x5 = x2;
	loop {
		if !(x4 < x5) { break; }
		x6 = x4.wrapping_add(x5).checked_div(2u32).unwrap_or(0);
		if (((x3.wrapping_add((((x6) as u64)).wrapping_mul(32u64) as usize) as *const u32).read_unaligned()) < (x1)) {
			x4 = x6.wrapping_add(1u32);
		} else {
			x5 = x6;
		}
	}
	let mut t0: bool = x4 < x2;
	if t0 {
		t0 = (x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize) as *const u32).read_unaligned() == x1;
	}
	let t1: *const u8;
	if t0 {
		t1 = x3.wrapping_add((x4 as u64).wrapping_mul(32u64) as usize);
	} else {
		t1 = 0u64 as u64 as usize as *const u8;
	}
	res = t1;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06a27c27a3956598(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = iccf92246b536d40a(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = iee711960cdf35c4e(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t6) {
			let t7 = splat(x6);
			let t8: R<1> = R([vcgeq_u32(x1[0], t7[0])]);
			(*x3) = t8;
			let mut t9 = Z1;
			let t10: R<1> = R([vandq_u32(live[0], (*x3)[0])]);
			let t11: R<1> = R([vbicq_u32(live[0], (*x3)[0])]);
			if any(&t10) {
				let t12: R<1>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = ie713fe6cb41d6eb5(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20: R<1> = R([vaddq_u32(t12[0], x1[0])]);
				let t21 = splat(x6);
				let t22: R<1> = R([vsubq_u32(t20[0], t21[0])]);
				let t23: R<2>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = core::mem::transmute::<R<1>, [u32; 8]>(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[8 + j] = vgetq_lane_u32::<0>(t29[1]);
					}
					t23 = core::mem::transmute::<[u32; 16], R<2>>(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = ib56d9c7a0af815c3(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<1> = R([t23[0]]);
				t9 = R([vbslq_u32(t10[0], t33[0], t9[0])]);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				t9 = R([vbslq_u32(t11[0], t35[0], t9[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t9[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = R([vsubq_u32(x1[0], t36[0])]);
		let t37 = iccf92246b536d40a(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `i128_sub`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06f9887af9339b8b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072321722a825b5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x34 = [[0u8; 128]; 8];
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
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x35, mut x36, mut x37] = [Z1; 14];
	let mut x29 = Z2;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = if5c1a8d9aa4812fb(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i556270d6317fc0ac(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32);
			let t30 = splat64(x15 as usize as u64);
			let t31 = splat(2u32);
			let t32 = i5eb6b67aede8ef98(l, lid0, live, t30, t0, t31);
			let t33 = ix_on(live, t32);
			x23 = ld_u32(x15 as *const u8, t33, 1);
			let t34 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x17);
			let t35 = splat(4294967295u32);
			x24 = R([vcneq_u32(t34[0], t35[0])]);
			x25 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t36 = ibc8a0e4174134693(l, lid0, live, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25);
			let t37 = splat(x21);
			x26 = R([vandq_u32(t36[0], t37[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t38 = live;
			let mut t39 = Z1;
			loop {
				let t40 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t38 = R([vandq_u32(vbicq_u32(t38[0], t39[0]), t40[0])]);
				if !any(&t38) { break; }
				let t41 = splat(16u32);
				let t42: R<1> = R([vmulq_u32(t41[0], x26[0])]);
				let t43: R<1> = R([t42[0]]);
				let t44 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t43, Z1);
				x29 = cat_w(lo(t44), hi(t44));
				let t45 = addrs_w(x29, t38);
				let t46: R<1>;
				let t47 = bits(&t38);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
					let mut t49 = [0u32; 8];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8);
						t49[j] = t51;
					}
					t46 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				} else {
					t46 = i37864869d0862691(l, lid0, t38, x29);
				}
				x30 = t46;
				let t52: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				{
					let t54 = iota(x10.wrapping_add(1u32));
					let t55 = ifa235788f3a6c942(l, lid0, t53, x29, t21, t54);
					x30 = R([vbslq_u32(t53[0], t55[0], x30[0])]);
				}
				let t56: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
				if any(&t57) {
					let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t57[0], t58[0], x27[0])]);
					t39 = R([vorrq_u32(t39[0], t57[0])]);
				}
				let t59: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				if any(&t59) {
					let t60 = splat(1u32);
					let t61: R<1> = R([vsubq_u32(x30[0], t60[0])]);
					let t62 = idb433a4a6f032077(l, lid0, t59, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25, t61, x17, x18);
					let t63: R<1> = R([vandq_u32(t59[0], t62[0])]);
					if any(&t63) {
						t39 = R([vorrq_u32(t39[0], t63[0])]);
					}
					let t64: R<1> = R([vbicq_u32(vandq_u32(t59[0], live[0]), t39[0])]);
					if any(&t64) {
						let t65: R<1> = R([vaddq_u32(x26[0], t60[0])]);
						let t66 = splat(x21);
						let t67: R<1> = R([vandq_u32(t65[0], t66[0])]);
						x26 = R([vbslq_u32(t64[0], t67[0], x26[0])]);
					}
				}
				let t68: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				let t69 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t70: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t71 = splat(4u32);
				let t72: R<1> = R([vmulq_u32(t71[0], x26[0])]);
				let t73 = splat(1u32);
				let t74: R<1> = R([vaddq_u32(t72[0], t73[0])]);
				let t75: R<1> = R([vmulq_u32(t71[0], t74[0])]);
				let t76: R<1> = R([t75[0]]);
				let t77 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t76, Z1);
				let t78 = cat_w(lo(t77), hi(t77));
				let t79 = i6f740536c8e71488(l, lid0, t70, t78, x23);
				x31 = R([vbslq_u32(t70[0], x27[0], x31[0])]);
			}
			let t80: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t80) {
				let t81 = splat(2147483647u32);
				x32 = R([vandq_u32(x25[0], t81[0])]);
				let t82 = splat(x18.wrapping_mul(8u32));
				let t83: R<1> = R([vaddq_u32(t82[0], x32[0])]);
				let t84: R<1>;
				let t85 = bits(&t80);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
					let mut t87 = [0u32; 8];
					let mut t88 = t85;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t86[j]);
						t87[j] = if t89 { u32::MAX } else { 0 };
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t87);
				} else {
					let t90 = splat64(x14 as usize as u64);
					t84 = i34384edc517d1117(l, lid0, t80, t90, t83);
				}
				x33 = t84;
				let t91: R<1> = R([vandq_u32(t80[0], x33[0])]);
				if any(&t91) {
					let t92 = splat(4u32);
					let t93: R<1> = R([vmulq_u32(t92[0], x26[0])]);
					let t94: R<1> = R([vaddq_u32(t93[0], t31[0])]);
					let t95: R<1> = R([vmulq_u32(t92[0], t94[0])]);
					let t96 = ia18f3e0e26b6709a(l, lid0, t91, arg0, x11, x14, t29.as_ptr(), x15, x10);
					let t97: R<1> = R([t96[0]]);
					let t98: R<1> = R([vsubq_u32(t35[0], t97[0])]);
					let t99: R<1> = R([t95[0]]);
					let t100 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t99, Z1);
					let t101 = cat_w(lo(t100), hi(t100));
					let t102 = i44b6f6fa60418a4c(l, lid0, t91, t101, t98);
				}
				let t103: R<1> = R([vmvnq_u32(x27[0])]);
				let t104: R<1> = R([vandq_u32(t80[0], t103[0])]);
				{
					let t105 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x31 = R([vbslq_u32(t104[0], t105[0], x31[0])]);
				}
				let t106: R<1> = R([vbicq_u32(t80[0], t103[0])]);
				if any(&t106) {
					let t107 = splat(if (t29.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t108: R<1> = R([vandq_u32(x33[0], t107[0])]);
					let t109: R<1> = R([vandq_u32(t106[0], t108[0])]);
					if any(&t109) {
						x35 = iac1eef04d66fd706(l, lid0, t109, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x34.as_mut_ptr() as *const u8, 0u32);
						let t110 = splat64(arg0 as usize as u64);
						let t111 = splat64(x14 as usize as u64);
						x36 = i4026b887f7e0c61b(l, lid0, t109, t110, t111, t29.as_ptr(), x32, x34.as_mut_ptr() as *const u8, 0u32, x35);
						let t112: R<1> = R([vcneq_u32(x19[0], t35[0])]);
						let t113: R<1> = R([vandq_u32(t109[0], t112[0])]);
						let mut t114: R<1> = t112;
						if any(&t113) {
							let t115 = i5c4c6ad3d945490b(l, lid0, t113, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x10, x20, x19);
							let t116: R<1> = R([vcneq_u32(t115[0], t35[0])]);
							t114 = R([vbslq_u32(t113[0], t116[0], t114[0])]);
						}
						x37 = t114;
						let t117 = splat(0i32 as u32);
						let t118: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t117[0]))]);
						let t119: R<1> = R([vandq_u32(t109[0], t118[0])]);
						{
							let t120: R<1> = R([vceqq_u32(x36[0], t21[0])]);
							let t121: R<1> = R([vandq_u32(t120[0], x37[0])]);
							x31 = R([vbslq_u32(t119[0], t121[0], x31[0])]);
						}
						let t122: R<1> = R([vbicq_u32(t109[0], t118[0])]);
						if any(&t122) {
							let t123: R<1> = R([vceqq_u32(x36[0], t21[0])]);
							let t124: R<1> = R([vandq_u32(t122[0], t123[0])]);
							{
								let t125: R<1> = R([vmvnq_u32(x37[0])]);
								x31 = R([vbslq_u32(t124[0], t125[0], x31[0])]);
							}
							let t126: R<1> = R([vbicq_u32(t122[0], t123[0])]);
							if any(&t126) {
								let t127 = splat(2147483648u32);
								let t128: R<1> = R([vandq_u32(x36[0], t127[0])]);
								let t129: R<1> = R([vceqq_u32(t128[0], t21[0])]);
								let t130: R<1> = R([vandq_u32(t126[0], t129[0])]);
								let mut t131: R<1> = t129;
								if any(&t130) {
									let t132: R<2>;
									let t133 = bits(&t130);
									if t133.count_ones() <= 2 {
										let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let mut t135 = [0u32; 16];
										let mut t136 = t133;
										while t136 != 0 {
											let j = t136.trailing_zeros() as usize;
											t136 &= t136 - 1;
											let t137 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), arg0, t29.as_ptr(), t134[j]);
											let t138: u64 = t137 as usize as u64;
											t135[j] = t138 as u32;
											t135[8 + j] = (t138 >> 32) as u32;
										}
										t132 = core::mem::transmute::<[u32; 16], R<2>>(t135);
									} else {
										let t139 = splat64(arg0 as usize as u64);
										t132 = i4f1e80375c560e64(l, lid0, t130, t139, t29.as_ptr(), x32);
									}
									let t140 = splat(268435455u32);
									let t141: R<1> = R([vandq_u32(x36[0], t140[0])]);
									let t142 = splat(1u32);
									let t143: R<1> = R([vsubq_u32(t141[0], t142[0])]);
									let t144: R<1>;
									let t145 = bits(&t130);
									if t145.count_ones() <= 2 {
										let t146 = core::mem::transmute::<R<2>, [u32; 16]>(t132);
										let t147 = core::mem::transmute::<R<1>, [u32; 8]>(t143);
										let mut t148 = [0u32; 8];
										let mut t149 = t145;
										while t149 != 0 {
											let j = t149.trailing_zeros() as usize;
											t149 &= t149 - 1;
											let t150 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t146[8 + j] as u64) << 32 | t146[j] as u64) as usize as *const u8, t147[j]);
											t148[j] = t150 as u32;
										}
										t144 = core::mem::transmute::<[u32; 8], R<1>>(t148);
									} else {
										t144 = i1c16358baa90b734(l, lid0, t130, t132, t143);
									}
									let t151: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t144[0]), vreinterpretq_s32_u32(t117[0]))]);
									t131 = R([vbslq_u32(t130[0], t151[0], t131[0])]);
								}
								x31 = R([vbslq_u32(t126[0], t131[0], x31[0])]);
							}
						}
					}
					let t152: R<1> = R([vbicq_u32(t106[0], t108[0])]);
					if any(&t152) {
						let t153: R<1> = R([vceqq_u32(x19[0], t35[0])]);
						let t154: R<1> = R([vbicq_u32(t152[0], t153[0])]);
						let mut t155: R<1> = t153;
						if any(&t154) {
							let t156 = i5c4c6ad3d945490b(l, lid0, t154, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x10, x20, x19);
							let t157: R<1> = R([vcneq_u32(t156[0], t35[0])]);
							let t158 = splat(0i32 as u32);
							let t159: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t158[0]))]);
							let t160: R<1> = R([vshrq_n_u32::<31>(t157[0])]);
							let t161: R<1> = R([vshrq_n_u32::<31>(t159[0])]);
							let t162: R<1> = R([vceqq_u32(t160[0], t161[0])]);
							t155 = R([vbslq_u32(t154[0], t162[0], t155[0])]);
						}
						x31 = R([vbslq_u32(t152[0], t155[0], x31[0])]);
					}
				}
			}
			let t163: R<1> = R([vmvnq_u32(x31[0])]);
			let t164: R<1> = R([vandq_u32(live[0], t163[0])]);
			{
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let mut t167 = [0u32; 8];
					let mut t168 = t166;
					while t168 != 0 {
						let j = t168.trailing_zeros() as usize;
						t168 &= t168 - 1;
						let t169 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t167[j] = t169;
					}
					t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
				} else {
					let t170 = splat64(x15 as usize as u64);
					t165 = i5eb6b67aede8ef98(l, lid0, t164, t170, t0, t12);
				}
				let t171 = splat(1879048191u32);
				let t172 = words1(t165);
				stj_u32(t164, t171, |j| (x15 as *mut u8).add(t172[j] as usize * 1));
			}
		}
	}
}

/// `ukl_fence_device`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072aa7279677628a(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
}

/// `enc_resid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07eca2b3f0d3f7ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<2>) -> [[u8; 16]; 8] {
	let [mut x4_0, mut x5_0, mut x6_0, mut x4_8, mut x5_8, mut x6_8] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = i26eb9fbcfa37d8df(l, lid0, live, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x4_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 16);
	let t3 = ix_on(live, t1);
	x4_8 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t3, 16);
	let t4 = i641311186bea05e9(l, lid0, live, x2, x3);
	let t5 = ix_on(live, t1);
	x5_0 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t5, 16);
	let t6 = ix_on(live, t1);
	x5_8 = ld_u64((t4.as_ptr() as *const u8).wrapping_add(8) as *const u8, t6, 16);
	x6_0 = x4_0 + x5_0;
	let t7 = x4_8 + x5_8;
	let t8 = lt64(x6_0, x4_0);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x6_8 = t7 + cat_w(t14, Z1);
	let t15 = i26eb9fbcfa37d8df(l, lid0, live, x0);
	let mut t16 = [[0u8; 16]; 8];
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x6_0);
	let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x6_8);
	for j in 0..8 { (t16[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t17[8 + j] as u64) << 32 | t17[j] as u64); (t16[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64); }
	let t19 = iea16b1e97f0ac810(l, lid0, live, t15.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32);
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rr_tape_u32`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0802e85d949ee57f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u64) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1);
	res = lda_u32(t0, live);
	return res;
}

/// `sk_labelled`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0811a12302195364(l: &Launch, lid0: u32, k: R<1>, x0: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 0i64;
	if t0 {
		t0 = (x0 as u64) < 4294967296u64;
	}
	res = t0;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08122297cd4b3b1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i1f5086f597907bbb(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = i4f183bad7316eb74(l, lid0, live, a2, x1.wrapping_sub(a3), x2);
		res = splat64(t0 as u64);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		res = i3a417d984f1399d3(l, lid0, live, a2, x1, x2);
		return res;
	}
	let t1: i64;
	if ((a5) == (2u32)) {
		t1 = i24e2a540df547c1d(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	} else {
		t1 = i9eed04bc3e56aedf(l, lid0, live, a4, x1.wrapping_sub(a3), x2);
	}
	res = splat64(t1 as u64);
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0826f4db77f54f51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = idf5b6583818d6bfe(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `runs_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08907385b38ebd81(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7c3f3de696de4968(l, lid0, live, x0);
	let t1 = i21437ad219764e5f(l, lid0, live, x0, x1);
	let t2 = ic6a60a85d1b7b2a5(l, lid0, live, t0.wrapping_add((t1 as u64).wrapping_mul(4u64) as usize));
	res = t2 == x1.wrapping_add(1u32);
	return res;
}

/// `own_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i089732c819d78a5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(24usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = (a1.wrapping_add(4usize) as *const u32).read_unaligned();
	} else {
		t0 = iae1f517d99912b43(l, lid0, live, a2, a3);
	}
	res = t0;
	return res;
}

/// `consolidate_encruns_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a2ffa3d65a8bb4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_80 = (t5.as_ptr().wrapping_add(80) as *const u32).read_unaligned();
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_88) > (1u32)) {
			t8 = x9_88;
		} else {
			t8 = 1u32;
		}
		t7 = x9_80.wrapping_mul(t8);
	}
	res = t7;
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08de670c92819dc8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x26: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x35: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x14, mut x15, mut x16, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x33, mut x34] = [Z1; 25];
	let mut x17 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = Z1;
	x6 = t6;
	let t7 = splat(4294967295u32);
	let t8: R<1> = R([vceqq_u32(x5[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		res = R([vbslq_u32(t9[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, live, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vcneq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		if any(&t21) {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 88);
			let t24: R<1>;
			let t25 = bits(&t21);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t23);
				let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = t30;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t28);
			} else {
				t24 = i4e7f85ed6c92bde8(l, lid0, t21, t23, x1);
			}
			let t31 = ix_on(t21, t0);
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 88);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 88);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 88);
			let t37: R<1>;
			let t38 = bits(&t21);
			if t38.count_ones() <= 2 {
				let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], 2u32);
					t41[j] = t43;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t41);
			} else {
				t37 = i5eb6b67aede8ef98(l, lid0, t21, t34, t36, t19);
			}
			let t44: R<1> = R([t37[0]]);
			let t45 = t32 + cat_w(t44, Z1);
			let t46 = lda_u32(t45, t21);
			let t47: R<1>;
			let t48 = bits(&t21);
			if t48.count_ones() <= 2 {
				let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t24);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
				let mut t52 = [0u32; 8];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = i5b54aea518ae52a9(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t56: R<1> = R([vandq_u32(t21[0], t55[0])]);
			{
				res = R([vbslq_u32(t56[0], t6[0], res[0])]);
				live = R([vbicq_u32(live[0], t56[0])]);
			}
			let t57: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t57) {
				let t58 = ix_on(t57, t0);
				let t59 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t58, 88);
				let t60: R<1>;
				let t61 = bits(&t57);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t64 = [0u32; 8];
					let mut t65 = t61;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j]);
						t64[j] = t66;
					}
					t60 = core::mem::transmute::<[u32; 8], R<1>>(t64);
				} else {
					t60 = i4e7f85ed6c92bde8(l, lid0, t57, t59, x1);
				}
				let t67 = splat(4u32);
				x8 = R([vceqq_u32(t60[0], t67[0])]);
				let t68 = ix_on(t57, t0);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 88);
				let t70: R<1>;
				let t71 = bits(&t57);
				if t71.count_ones() <= 2 {
					let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
					let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t74 = [0u32; 8];
					let mut t75 = t71;
					while t75 != 0 {
						let j = t75.trailing_zeros() as usize;
						t75 &= t75 - 1;
						let t76 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], 2u32);
						t74[j] = t76;
					}
					t70 = core::mem::transmute::<[u32; 8], R<1>>(t74);
				} else {
					t70 = i5fc9e3d704c246fd(l, lid0, t57, t69, x5, 2u32);
				}
				x9 = t70;
				let t77: R<1> = R([vceqq_u32(x9[0], t7[0])]);
				let t78: R<1> = R([vandq_u32(x8[0], t77[0])]);
				let t79: R<1> = R([vandq_u32(t57[0], t78[0])]);
				{
					res = R([vbslq_u32(t79[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t57[0], live[0])]);
				if any(&t80) {
					let mut t81 = Z1;
					let t82: R<1> = R([vandq_u32(t80[0], x8[0])]);
					let t83: R<1> = R([vbicq_u32(t80[0], x8[0])]);
					if any(&t82) {
						let t84 = ix_on(t82, t0);
						let t85 = ld_u64(x0b as *const u8, t84, 88);
						let t86: R<1>;
						let t87 = bits(&t82);
						if t87.count_ones() <= 2 {
							let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
							let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let mut t90 = [0u32; 8];
							let mut t91 = t87;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t88[8 + j] as u64) << 32 | t88[j] as u64) as usize as *const u8, t89[j]);
								t90[j] = vgetq_lane_u32::<0>(t92[0]);
							}
							t86 = core::mem::transmute::<[u32; 8], R<1>>(t90);
						} else {
							t86 = ia931b8b27c609d86(l, lid0, t82, t85, x9);
						}
						t81 = R([vbslq_u32(t82[0], t86[0], t81[0])]);
					}
					{
						t81 = R([vbslq_u32(t83[0], t6[0], t81[0])]);
					}
					x10 = t81;
					let t93 = ix_on(t80, t0);
					let t94 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t93, 88);
					let t95: R<1>;
					let t96 = bits(&t80);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
						let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t99 = [0u32; 8];
						let mut t100 = t96;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t102 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t101, t98[j]);
							t99[j] = t102;
						}
						t95 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t95 = i43f6c8d4c7fa56ef(l, lid0, t80, t94, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x11 = t95;
					let t103 = i061af30df395c2ed(l, lid0, t80, x0b, x0i, x1, x5, x7);
					x13 = i76542f9f7af866e6(l, lid0, t80, t103.as_ptr() as *const u8, 0u32);
					let mut t104 = t80;
					loop {
						let t105: R<1> = R([vcneq_u32(x13[0], t7[0])]);
						t104 = R([vandq_u32(t104[0], t105[0])]);
						if !any(&t104) { break; }
						let mut t106 = Z1;
						let t107: R<1> = R([vandq_u32(t104[0], x8[0])]);
						let mut t108: R<1> = x8;
						if any(&t107) {
							let t109: R<1> = R([vcgeq_u32(x13[0], x10[0])]);
							let t110: R<1> = R([vbicq_u32(t107[0], t109[0])]);
							let mut t111: R<1> = t109;
							if any(&t110) {
								let t112 = ix_on(t110, t0);
								let t113 = ld_u64(x0b as *const u8, t112, 88);
								let t114 = i528d0ba5eb22eeb9(l, lid0, t110, t113, x9, x13);
								let t115: R<1> = R([vmvnq_u32(t114[0])]);
								t111 = R([vbslq_u32(t110[0], t115[0], t111[0])]);
							}
							t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
						}
						let t116: R<1> = R([vandq_u32(t104[0], t108[0])]);
						if any(&t116) {
							t106 = R([vorrq_u32(t106[0], t116[0])]);
						}
						let t117: R<1> = R([vbicq_u32(vandq_u32(t104[0], live[0]), t106[0])]);
						if any(&t117) {
							let t118 = i10ffda9752e2c1f9(l, lid0, t117, x0b, x0i, x1, x5, x7, x13);
							let t119: R<1> = R([vmvnq_u32(t118[0])]);
							let t120: R<1> = R([vandq_u32(t117[0], t119[0])]);
							if any(&t120) {
								t106 = R([vorrq_u32(t106[0], t120[0])]);
							}
							let t121: R<1> = R([vbicq_u32(vandq_u32(t117[0], live[0]), t106[0])]);
							if any(&t121) {
								let t122: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t123: R<1> = R([vandq_u32(t121[0], t122[0])]);
								let mut t124: R<1> = t122;
								if any(&t123) {
									let t125 = ix_on(t123, t0);
									let t126 = ld_u64(x0b as *const u8, t125, 88);
									let t127 = ix_on(t123, t0);
									let t128 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t127, 88);
									let t129 = id2ce8cb0afbbefc0(l, lid0, t123, t126, t128, x0b.wrapping_add(40u64 as usize), x0i, x5, x11, x7, x13);
									let t130: R<1> = R([vmvnq_u32(t129[0])]);
									t124 = R([vbslq_u32(t123[0], t130[0], t124[0])]);
								}
								let t131: R<1> = R([vandq_u32(t121[0], t124[0])]);
								if any(&t131) {
									t106 = R([vorrq_u32(t106[0], t131[0])]);
								}
								let t132: R<1> = R([vbicq_u32(vandq_u32(t121[0], live[0]), t106[0])]);
								if any(&t132) {
									let t133: R<1>;
									let t134 = bits(&t132);
									if t134.count_ones() <= 2 {
										let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
										let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t138 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t139 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t140 = [0u32; 8];
										let mut t141 = t134;
										while t141 != 0 {
											let j = t141.trailing_zeros() as usize;
											t141 &= t141 - 1;
											let t142 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t135[j], t136[j], 1i32, ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
											t140[j] = t142;
										}
										t133 = core::mem::transmute::<[u32; 8], R<1>>(t140);
									} else {
										let t143 = splat(1i32 as u32);
										t133 = i1db6f251ab9851b5(l, lid0, t132, x0b, x0i, x1, x13, t143, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t132[0], t133[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t132[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t132[0])]);
									}
								}
							}
						}
						let t144: R<1> = R([vandq_u32(t104[0], live[0])]);
						let t145 = i76542f9f7af866e6(l, lid0, t144, t103.as_ptr() as *const u8, 0u32);
						x13 = R([vbslq_u32(t144[0], t145[0], x13[0])]);
						t104 = R([vandq_u32(t104[0], live[0])]);
					}
					let t146: R<1> = R([vandq_u32(t80[0], live[0])]);
					if any(&t146) {
						res = R([vbslq_u32(t146[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t146[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t147 = ix_on(live, t0);
			let t148 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t147, 88);
			let t149: R<1>;
			let t150 = bits(&live);
			if t150.count_ones() <= 2 {
				let t151 = core::mem::transmute::<R<2>, [u32; 16]>(t148);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t153 = [0u32; 8];
				let mut t154 = t150;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t156 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8, t155, t152[j]);
					t153[j] = t156;
				}
				t149 = core::mem::transmute::<[u32; 8], R<1>>(t153);
			} else {
				t149 = ie2eafda16d6e3230(l, lid0, live, t148, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x14 = t149;
			let t157: R<1> = R([vcneq_u32(x14[0], t7[0])]);
			let t158: R<1> = R([vandq_u32(live[0], t157[0])]);
			if any(&t158) {
				let t159: R<1>;
				let t160 = bits(&t158);
				if t160.count_ones() <= 2 {
					let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t162 = [0u32; 8];
					let mut t163 = t160;
					while t163 != 0 {
						let j = t163.trailing_zeros() as usize;
						t163 &= t163 - 1;
						let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t165 = i652e6620f433241a(l, lid0, splat(u32::MAX), t164, t161[j]);
						t162[j] = t165;
					}
					t159 = core::mem::transmute::<[u32; 8], R<1>>(t162);
				} else {
					t159 = i9f7bdbe58f46332b(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x15 = t159;
				let t166: R<1>;
				let t167 = bits(&t158);
				if t167.count_ones() <= 2 {
					let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
					let mut t169 = [0u32; 8];
					let mut t170 = t167;
					while t170 != 0 {
						let j = t170.trailing_zeros() as usize;
						t170 &= t170 - 1;
						let t171: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t172 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), t171, t168[j]);
						t169[j] = t172;
					}
					t166 = core::mem::transmute::<[u32; 8], R<1>>(t169);
				} else {
					t166 = i96b5d874534095ab(l, lid0, t158, x0b.wrapping_add(40u64 as usize), x0i, x14);
				}
				x16 = t166;
				let t173: R<1> = R([vcgeq_u32(x15[0], x16[0])]);
				let t174: R<1> = R([vandq_u32(t158[0], t173[0])]);
				{
					res = R([vbslq_u32(t174[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t174[0])]);
				}
				let t175: R<1> = R([vandq_u32(t158[0], live[0])]);
				if any(&t175) {
					let t176 = ix_on(t175, t0);
					let t177 = ld_u64(x0b as *const u8, t176, 88);
					let t178: R<2>;
					let t179 = bits(&t175);
					if t179.count_ones() <= 2 {
						let t180 = core::mem::transmute::<R<2>, [u32; 16]>(t177);
						let t181 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
						let mut t182 = [0u32; 16];
						let mut t183 = t179;
						while t183 != 0 {
							let j = t183.trailing_zeros() as usize;
							t183 &= t183 - 1;
							let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t185 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t180[8 + j] as u64) << 32 | t180[j] as u64) as usize as *const u8, t184, t181[j]);
							let t186: u64 = t185 as usize as u64;
							t182[j] = t186 as u32;
							t182[8 + j] = (t186 >> 32) as u32;
						}
						t178 = core::mem::transmute::<[u32; 16], R<2>>(t182);
					} else {
						t178 = i102499986f683236(l, lid0, t175, t177, x0b.wrapping_add(40u64 as usize), x0i, x14);
					}
					x17 = t178;
					let t187 = addrs_w(x17, t175);
					x18 = x15;
					let mut t188 = t175;
					loop {
						let t189: R<1> = R([vcltq_u32(x18[0], x16[0])]);
						t188 = R([vandq_u32(t188[0], t189[0])]);
						if !any(&t188) { break; }
						let mut t190 = Z1;
						let t191 = ic7376b809c04d4c1(l, lid0, t188, x0b, x0i, x1, x17, x18);
						let t192: R<1> = R([vmvnq_u32(t191[0])]);
						let t193: R<1> = R([vandq_u32(t188[0], t192[0])]);
						if any(&t193) {
							t190 = R([vorrq_u32(t190[0], t193[0])]);
						}
						let t194: R<1> = R([vbicq_u32(vandq_u32(t188[0], live[0]), t190[0])]);
						if any(&t194) {
							let t195: R<1>;
							let t196 = bits(&t194);
							if t196.count_ones() <= 2 {
								let t197 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
								let t198 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
								let mut t199 = [0u32; 8];
								let mut t200 = t196;
								while t200 != 0 {
									let j = t200.trailing_zeros() as usize;
									t200 &= t200 - 1;
									let t201 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t197[8 + j] as u64) << 32 | t197[j] as u64) as usize as *const u8, t198[j]);
									t199[j] = t201 as u32;
								}
								t195 = core::mem::transmute::<[u32; 8], R<1>>(t199);
							} else {
								t195 = i1c16358baa90b734(l, lid0, t194, x17, x18);
							}
							let t202: R<1>;
							let t203 = bits(&t194);
							if t203.count_ones() <= 2 {
								let t204 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t205 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
								let t206 = core::mem::transmute::<R<1>, [u32; 8]>(t195);
								let t207 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t208 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t209 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t210 = [0u32; 8];
								let mut t211 = t203;
								while t211 != 0 {
									let j = t211.trailing_zeros() as usize;
									t211 &= t211 - 1;
									let t212 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t204[j], t205[j], t206[j] as i32, ((t207[8 + j] as u64) << 32 | t207[j] as u64) as usize as *const u8, t208[j], t209[j]);
									t210[j] = t212;
								}
								t202 = core::mem::transmute::<[u32; 8], R<1>>(t210);
							} else {
								t202 = i1db6f251ab9851b5(l, lid0, t194, x0b, x0i, x1, x18, t195, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t194[0], t202[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t194[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t194[0])]);
							}
						}
						let t213: R<1> = R([vandq_u32(t188[0], live[0])]);
						let t214 = x18;
						x18 = R([vsubq_u32(x18[0], t213[0])]);
						t188 = R([vandq_u32(t188[0], live[0])]);
					}
					let t215: R<1> = R([vandq_u32(t175[0], live[0])]);
					if any(&t215) {
						res = R([vbslq_u32(t215[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t215[0])]);
					}
				}
			}
			if any(&live) {
				let t216: R<1>;
				let t217 = bits(&live);
				if t217.count_ones() <= 2 {
					let mut t218 = [0u32; 8];
					let mut t219 = t217;
					while t219 != 0 {
						let j = t219.trailing_zeros() as usize;
						t219 &= t219 - 1;
						let t220: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t221 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t220);
						t218[j] = if t221 { u32::MAX } else { 0 };
					}
					t216 = core::mem::transmute::<[u32; 8], R<1>>(t218);
				} else {
					t216 = i8e38b58981893d2e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t222: R<1> = R([vmvnq_u32(t216[0])]);
				let t223: R<1> = R([vandq_u32(live[0], t222[0])]);
				{
					res = R([vbslq_u32(t223[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t223[0])]);
				}
				if any(&live) {
					let t224 = ix_on(live, t0);
					let t225 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t224, 88);
					let t226: R<1>;
					let t227 = bits(&live);
					if t227.count_ones() <= 2 {
						let t228 = core::mem::transmute::<R<2>, [u32; 16]>(t225);
						let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t230 = [0u32; 8];
						let mut t231 = t227;
						while t231 != 0 {
							let j = t231.trailing_zeros() as usize;
							t231 &= t231 - 1;
							let t232 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t228[8 + j] as u64) << 32 | t228[j] as u64) as usize as *const u8, t229[j], 2u32);
							t230[j] = t232;
						}
						t226 = core::mem::transmute::<[u32; 8], R<1>>(t230);
					} else {
						t226 = i5fc9e3d704c246fd(l, lid0, live, t225, x5, 2u32);
					}
					x19 = R([vbslq_u32(live[0], t226[0], x19[0])]);
					let t233 = ix_on(live, t0);
					let t234 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t233, 88);
					let t235: R<1>;
					let t236 = bits(&live);
					if t236.count_ones() <= 2 {
						let t237 = core::mem::transmute::<R<2>, [u32; 16]>(t234);
						let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t239 = [0u32; 8];
						let mut t240 = t236;
						while t240 != 0 {
							let j = t240.trailing_zeros() as usize;
							t240 &= t240 - 1;
							let t241 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t237[8 + j] as u64) << 32 | t237[j] as u64) as usize as *const u8, t238[j], 3u32);
							t239[j] = t241;
						}
						t235 = core::mem::transmute::<[u32; 8], R<1>>(t239);
					} else {
						t235 = i5fc9e3d704c246fd(l, lid0, live, t234, x5, 3u32);
					}
					x20 = t235;
					let t242 = ix_on(live, t0);
					let t243 = ld_u64(x0b as *const u8, t242, 88);
					let t244: R<1>;
					let t245 = bits(&live);
					if t245.count_ones() <= 2 {
						let t246 = core::mem::transmute::<R<2>, [u32; 16]>(t243);
						let t247 = core::mem::transmute::<R<1>, [u32; 8]>(x19);
						let mut t248 = [0u32; 8];
						let mut t249 = t245;
						while t249 != 0 {
							let j = t249.trailing_zeros() as usize;
							t249 &= t249 - 1;
							let t250 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t246[8 + j] as u64) << 32 | t246[j] as u64) as usize as *const u8, t247[j]);
							t248[j] = vgetq_lane_u32::<0>(t250[0]);
						}
						t244 = core::mem::transmute::<[u32; 8], R<1>>(t248);
					} else {
						t244 = ia931b8b27c609d86(l, lid0, live, t243, x19);
					}
					x21 = t244;
					let t251 = ix_on(live, t0);
					let t252 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t251, 88);
					let t253: R<1>;
					let t254 = bits(&live);
					if t254.count_ones() <= 2 {
						let t255 = core::mem::transmute::<R<2>, [u32; 16]>(t252);
						let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t257 = [0u32; 8];
						let mut t258 = t254;
						while t258 != 0 {
							let j = t258.trailing_zeros() as usize;
							t258 &= t258 - 1;
							let t259 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t255[8 + j] as u64) << 32 | t255[j] as u64) as usize as *const u8, t256[j]);
							t257[j] = if t259 { u32::MAX } else { 0 };
						}
						t253 = core::mem::transmute::<[u32; 8], R<1>>(t257);
					} else {
						t253 = i9b718872bf565273(l, lid0, live, t252, x1);
					}
					let mut t260 = Z1;
					let t261: R<1> = R([vandq_u32(live[0], t253[0])]);
					let t262: R<1> = R([vbicq_u32(live[0], t253[0])]);
					{
						let t263 = splat((-1i32) as u32);
						t260 = R([vbslq_u32(t261[0], t263[0], t260[0])]);
					}
					{
						let t264 = splat(1i32 as u32);
						t260 = R([vbslq_u32(t262[0], t264[0], t260[0])]);
					}
					x22 = t260;
					let t265: R<1>;
					let t266 = bits(&live);
					if t266.count_ones() <= 2 {
						let mut t267 = [0u32; 8];
						let mut t268 = t266;
						while t268 != 0 {
							let j = t268.trailing_zeros() as usize;
							t268 &= t268 - 1;
							let t269 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t267[j] = vgetq_lane_u32::<0>(t269[0]);
						}
						t265 = core::mem::transmute::<[u32; 8], R<1>>(t267);
					} else {
						t265 = i86dfb1cfb598a9c2(l, lid0, live, x0b, x0i);
					}
					x23 = R([vbslq_u32(live[0], t265[0], x23[0])]);
					let t270: R<1>;
					let t271 = bits(&live);
					if t271.count_ones() <= 2 {
						let t272 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let t273 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
						let mut t274 = [0u32; 8];
						let mut t275 = t271;
						while t275 != 0 {
							let j = t275.trailing_zeros() as usize;
							t275 &= t275 - 1;
							let t276: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t277 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t276, t272[j] as i32, t273[j] != 0);
							t274[j] = if t277 { u32::MAX } else { 0 };
						}
						t270 = core::mem::transmute::<[u32; 8], R<1>>(t274);
					} else {
						t270 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x22, x23);
					}
					x24 = t270;
					let t278: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
					let t279: R<1>;
					let t280 = bits(&live);
					if t280.count_ones() <= 2 {
						let t281 = core::mem::transmute::<R<1>, [u32; 8]>(t278);
						let t282 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
						let mut t283 = [0u32; 8];
						let mut t284 = t280;
						while t284 != 0 {
							let j = t284.trailing_zeros() as usize;
							t284 &= t284 - 1;
							let t285: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
							let t286 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t285, t281[j] as i32, t282[j] != 0);
							t283[j] = if t286 { u32::MAX } else { 0 };
						}
						t279 = core::mem::transmute::<[u32; 8], R<1>>(t283);
					} else {
						t279 = i88ad238efce0cfa7(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t278, x23);
					}
					x25 = t279;
					let t287: R<1> = R([vceqq_u32(x20[0], t7[0])]);
					let t288: R<1> = R([vandq_u32(live[0], t287[0])]);
					if any(&t288) {
						let t289: R<1> = R([vceqq_u32(x19[0], t7[0])]);
						let t290: R<1> = R([vmvnq_u32(x25[0])]);
						let t291: R<1> = R([vorrq_u32(t289[0], t290[0])]);
						let t292: R<1> = R([vandq_u32(t288[0], t291[0])]);
						{
							res = R([vbslq_u32(t292[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t292[0])]);
						}
						let t293: R<1> = R([vandq_u32(t288[0], live[0])]);
						if any(&t293) {
							let t294 = ix_on(t293, t0);
							let t295 = ld_u64(x0b as *const u8, t294, 88);
							let t296 = ib2b2d3ebf762a722(l, lid0, t293, t295, x19);
							x27 = i76542f9f7af866e6(l, lid0, t293, t296.as_ptr() as *const u8, 0u32);
							let mut t297 = t293;
							loop {
								let t298: R<1> = R([vcneq_u32(x27[0], t7[0])]);
								t297 = R([vandq_u32(t297[0], t298[0])]);
								if !any(&t297) { break; }
								let mut t299 = Z1;
								let t300 = i10ffda9752e2c1f9(l, lid0, t297, x0b, x0i, x1, x5, x19, x27);
								let t301: R<1> = R([vmvnq_u32(t300[0])]);
								let t302: R<1> = R([vbicq_u32(t297[0], t301[0])]);
								let mut t303: R<1> = t301;
								if any(&t302) {
									let t304 = i38a4a273036ac94e(l, lid0, t302, x0b, x0i, x1, x5, x27, -1i32);
									let t305: R<1> = R([vmvnq_u32(t304[0])]);
									t303 = R([vbslq_u32(t302[0], t305[0], t303[0])]);
								}
								let t306: R<1> = R([vandq_u32(t297[0], t303[0])]);
								if any(&t306) {
									t299 = R([vorrq_u32(t299[0], t306[0])]);
								}
								let t307: R<1> = R([vbicq_u32(vandq_u32(t297[0], live[0]), t299[0])]);
								if any(&t307) {
									let t308: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
									let t309: R<1>;
									let t310 = bits(&t307);
									if t310.count_ones() <= 2 {
										let t311 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t312 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
										let t313 = core::mem::transmute::<R<1>, [u32; 8]>(t308);
										let t314 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t317 = [0u32; 8];
										let mut t318 = t310;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t311[j], t312[j], t313[j] as i32, ((t314[8 + j] as u64) << 32 | t314[j] as u64) as usize as *const u8, t315[j], t316[j]);
											t317[j] = t319;
										}
										t309 = core::mem::transmute::<[u32; 8], R<1>>(t317);
									} else {
										t309 = i1db6f251ab9851b5(l, lid0, t307, x0b, x0i, x1, x27, t308, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t307[0], t309[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t307[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t307[0])]);
									}
								}
								let t320: R<1> = R([vandq_u32(t297[0], live[0])]);
								let t321 = i76542f9f7af866e6(l, lid0, t320, t296.as_ptr() as *const u8, 0u32);
								x27 = R([vbslq_u32(t320[0], t321[0], x27[0])]);
								t297 = R([vandq_u32(t297[0], live[0])]);
							}
							let t322: R<1> = R([vandq_u32(t293[0], live[0])]);
							if any(&t322) {
								res = R([vbslq_u32(t322[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t322[0])]);
							}
						}
					}
					if any(&live) {
						x28 = R([vbslq_u32(live[0], x21[0], x28[0])]);
						let mut t323 = Z1;
						let t324: R<1> = R([vandq_u32(live[0], x24[0])]);
						let t325: R<1> = R([vbicq_u32(live[0], x24[0])]);
						if any(&t324) {
							let t326 = ix_on(t324, t0);
							let t327 = ld_u64(x0b as *const u8, t326, 88);
							let t328: R<1>;
							let t329 = bits(&t324);
							if t329.count_ones() <= 2 {
								let t330 = core::mem::transmute::<R<2>, [u32; 16]>(t327);
								let t331 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t332 = [0u32; 8];
								let mut t333 = t329;
								while t333 != 0 {
									let j = t333.trailing_zeros() as usize;
									t333 &= t333 - 1;
									let t334 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t330[8 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
									t332[j] = vgetq_lane_u32::<0>(t334[0]);
								}
								t328 = core::mem::transmute::<[u32; 8], R<1>>(t332);
							} else {
								t328 = ia931b8b27c609d86(l, lid0, t324, t327, x20);
							}
							t323 = R([vbslq_u32(t324[0], t328[0], t323[0])]);
						}
						{
							t323 = R([vbslq_u32(t325[0], x21[0], t323[0])]);
						}
						x29 = R([vbslq_u32(live[0], t323[0], x29[0])]);
						let mut t335 = live;
						loop {
							let t336: R<1> = R([vcltq_u32(x28[0], x29[0])]);
							t335 = R([vandq_u32(t335[0], t336[0])]);
							if !any(&t335) { break; }
							let mut t337 = Z1;
							let t338 = ix_on(t335, t0);
							let t339 = ld_u64(x0b as *const u8, t338, 88);
							let t340 = i528d0ba5eb22eeb9(l, lid0, t335, t339, x20, x28);
							let t341: R<1> = R([vmvnq_u32(t340[0])]);
							let t342: R<1> = R([vbicq_u32(t335[0], t341[0])]);
							let mut t343: R<1> = t341;
							if any(&t342) {
								let t344 = i10ffda9752e2c1f9(l, lid0, t342, x0b, x0i, x1, x5, x20, x28);
								let t345: R<1> = R([vmvnq_u32(t344[0])]);
								t343 = R([vbslq_u32(t342[0], t345[0], t343[0])]);
							}
							let t346: R<1> = R([vbicq_u32(t335[0], t343[0])]);
							let mut t347: R<1> = t343;
							if any(&t346) {
								let t348 = i38a4a273036ac94e(l, lid0, t346, x0b, x0i, x1, x5, x28, 1i32);
								let t349: R<1> = R([vmvnq_u32(t348[0])]);
								t347 = R([vbslq_u32(t346[0], t349[0], t347[0])]);
							}
							let t350: R<1> = R([vandq_u32(t335[0], t347[0])]);
							if any(&t350) {
								t337 = R([vorrq_u32(t337[0], t350[0])]);
							}
							let t351: R<1> = R([vbicq_u32(vandq_u32(t335[0], live[0]), t337[0])]);
							if any(&t351) {
								let t352: R<1>;
								let t353 = bits(&t351);
								if t353.count_ones() <= 2 {
									let t354 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t355 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
									let t356 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
									let t357 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t358 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t359 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t360 = [0u32; 8];
									let mut t361 = t353;
									while t361 != 0 {
										let j = t361.trailing_zeros() as usize;
										t361 &= t361 - 1;
										let t362 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t354[j], t355[j], t356[j] as i32, ((t357[8 + j] as u64) << 32 | t357[j] as u64) as usize as *const u8, t358[j], t359[j]);
										t360[j] = t362;
									}
									t352 = core::mem::transmute::<[u32; 8], R<1>>(t360);
								} else {
									t352 = i1db6f251ab9851b5(l, lid0, t351, x0b, x0i, x1, x28, x22, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t351[0], t352[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t351[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t351[0])]);
								}
							}
							let t363: R<1> = R([vandq_u32(t335[0], live[0])]);
							let t364 = x28;
							x28 = R([vsubq_u32(x28[0], t363[0])]);
							t335 = R([vandq_u32(t335[0], live[0])]);
						}
						if any(&live) {
							let t365: R<1> = R([vceqq_u32(x19[0], t7[0])]);
							let t366: R<1> = R([vmvnq_u32(x25[0])]);
							let t367: R<1> = R([vorrq_u32(t365[0], t366[0])]);
							let t368: R<1> = R([vandq_u32(live[0], t367[0])]);
							{
								res = R([vbslq_u32(t368[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t368[0])]);
							}
							if any(&live) {
								x30 = R([vbslq_u32(live[0], x20[0], x30[0])]);
								let mut t369 = live;
								loop {
									let t370: R<1> = R([vcneq_u32(x30[0], t7[0])]);
									let t371: R<1> = R([vcneq_u32(x30[0], x19[0])]);
									let t372: R<1> = R([vandq_u32(t370[0], t371[0])]);
									t369 = R([vandq_u32(t369[0], t372[0])]);
									if !any(&t369) { break; }
									let t373 = ix_on(t369, t0);
									let t374 = ld_u64(x0b as *const u8, t373, 88);
									let t375 = i8606449c724b172b(l, lid0, t369, t374, x30);
									let t376 = iota(0u32);
									let t377 = ix_on(t369, t376);
									let t378 = ld_u32((t375.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t377, 80);
									x30 = R([vbslq_u32(t369[0], t378[0], x30[0])]);
								}
								let t379: R<1> = R([vceqq_u32(x30[0], x19[0])]);
								let t380: R<1> = R([vandq_u32(live[0], t379[0])]);
								if any(&t380) {
									x30 = x20;
									let mut t381 = t380;
									loop {
										let t382: R<1> = R([vcneq_u32(x30[0], x19[0])]);
										t381 = R([vandq_u32(t381[0], t382[0])]);
										if !any(&t381) { break; }
										let mut t383 = Z1;
										let t384 = ix_on(t381, t0);
										let t385 = ld_u64(x0b as *const u8, t384, 88);
										let t386 = i8606449c724b172b(l, lid0, t381, t385, x30);
										x32 = 0u32;
										let t387: R<1>;
										let t388 = bits(&t381);
										if t388.count_ones() <= 2 {
											let mut t389 = [0u32; 8];
											let mut t390 = t388;
											while t390 != 0 {
												let j = t390.trailing_zeros() as usize;
												t390 &= t390 - 1;
												let t391: *const u8 = ((t386.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t392 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t391);
												t389[j] = t392;
											}
											t387 = core::mem::transmute::<[u32; 8], R<1>>(t389);
										} else {
											t387 = i54e2521cc0e44927(l, lid0, t381, t386.as_ptr() as *const u8, 0u32);
										}
										x33 = t387;
										let mut t393 = t381;
										loop {
											let t394 = splat(x32);
											let t395: R<1> = R([vcltq_u32(t394[0], x33[0])]);
											t393 = R([vandq_u32(t393[0], t395[0])]);
											if !any(&t393) { break; }
											let mut t396 = Z1;
											let t397 = ix_on(t393, t0);
											let t398 = ld_u64(x0b as *const u8, t397, 88);
											let t399 = splat(x32);
											x34 = i0dfaa93bba9d7128(l, lid0, t393, t398, t386.as_ptr() as *const u8, 0u32, t399);
											let t400: R<1> = R([vceqq_u32(x34[0], t7[0])]);
											let t401: R<1> = R([vcgeq_u32(x34[0], x21[0])]);
											let t402: R<1> = R([vorrq_u32(t400[0], t401[0])]);
											let t403: R<1> = R([vbicq_u32(t393[0], t402[0])]);
											let mut t404: R<1> = t402;
											if any(&t403) {
												let t405 = ix_on(t403, t0);
												let t406 = ld_u64(x0b as *const u8, t405, 88);
												let t407 = iota(0u32);
												let t408 = ix_on(t403, t407);
												let t409 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t408, 80);
												let t410 = i528d0ba5eb22eeb9(l, lid0, t403, t406, t409, x34);
												let t411: R<1> = R([vmvnq_u32(t410[0])]);
												t404 = R([vbslq_u32(t403[0], t411[0], t404[0])]);
											}
											let t412: R<1> = R([vbicq_u32(t393[0], t404[0])]);
											let mut t413: R<1> = t404;
											if any(&t412) {
												let t414 = i10ffda9752e2c1f9(l, lid0, t412, x0b, x0i, x1, x5, x19, x34);
												let t415: R<1> = R([vmvnq_u32(t414[0])]);
												t413 = R([vbslq_u32(t412[0], t415[0], t413[0])]);
											}
											let t416: R<1> = R([vbicq_u32(t393[0], t413[0])]);
											let mut t417: R<1> = t413;
											if any(&t416) {
												let t418 = i38a4a273036ac94e(l, lid0, t416, x0b, x0i, x1, x5, x34, -1i32);
												let t419: R<1> = R([vmvnq_u32(t418[0])]);
												t417 = R([vbslq_u32(t416[0], t419[0], t417[0])]);
											}
											let t420: R<1> = R([vandq_u32(t393[0], t417[0])]);
											if any(&t420) {
												t396 = R([vorrq_u32(t396[0], t420[0])]);
											}
											let t421: R<1> = R([vbicq_u32(vandq_u32(t393[0], live[0]), t396[0])]);
											if any(&t421) {
												let t422: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
												let t423: R<1>;
												let t424 = bits(&t421);
												if t424.count_ones() <= 2 {
													let t425 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t426 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
													let t427 = core::mem::transmute::<R<1>, [u32; 8]>(t422);
													let t428 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t429 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t430 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t431 = [0u32; 8];
													let mut t432 = t424;
													while t432 != 0 {
														let j = t432.trailing_zeros() as usize;
														t432 &= t432 - 1;
														let t433 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t425[j], t426[j], t427[j] as i32, ((t428[8 + j] as u64) << 32 | t428[j] as u64) as usize as *const u8, t429[j], t430[j]);
														t431[j] = t433;
													}
													t423 = core::mem::transmute::<[u32; 8], R<1>>(t431);
												} else {
													t423 = i1db6f251ab9851b5(l, lid0, t421, x0b, x0i, x1, x34, t422, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t421[0], t423[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t421[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t421[0])]);
												}
											}
											let t434: R<1> = R([vandq_u32(t393[0], live[0])]);
											let t435 = x32;
											x32 = x32.wrapping_add(1u32);
											t393 = R([vandq_u32(t393[0], live[0])]);
										}
										let t436: R<1> = R([vbicq_u32(vandq_u32(t381[0], live[0]), t383[0])]);
										if any(&t436) {
											let t437 = iota(0u32);
											let t438 = ix_on(t436, t437);
											let t439 = ld_u32((t386.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t438, 80);
											x30 = R([vbslq_u32(t436[0], t439[0], x30[0])]);
										}
										let t440: R<1> = R([vandq_u32(t381[0], live[0])]);
										t381 = R([vandq_u32(t381[0], live[0])]);
									}
									let t441: R<1> = R([vandq_u32(t380[0], live[0])]);
									if any(&t441) {
										res = R([vbslq_u32(t441[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t441[0])]);
									}
								}
								if any(&live) {
									x35 = 0u32;
									let mut t442 = live;
									loop {
										let t443 = splat(x35);
										let t444: R<1> = R([vcltq_u32(t443[0], x21[0])]);
										t442 = R([vandq_u32(t442[0], t444[0])]);
										if !any(&t442) { break; }
										let mut t445 = Z1;
										let t446 = ix_on(t442, t0);
										let t447 = ld_u64(x0b as *const u8, t446, 88);
										let t448 = splat(x35);
										let t449 = i528d0ba5eb22eeb9(l, lid0, t442, t447, x19, t448);
										let t450: R<1> = R([vmvnq_u32(t449[0])]);
										let t451: R<1> = R([vbicq_u32(t442[0], t450[0])]);
										let mut t452: R<1> = t450;
										if any(&t451) {
											let t453 = ix_on(t451, t0);
											let t454 = ld_u64(x0b as *const u8, t453, 88);
											let t455 = splat(x35);
											let t456 = i528d0ba5eb22eeb9(l, lid0, t451, t454, x20, t455);
											t452 = R([vbslq_u32(t451[0], t456[0], t452[0])]);
										}
										let t457: R<1> = R([vbicq_u32(t442[0], t452[0])]);
										let mut t458: R<1> = t452;
										if any(&t457) {
											let t459 = splat(x35);
											let t460 = i10ffda9752e2c1f9(l, lid0, t457, x0b, x0i, x1, x5, x19, t459);
											let t461: R<1> = R([vmvnq_u32(t460[0])]);
											t458 = R([vbslq_u32(t457[0], t461[0], t458[0])]);
										}
										let t462: R<1> = R([vbicq_u32(t442[0], t458[0])]);
										let mut t463: R<1> = t458;
										if any(&t462) {
											let t464 = splat(x35);
											let t465 = i38a4a273036ac94e(l, lid0, t462, x0b, x0i, x1, x5, t464, -1i32);
											let t466: R<1> = R([vmvnq_u32(t465[0])]);
											t463 = R([vbslq_u32(t462[0], t466[0], t463[0])]);
										}
										let t467: R<1> = R([vandq_u32(t442[0], t463[0])]);
										if any(&t467) {
											t445 = R([vorrq_u32(t445[0], t467[0])]);
										}
										let t468: R<1> = R([vbicq_u32(vandq_u32(t442[0], live[0]), t445[0])]);
										if any(&t468) {
											let t469: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x22[0])))]);
											let t470: R<1>;
											let t471 = bits(&t468);
											if t471.count_ones() <= 2 {
												let t472 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t473 = core::mem::transmute::<R<1>, [u32; 8]>(t469);
												let t474 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t475 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t476 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t477 = [0u32; 8];
												let mut t478 = t471;
												while t478 != 0 {
													let j = t478.trailing_zeros() as usize;
													t478 &= t478 - 1;
													let t479 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t472[j], x35, t473[j] as i32, ((t474[8 + j] as u64) << 32 | t474[j] as u64) as usize as *const u8, t475[j], t476[j]);
													t477[j] = t479;
												}
												t470 = core::mem::transmute::<[u32; 8], R<1>>(t477);
											} else {
												let t480 = splat(x35);
												t470 = i1db6f251ab9851b5(l, lid0, t468, x0b, x0i, x1, t480, t469, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t468[0], t470[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t468[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t468[0])]);
											}
										}
										let t481: R<1> = R([vandq_u32(t442[0], live[0])]);
										let t482 = x35;
										x35 = x35.wrapping_add(1u32);
										t442 = R([vandq_u32(t442[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], live[0])]);
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i091af269696ddb5b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i54cc422d38e780c4(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i8fb7ca1be2b8b898(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i726eb9c947aab882(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i726eb9c947aab882(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i726eb9c947aab882(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i726eb9c947aab882(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i8fb7ca1be2b8b898(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0922cf7e065fdad3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut x2 = Z1;
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(336u64);
	let t1 = lda_u64(t0, live);
	x1 = x0 + t1;
	let t2 = addrs_w(x1, live);
	let t3 = x0 + splat64(444u64);
	x2 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6 = x0 + splat64(392u64);
	let t7 = lda_u64(t6, live);
	let t8 = eq64(t7, splat64(0u64));
	let t9: R<1> = R([vorrq_u32(t5[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	if any(&t10) {
		let t11: R<1>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i33913ec16f0e851f(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i4ea0ba58beddf592(l, lid0, t10, x1);
		}
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t17 = i802454d4e888592b(l, lid0, live, x1);
		}
		let t23 = x0 + splat64(392u64);
		let t24 = lda_u64(t23, live);
		let t25 = x0 + t24;
		let t26 = splat(2u32);
		let t27: R<1> = R([vceqq_u32(x2[0], t26[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
		{
			let t31 = splat(4u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(4u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		let t33: R<1> = R([t28[0]]);
		let t34 = t25 + cat_w(t33, Z1);
		let t35 = lda_u32(t34, live);
		let t36: R<1> = R([vaddq_u32(t17[0], t35[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ic_words`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0923fb02808295b1(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_mul(x1 as u64).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
	return res;
}

/// `consolidate_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0929f896243f7817(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0941ee83db8c0822(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia893664ddfd44c29(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094ffa6fb960e195(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 == 6u32;
	if !t0 {
		t0 = x0 == 8u32;
	}
	res = t0;
	return res;
}

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096028717b329210(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z1;
	let t7: R<1> = R([vcgtq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t3[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = R([vbslq_u32(t10[0], t13[0], t9[0])]);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = R([vbslq_u32(t11[0], t14[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `rl`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096e30986a79374c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `cache_index_room`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09bfa32b7b3a4511(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = icdebbcf750390b4c(l, lid0, live, x0);
	x1 = 2u32.wrapping_mul(t0);
	let t1 = i12904d9fceec0513(l, lid0, live, x0);
	let t2: u32;
	if t1 {
		let t3: u32;
		if ((x1) > (16u32)) {
			t3 = x1;
		} else {
			t3 = 16u32;
		}
		t2 = 32u32.wrapping_add(4u32.wrapping_mul(t3));
	} else {
		t2 = 0u32;
	}
	res = t2;
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c2af0136d513c1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: bool = false;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x12 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let mut t11: bool = x12 == 4u32;
		if !t11 {
			t11 = x12 == 3u32;
		}
		if t11 {
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13 = i95883d5f5c3defea(l, lid0, live, t12);
			let t14 = ia847df80af381a4b(l, lid0, live, arg5, 10u32, 384u32.wrapping_add(4u32.wrapping_mul(t13)) as u64);
			if !(t14) {
				return;
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(320usize) as *mut u32).write_unaligned(0u32);
			if ((x12) == (3u32)) {
				return;
			}
		}
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t16: bool = (x14.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
		if !t16 {
			t16 = (x14.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
		}
		if t16 {
			return;
		}
		if (((x14.wrapping_add(324usize) as *const u32).read_unaligned()) != (0u32)) {
			(x14.wrapping_add(356usize) as *mut u32).write_unaligned(1u32);
			return;
		}
		x15 = 0i32 != 0;
		x16 = 0i32 != 0;
		x17 = 0u32;
		't17: loop {
			if !(x17 < 8u32) { break; }
			't18: {
				let t19 = i793a484afe7d18bd(l, lid0, live, x13, x11.wrapping_mul(8u32).wrapping_add(x17));
				if !(t19) {
					break 't18;
				}
				let t20: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				x18 = i23fa898e87babca6(l, lid0, live, arg0, t20);
				x19 = i9d717b69ec7f538a(l, lid0, live, x18);
				let t21: u32;
				if x19 {
					t21 = idb16c44b2d552bb4(l, lid0, live, x18);
				} else {
					t21 = 0u32;
				}
				x20 = t21;
				let t22: u32;
				if x19 {
					t22 = (x18.wrapping_add(340usize) as *const u32).read_unaligned();
				} else {
					t22 = 0u32;
				}
				x21 = t22;
				x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
				x23 = (x14.wrapping_add((x22.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x21) > (0u32)) {
					x16 = 1i32 != 0;
				}
				if ((x20) > (x23)) {
					x15 = 1i32 != 0;
				}
				if ((x12) == (2u32)) {
					(x14.wrapping_add((x22 as u64) as usize) as *mut u32).write_unaligned(x23);
					(x14.wrapping_add((x22.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x20);
				}
			}
			let t23 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		if ((x12) == (2u32)) {
			return;
		}
		if x16 {
			(x14.wrapping_add(356usize) as *mut u32).write_unaligned(2u32);
			return;
		}
		if (((x14.wrapping_add(364usize) as *const u32).read_unaligned()) == (1u32)) {
			x24 = (x14.wrapping_add(372usize) as *const u32).read_unaligned();
			(x14.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			if ((x24) != (0u32)) {
				(x14.wrapping_add(368usize) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(x24));
			} else {
				(x14.wrapping_add(364usize) as *mut u32).write_unaligned(2u32);
			}
		} else {
			(x14.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			if !(x15) {
				(x14.wrapping_add(356usize) as *mut u32).write_unaligned(1u32);
				return;
			}
		}
		(x14.wrapping_add(352usize) as *mut u32).write_unaligned((x14.wrapping_add(352usize) as *const u32).read_unaligned().wrapping_add(1u32));
	}
}

/// `wv_of_stratum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a1c084d47459951(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0 = splat(if x3 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((x3) == (4294967295u32))) {
		let t1 = splat64(x0 as usize as u64);
		let t2 = i8b008846a4031683(l, lid0, live, t1, x2);
		let t3 = splat(12u32);
		let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = R([vceqq_u32(t6[0], t7[0])]);
	}
	res = t0;
	return res;
}

/// `wave_head_settle_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a8c8350cabc9c7f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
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
	let mut x22: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23] = [Z1; 4];
	let [mut x24, mut x25] = [Z2; 2];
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16 = splat(1610612737u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z1;
			let t21 = i5eb6b67aede8ef98(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = if5c1a8d9aa4812fb(l, lid0, live, t24, t23, t25);
			x20 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i556270d6317fc0ac(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vcneq_u32(x20[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				x23 = ieed005653960b779(l, lid0, t31, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
				x24 = i9d27e00167023c4e(l, lid0, t31, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x10, x19, x20);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x23[0])]);
				let t34 = splat(1u32);
				let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
				let t36: R<1> = R([vmulq_u32(t32[0], t35[0])]);
				let t37 = splat(384u32);
				let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
				let t39 = ix_on(t31, t38);
				let t40 = ld_u32(x16 as *const u8, t39, 1);
				let t41 = sx64(t40);
				x25 = x24 + t41;
				let t42 = lt64s(x25, splat64(0i64 as u64));
				let t43: R<1> = R([vandq_u32(t31[0], t42[0])]);
				if any(&t43) {
					let t44: R<2>;
					let t45 = bits(&t43);
					if t45.count_ones() <= 2 {
						let mut t46 = [0u32; 16];
						let mut t47 = t45;
						while t47 != 0 {
							let j = t47.trailing_zeros() as usize;
							t47 &= t47 - 1;
							let t48 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t49: u64 = t48 as usize as u64;
							t46[j] = t49 as u32;
							t46[8 + j] = (t49 >> 32) as u32;
						}
						t44 = core::mem::transmute::<[u32; 16], R<2>>(t46);
					} else {
						let t50 = i23fa898e87babca6(l, lid0, t43, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t44 = splat64(t50 as usize as u64);
					}
					ia4197ab82e416702(l, lid0, t43, t44, arg5, 3u32);
					live = R([vbicq_u32(live[0], t43[0])]);
				}
				let t51: R<1> = R([vandq_u32(t31[0], live[0])]);
				if any(&t51) {
					let t52: R<1> = R([x24[0]]);
					let t53: R<1> = R([vmulq_u32(t32[0], x23[0])]);
					let t54 = splat(2u32);
					let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
					let t56: R<1> = R([vmulq_u32(t32[0], t55[0])]);
					let t57: R<1> = R([vaddq_u32(t37[0], t56[0])]);
					let t58 = words1(t57);
					stj_u32(t51, t52, |j| (x16 as *mut u8).add(t58[j] as usize * 1));
					let t59 = eq64(x24, splat64(0i64 as u64));
					let t60 = eq64(x25, splat64(0i64 as u64));
					let t61: R<1> = R([vshrq_n_u32::<31>(t59[0])]);
					let t62: R<1> = R([vshrq_n_u32::<31>(t60[0])]);
					let t63: R<1> = R([vceqq_u32(t61[0], t62[0])]);
					let t64: R<1> = R([vandq_u32(t51[0], t63[0])]);
					{
						let t65: R<1>;
						let t66 = bits(&t64);
						if t66.count_ones() <= 2 {
							let mut t67 = [0u32; 8];
							let mut t68 = t66;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t67[j] = t69;
							}
							t65 = core::mem::transmute::<[u32; 8], R<1>>(t67);
						} else {
							let t70 = splat64(x15 as usize as u64);
							t65 = i5eb6b67aede8ef98(l, lid0, t64, t70, t0, t12);
						}
						let t71 = splat(1879048190u32);
						let t72 = words1(t65);
						stj_u32(t64, t71, |j| (x15 as *mut u8).add(t72[j] as usize * 1));
					}
				}
			}
			let t73: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t73) {
				let t74: R<1>;
				let t75 = bits(&t73);
				if t75.count_ones() <= 2 {
					let mut t76 = [0u32; 8];
					let mut t77 = t75;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
						t76[j] = t78;
					}
					t74 = core::mem::transmute::<[u32; 8], R<1>>(t76);
				} else {
					let t79 = splat64(x15 as usize as u64);
					let t80 = splat(2u32);
					t74 = i5eb6b67aede8ef98(l, lid0, t73, t79, t0, t80);
				}
				let t81 = ix_on(t73, t74);
				let t82 = ld_u32(x15 as *const u8, t81, 1);
				let t83 = splat(0i32 as u32);
				let t84: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t82[0]), vreinterpretq_s32_u32(t83[0]))]);
				let t85: R<1> = R([vandq_u32(t73[0], t84[0])]);
				let mut t86: R<1> = t84;
				if any(&t85) {
					let t87: R<1>;
					let t88 = bits(&t85);
					if t88.count_ones() <= 2 {
						let mut t89 = [0u32; 8];
						let mut t90 = t88;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = ic5b5d6f1b3e0a733(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t89[j] = vgetq_lane_u32::<0>(t91[0]);
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t89);
					} else {
						t87 = iaab80d2482503645(l, lid0, t85, x11, x14, x15, t0, x17);
					}
					let t92: R<1> = R([vcneq_u32(t87[0], t29[0])]);
					t86 = R([vbslq_u32(t85[0], t92[0], t86[0])]);
				}
				let t93: R<1> = R([vandq_u32(t73[0], t86[0])]);
				if any(&t93) {
					let t94 = splat(2147483647u32);
					let t95: R<1> = R([vandq_u32(x21[0], t94[0])]);
					let t96 = ieed005653960b779(l, lid0, t93, arg0, x11, x12, x13, x14, t28.as_ptr(), x15, x16, t0, x19, t95, x17, x18);
					let t97: R<1> = R([vcneq_u32(t96[0], t29[0])]);
					let t98: R<1> = R([vandq_u32(t93[0], t97[0])]);
					{
						let t99: R<1>;
						let t100 = bits(&t98);
						if t100.count_ones() <= 2 {
							let mut t101 = [0u32; 8];
							let mut t102 = t100;
							while t102 != 0 {
								let j = t102.trailing_zeros() as usize;
								t102 &= t102 - 1;
								let t103 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t101[j] = t103;
							}
							t99 = core::mem::transmute::<[u32; 8], R<1>>(t101);
						} else {
							let t104 = splat64(x15 as usize as u64);
							t99 = i5eb6b67aede8ef98(l, lid0, t98, t104, t0, t12);
						}
						let t105 = splat(1879048191u32);
						let t106 = words1(t99);
						stj_u32(t98, t105, |j| (x15 as *mut u8).add(t106[j] as usize * 1));
					}
				}
			}
		}
	}
}

/// `enc_dict_limit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ad452a6699a07a1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = i0923fb02808295b1(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `ch_w64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adfd6447a528047(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul(x2)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `delta_sort_again`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ae9de9c8bf4cb17(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	if ((x3) >= (x2)) {
		res = 0i32 != 0;
		return res;
	}
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(16u32.wrapping_mul(x3));
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() ^ 1u32);
	res = 16u32.wrapping_mul(x3) < x2;
	return res;
}

/// `rr_nodes`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b2a266bb5bf8137(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(32u64);
	let t1 = t0 + splat64(1u64.wrapping_mul(4u64));
	res = lda_u32(t1, live);
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b471cc974567dd1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = id259033d4430e39f(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i0482d33391214f16(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

