//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `drop_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c961fb505c8f61e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: i32) -> R<1> {
	let mut x6: [R<1>; 65] = [Z1; 65];
	let mut x7: [R<1>; 65] = [Z1; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x8 = Z1;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i7ba4dd9251d6829a(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t4] = R([vbslq_u32(live[0], x10_0[0], x6[t4][0])]);
		let t5 = (x9 as u64).wrapping_mul(4u64) as usize / 4;
		x7[t5] = R([vbslq_u32(live[0], x10_4[0], x7[t5][0])]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let mut t9 = Z1;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t12 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
			let t13: R<1> = R([vcltq_u32(x6[t11][0], x7[t12][0])]);
			let t14: R<1> = R([vandq_u32(t7[0], t13[0])]);
			let mut t15: R<1> = t13;
			if any(&t14) {
				let t16: R<1> = R([vceqq_u32(x11[0], t10[0])]);
				let t17: R<1> = R([vbicq_u32(t14[0], t16[0])]);
				let mut t18: R<1> = t16;
				if any(&t17) {
					let t19 = (x12 as u64).wrapping_mul(4u64) as usize / 4;
					let t20: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
					let t21: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
					let t22 = cat_w(t20, t21);
					let t23: [u32; 8] = words1(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words1(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i47f214bdcd4d8fcd(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = R([vbslq_u32(t17[0], t26[0], t18[0])]);
				}
				t15 = R([vbslq_u32(t14[0], t18[0], t15[0])]);
			}
			let t27: R<1> = R([vandq_u32(t7[0], t15[0])]);
			{
				let t28 = splat(x12);
				x11 = R([vbslq_u32(t27[0], t28[0], x11[0])]);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30: R<1> = R([vceqq_u32(x11[0], t10[0])]);
		let t31: R<1> = R([vandq_u32(t7[0], t30[0])]);
		{
			res = R([vbslq_u32(t31[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t9[0])]);
		if any(&t32) {
			let t33: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t34: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t35 = cat_w(t33, t34);
			let t36: [u32; 8] = words1(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words1(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(t38[0], t40[0])]);
			let t42: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t43: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t44 = cat_w(t42, t43);
			let t45: [u32; 8] = words1(t32);
			let t46: [u32; 8] = core::array::from_fn(|j| if t45[j] != 0 { let e = words1(lo(t44))[j] / 4; assert!(e < 65); e } else { 0 });
			let t47: [u32; 8] = words1(t32);
			let t48 = words1(t41);
			for j in 0..8 { if t47[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t46[j] as usize * 8 + h * 8 + j) = t48[h * 8 + j]; } } }
			x13 = t39;
			let t49 = ix_on(t32, x11);
			let t50 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t49, 80);
			let t51: R<1> = R([vtstq_u32(t50[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t32[0], t51[0])]);
			let mut t53: R<1> = t51;
			if any(&t52) {
				let t54 = i382fbde85a53b908(l, lid0, t52, x0, x11, x13);
				let t55 = ne64(t54, x2);
				t53 = R([vbslq_u32(t52[0], t55[0], t53[0])]);
			}
			let t56: R<1> = R([vandq_u32(t32[0], t53[0])]);
			if any(&t56) {
				t9 = R([vorrq_u32(t9[0], t56[0])]);
			}
			let t57: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t9[0])]);
			if any(&t57) {
				let t58 = i1e6e2dc1079fe8ee(l, lid0, t57, x0, x11, x2, x13);
				let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
				if any(&t59) {
					t9 = R([vorrq_u32(t9[0], t59[0])]);
				}
				let t60: R<1> = R([vbicq_u32(vandq_u32(t57[0], live[0]), t9[0])]);
				if any(&t60) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t61 = t60;
						loop {
							let t62 = ix_on(t61, x11);
							let t63 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t62, 80);
							let t64 = splat(x14);
							let t65: R<1> = R([vcltq_u32(t64[0], t63[0])]);
							t61 = R([vandq_u32(t61[0], t65[0])]);
							if !any(&t61) { break; }
							let t66: R<1> = R([vaddq_u32(x4[0], x8[0])]);
							let t67 = splat(x14);
							let t68 = i53f67c9294f978b8(l, lid0, t61, x0, x11, x13, t67);
							let t69 = bits(&t61);
							if t69.count_ones() <= 2 {
								let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t66);
								let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
								let mut t72 = t69;
								while t72 != 0 {
									let j = t72.trailing_zeros() as usize;
									t72 &= t72 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t70[j], x14, ((t71[8 + j] as u64) << 32 | t71[j] as u64) as i64);
								}
							} else {
								let t73 = splat64(x3 as usize as u64);
								let t74 = splat(x14);
								ib268247b768f5e80(l, lid0, t61, t73, t66, t74, t68);
							}
							let t75: R<1> = R([vandq_u32(t61[0], live[0])]);
							let t76 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t77: R<1> = R([vaddq_u32(x4[0], x8[0])]);
						let t78 = splat64(x3 as usize as u64);
						let t79 = splat(x5 as u32);
						i85354f40b8bb50f2(l, lid0, t60, t78, t77, t79);
					}
					let t80 = x8;
					x8 = R([vsubq_u32(x8[0], t60[0])]);
				}
			}
		}
		let t81: R<1> = R([vandq_u32(t7[0], live[0])]);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d446a8809749de3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i70b161821fa77060(l, lid0, live, x0, x1, x2);
	let t1 = i6cf290150e39ca08(l, lid0, live, x0, t0);
	res = i40203ab05b57a920(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d48d585d1b90bb9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = idca7991ab4b1df7d(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = i4804dd4dc680e9c6(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i6a8ac3039f40001b(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `is_delta`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d717b69ec7f538a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u32).read_unaligned() == 810440018u32;
	return res;
}

/// `probe_built`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7a47d972e2b28c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t0[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4: R<2>;
		let t5 = bits(&t3);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t9 = [0u32; 16];
			let mut t10 = t5;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i7f8d55becd14de51(l, lid0, splat(u32::MAX), x0, t6[j], (t7[8 + j] as u64) << 32 | t7[j] as u64, t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t11[1]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			t4 = i1ba972e6b1c11e16(l, lid0, t3, x0, x1, x2, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], res[r])));
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t12 = live;
		loop {
			let t13 = splat(4294967295u32);
			let t14: R<1> = R([vcneq_u32(x6[0], t13[0])]);
			t12 = R([vandq_u32(t12[0], t14[0])]);
			if !any(&t12) { break; }
			let t15 = splat64(x0 as usize as u64);
			let t16 = i8606449c724b172b(l, lid0, t12, t15, x6);
			let t17 = x5 + splat64(1u64);
			x5 = R(core::array::from_fn(|r| vbslq_u32(t12[0], t17[r], x5[r])));
			let t18: R<1>;
			let t19 = bits(&t12);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t25 = ib057a6b042aa3e15(l, lid0, splat(u32::MAX), t24, (t20[8 + j] as u64) << 32 | t20[j] as u64, t21[j]);
					t22[j] = if t25 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				t18 = i3802ded90ea80cc9(l, lid0, t12, t16.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t26: R<1> = R([vmvnq_u32(t18[0])]);
			let t27: R<1> = R([vandq_u32(t12[0], t26[0])]);
			if any(&t27) {
				let t28 = iota(0u32);
				let t29 = ix_on(t27, t28);
				let t30 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t29, 80);
				let t31 = ix_on(t27, t28);
				let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t31, 80);
				let t33: R<1> = R([vsubq_u32(t30[0], t32[0])]);
				let t34: R<1> = R([t33[0]]);
				let t35 = (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] + cat_w(t34, Z1);
				(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(t27[0], t35[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
			}
			let t36 = iota(0u32);
			let t37 = ix_on(t12, t36);
			x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t37, 80);
			let t38: R<1> = R([vandq_u32(t12[0], live[0])]);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], x5[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7d5c5c7e3eed44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wv_xwalk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dcabf951ef878db(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: bool, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x28: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x15, mut x16, mut x17, mut x18, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x32, mut x33, mut x36, mut x37] = [Z1; 27];
	let [mut x19, mut x30] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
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
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 112);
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
			let t23 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t22, 112);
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
			let t32 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t31, 112);
			let t33 = ix_on(t21, t0);
			let t34 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t33, 112);
			let t35 = ix_on(t21, t0);
			let t36 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t35, 112);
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
					let t54 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t49[j], t50[j], t51[j] as i32);
					t52[j] = t54;
				}
				t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
			} else {
				t47 = id4d7abcc256584a3(l, lid0, t21, x0b, x0i, x5, t24, t46);
			}
			x7 = t47;
			let t55 = ix_on(t21, t0);
			let t56 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t55, 112);
			let t57: R<1>;
			let t58 = bits(&t21);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t64 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t63, t60[j]);
					t61[j] = t64;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				t57 = i840d29f75dba3f07(l, lid0, t21, t56, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x8 = t57;
			let t65: R<1> = R([vceqq_u32(x7[0], t7[0])]);
			let t66: R<1> = R([vandq_u32(t21[0], t65[0])]);
			if any(&t66) {
				let t67: R<1> = R([vcneq_u32(x8[0], t7[0])]);
				let mut t68 = Z1;
				let t69: R<1> = R([vandq_u32(t66[0], t67[0])]);
				let t70: R<1> = R([vbicq_u32(t66[0], t67[0])]);
				if any(&t69) {
					let t71 = iab9b5f0ab5fd0366(l, lid0, t69, x0b, x0i, x1, x8, x2, x3, x4, t6);
					t68 = R([vbslq_u32(t69[0], t71[0], t68[0])]);
				}
				{
					t68 = R([vbslq_u32(t70[0], t6[0], t68[0])]);
				}
				res = R([vbslq_u32(t66[0], t68[0], res[0])]);
				live = R([vbicq_u32(live[0], t66[0])]);
			}
			let t72: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t72) {
				let t73 = ix_on(t72, t0);
				let t74 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t73, 112);
				let t75: R<1>;
				let t76 = bits(&t72);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 8];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j]);
						t79[j] = t81;
					}
					t75 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					t75 = i4e7f85ed6c92bde8(l, lid0, t72, t74, x1);
				}
				let t82 = splat(4u32);
				x9 = R([vceqq_u32(t75[0], t82[0])]);
				let t83 = ix_on(t72, t0);
				let t84 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t83, 112);
				let t85: R<1>;
				let t86 = bits(&t72);
				if t86.count_ones() <= 2 {
					let t87 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
					let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t89 = [0u32; 8];
					let mut t90 = t86;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], 2u32);
						t89[j] = t91;
					}
					t85 = core::mem::transmute::<[u32; 8], R<1>>(t89);
				} else {
					t85 = i5fc9e3d704c246fd(l, lid0, t72, t84, x5, 2u32);
				}
				x10 = t85;
				let t92: R<1> = R([vceqq_u32(x10[0], t7[0])]);
				let t93: R<1> = R([vandq_u32(x9[0], t92[0])]);
				let t94: R<1> = R([vandq_u32(t72[0], t93[0])]);
				{
					res = R([vbslq_u32(t94[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t94[0])]);
				}
				let t95: R<1> = R([vandq_u32(t72[0], live[0])]);
				if any(&t95) {
					let mut t96 = Z1;
					let t97: R<1> = R([vandq_u32(t95[0], x9[0])]);
					let t98: R<1> = R([vbicq_u32(t95[0], x9[0])]);
					if any(&t97) {
						let t99 = ix_on(t97, t0);
						let t100 = ld_u64(x0b as *const u8, t99, 112);
						let t101: R<1>;
						let t102 = bits(&t97);
						if t102.count_ones() <= 2 {
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
							let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
							let mut t105 = [0u32; 8];
							let mut t106 = t102;
							while t106 != 0 {
								let j = t106.trailing_zeros() as usize;
								t106 &= t106 - 1;
								let t107 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, t104[j]);
								t105[j] = vgetq_lane_u32::<0>(t107[0]);
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t105);
						} else {
							t101 = ia931b8b27c609d86(l, lid0, t97, t100, x10);
						}
						t96 = R([vbslq_u32(t97[0], t101[0], t96[0])]);
					}
					{
						t96 = R([vbslq_u32(t98[0], t6[0], t96[0])]);
					}
					x11 = t96;
					let t108 = ix_on(t95, t0);
					let t109 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t108, 112);
					let t110: R<1>;
					let t111 = bits(&t95);
					if t111.count_ones() <= 2 {
						let t112 = core::mem::transmute::<R<2>, [u32; 16]>(t109);
						let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t114 = [0u32; 8];
						let mut t115 = t111;
						while t115 != 0 {
							let j = t115.trailing_zeros() as usize;
							t115 &= t115 - 1;
							let t116: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t117 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t116, t113[j]);
							t114[j] = t117;
						}
						t110 = core::mem::transmute::<[u32; 8], R<1>>(t114);
					} else {
						t110 = i840d29f75dba3f07(l, lid0, t95, t109, x0b.wrapping_add(40u64 as usize), x0i, x5);
					}
					x12 = t110;
					let t118 = ix_on(t95, t0);
					let t119 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t118, 112);
					let t120: R<1>;
					let t121 = bits(&t95);
					if t121.count_ones() <= 2 {
						let t122 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t124 = [0u32; 8];
						let mut t125 = t121;
						while t125 != 0 {
							let j = t125.trailing_zeros() as usize;
							t125 &= t125 - 1;
							let t126 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t122[8 + j] as u64) << 32 | t122[j] as u64) as usize as *const u8, t123[j]);
							t124[j] = t126;
						}
						t120 = core::mem::transmute::<[u32; 8], R<1>>(t124);
					} else {
						t120 = i4e7f85ed6c92bde8(l, lid0, t95, t119, x1);
					}
					let t127 = splat(3u32);
					let t128: R<1> = R([vceqq_u32(t120[0], t127[0])]);
					let t129: R<1> = R([vandq_u32(t95[0], t128[0])]);
					let mut t130: R<1> = t128;
					if any(&t129) {
						let t131 = ix_on(t129, t0);
						let t132 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t131, 112);
						let t133 = ix_on(t129, t0);
						let t134 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t133, 112);
						let t135 = ix_on(t129, t0);
						let t136 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t135, 112);
						let t137: R<1>;
						let t138 = bits(&t129);
						if t138.count_ones() <= 2 {
							let t139 = core::mem::transmute::<R<2>, [u32; 16]>(t134);
							let t140 = core::mem::transmute::<R<1>, [u32; 8]>(t136);
							let mut t141 = [0u32; 8];
							let mut t142 = t138;
							while t142 != 0 {
								let j = t142.trailing_zeros() as usize;
								t142 &= t142 - 1;
								let t143 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t139[8 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, t140[j], 2u32);
								t141[j] = t143;
							}
							t137 = core::mem::transmute::<[u32; 8], R<1>>(t141);
						} else {
							t137 = i5eb6b67aede8ef98(l, lid0, t129, t134, t136, t19);
						}
						let t144: R<1> = R([t137[0]]);
						let t145 = t132 + cat_w(t144, Z1);
						let t146 = lda_u32(t145, t129);
						let t147 = splat(0i32 as u32);
						let t148: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t146[0]), vreinterpretq_s32_u32(t147[0]))]);
						t130 = R([vbslq_u32(t129[0], t148[0], t130[0])]);
					}
					x13 = t130;
					let t149 = if33361abe8bebbfa(l, lid0, t95, x0b, x0i, x1, x5, x7);
					let t150 = bits(&t95);
					if t150.count_ones() <= 2 {
						let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t153 = t150;
						while t153 != 0 {
							let j = t153.trailing_zeros() as usize;
							t153 &= t153 - 1;
							let t154: *const u8 = ((t149.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i8e574a2edd9c500c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t154, t151[j], t152[j]);
						}
					} else {
						let t155 = iota(0u32);
						let t156: R<1> = R([vmulq_u32(t155[0], vdupq_n_u32(200))]);
						let t157: R<1> = R([vmulhiq_u32(t155[0], vdupq_n_u32(200))]);
						let t158 = cat_w(lo(t156), lo(t157));
						let t159 = splat64((t149.as_ptr() as *const u8) as usize as u64) + t158;
						let t160 = cat_w(lo(t159), hi(t159));
						i944e507a76b6b0cc(l, lid0, t95, x0b, x0i, t160, x5, x12);
					}
					x15 = i740320eb72c95b90(l, lid0, t95, t149.as_ptr() as *const u8, 0u32);
					let mut t161 = t95;
					loop {
						let t162: R<1> = R([vcneq_u32(x15[0], t7[0])]);
						t161 = R([vandq_u32(t161[0], t162[0])]);
						if !any(&t161) { break; }
						let mut t163 = Z1;
						let t164: R<1> = R([vandq_u32(t161[0], x9[0])]);
						let mut t165: R<1> = x9;
						if any(&t164) {
							let t166: R<1> = R([vcgeq_u32(x15[0], x11[0])]);
							let t167: R<1> = R([vbicq_u32(t164[0], t166[0])]);
							let mut t168: R<1> = t166;
							if any(&t167) {
								let t169 = ix_on(t167, t0);
								let t170 = ld_u64(x0b as *const u8, t169, 112);
								let t171 = idef096152e91649b(l, lid0, t167, t170, x10, x15);
								let t172: R<1> = R([vmvnq_u32(t171[0])]);
								t168 = R([vbslq_u32(t167[0], t172[0], t168[0])]);
							}
							t165 = R([vbslq_u32(t164[0], t168[0], t165[0])]);
						}
						let t173: R<1> = R([vandq_u32(t161[0], t165[0])]);
						if any(&t173) {
							t163 = R([vorrq_u32(t163[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t163[0])]);
						if any(&t174) {
							let t175 = id5055d37a0e0748f(l, lid0, t174, x0b, x0i, x1, x5, x7, x15);
							let t176: R<1> = R([vmvnq_u32(t175[0])]);
							let t177: R<1> = R([vandq_u32(t174[0], t176[0])]);
							if any(&t177) {
								t163 = R([vorrq_u32(t163[0], t177[0])]);
							}
							let t178: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t163[0])]);
							if any(&t178) {
								let t179: R<1> = R([vcneq_u32(x12[0], t7[0])]);
								let t180: R<1> = R([vandq_u32(t178[0], t179[0])]);
								let mut t181: R<1> = t179;
								if any(&t180) {
									let t182 = ix_on(t180, t0);
									let t183 = ld_u64(x0b as *const u8, t182, 112);
									let t184 = ix_on(t180, t0);
									let t185 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t184, 112);
									let t186 = iedea411a57bd3bc8(l, lid0, t180, t183, t185, x0b.wrapping_add(40u64 as usize), x0i, x5, x12, x7, x15, x13);
									let t187: R<1> = R([vmvnq_u32(t186[0])]);
									t181 = R([vbslq_u32(t180[0], t187[0], t181[0])]);
								}
								let t188: R<1> = R([vandq_u32(t178[0], t181[0])]);
								if any(&t188) {
									t163 = R([vorrq_u32(t163[0], t188[0])]);
								}
								let t189: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t163[0])]);
								if any(&t189) {
									let t190: R<1>;
									let t191 = bits(&t189);
									if t191.count_ones() <= 2 {
										let t192 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t193 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
										let t194 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t195 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t196 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t197 = [0u32; 8];
										let mut t198 = t191;
										while t198 != 0 {
											let j = t198.trailing_zeros() as usize;
											t198 &= t198 - 1;
											let t199 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t192[j], t193[j], 1i32, ((t194[8 + j] as u64) << 32 | t194[j] as u64) as usize as *const u8, t195[j], t196[j]);
											t197[j] = t199;
										}
										t190 = core::mem::transmute::<[u32; 8], R<1>>(t197);
									} else {
										let t200 = splat(1i32 as u32);
										t190 = i3d5f78fb95b91f37(l, lid0, t189, x0b, x0i, x1, x15, t200, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t189[0], t190[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t189[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t189[0])]);
									}
								}
							}
						}
						let t201: R<1> = R([vandq_u32(t161[0], live[0])]);
						let t202 = i740320eb72c95b90(l, lid0, t201, t149.as_ptr() as *const u8, 0u32);
						x15 = R([vbslq_u32(t201[0], t202[0], x15[0])]);
						t161 = R([vandq_u32(t161[0], live[0])]);
					}
					let t203: R<1> = R([vandq_u32(t95[0], live[0])]);
					if any(&t203) {
						let t204: R<1> = R([vcneq_u32(x12[0], t7[0])]);
						let mut t205 = Z1;
						let t206: R<1> = R([vandq_u32(t203[0], t204[0])]);
						let t207: R<1> = R([vbicq_u32(t203[0], t204[0])]);
						if any(&t206) {
							let t208 = iab9b5f0ab5fd0366(l, lid0, t206, x0b, x0i, x1, x12, x2, x3, x4, x6);
							t205 = R([vbslq_u32(t206[0], t208[0], t205[0])]);
						}
						{
							t205 = R([vbslq_u32(t207[0], x6[0], t205[0])]);
						}
						res = R([vbslq_u32(t203[0], t205[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
		}
		if any(&live) {
			let t209 = ix_on(live, t0);
			let t210 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t209, 112);
			let t211: R<1>;
			let t212 = bits(&live);
			if t212.count_ones() <= 2 {
				let t213 = core::mem::transmute::<R<2>, [u32; 16]>(t210);
				let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut t215 = [0u32; 8];
				let mut t216 = t212;
				while t216 != 0 {
					let j = t216.trailing_zeros() as usize;
					t216 &= t216 - 1;
					let t217: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t218 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t213[8 + j] as u64) << 32 | t213[j] as u64) as usize as *const u8, t217, t214[j]);
					t215[j] = t218;
				}
				t211 = core::mem::transmute::<[u32; 8], R<1>>(t215);
			} else {
				t211 = i293d7a00d2d7d386(l, lid0, live, t210, x0b.wrapping_add(40u64 as usize), x0i, x5);
			}
			x16 = t211;
			let t219: R<1> = R([vcneq_u32(x16[0], t7[0])]);
			let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
			if any(&t220) {
				let t221: R<1>;
				let t222 = bits(&t220);
				if t222.count_ones() <= 2 {
					let t223 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t224 = [0u32; 8];
					let mut t225 = t222;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t227 = i652e6620f433241a(l, lid0, splat(u32::MAX), t226, t223[j]);
						t224[j] = t227;
					}
					t221 = core::mem::transmute::<[u32; 8], R<1>>(t224);
				} else {
					t221 = i4b4dc79fae64c8b7(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x17 = t221;
				let t228: R<1>;
				let t229 = bits(&t220);
				if t229.count_ones() <= 2 {
					let t230 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
					let mut t231 = [0u32; 8];
					let mut t232 = t229;
					while t232 != 0 {
						let j = t232.trailing_zeros() as usize;
						t232 &= t232 - 1;
						let t233: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t234 = if8f43676eb316925(l, lid0, splat(u32::MAX), t233, t230[j]);
						t231[j] = t234;
					}
					t228 = core::mem::transmute::<[u32; 8], R<1>>(t231);
				} else {
					t228 = i1c4b07a04c32ba84(l, lid0, t220, x0b.wrapping_add(40u64 as usize), x0i, x16);
				}
				x18 = t228;
				let t235: R<1> = R([vcgeq_u32(x17[0], x18[0])]);
				let t236: R<1> = R([vandq_u32(t220[0], t235[0])]);
				{
					res = R([vbslq_u32(t236[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t236[0])]);
				}
				let t237: R<1> = R([vandq_u32(t220[0], live[0])]);
				if any(&t237) {
					let t238 = ix_on(t237, t0);
					let t239 = ld_u64(x0b as *const u8, t238, 112);
					let t240: R<2>;
					let t241 = bits(&t237);
					if t241.count_ones() <= 2 {
						let t242 = core::mem::transmute::<R<2>, [u32; 16]>(t239);
						let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
						let mut t244 = [0u32; 16];
						let mut t245 = t241;
						while t245 != 0 {
							let j = t245.trailing_zeros() as usize;
							t245 &= t245 - 1;
							let t246: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t247 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t242[8 + j] as u64) << 32 | t242[j] as u64) as usize as *const u8, t246, t243[j]);
							let t248: u64 = t247 as usize as u64;
							t244[j] = t248 as u32;
							t244[8 + j] = (t248 >> 32) as u32;
						}
						t240 = core::mem::transmute::<[u32; 16], R<2>>(t244);
					} else {
						t240 = i709d5d1cd5cf0c18(l, lid0, t237, t239, x0b.wrapping_add(40u64 as usize), x0i, x16);
					}
					x19 = t240;
					let t249 = addrs_w(x19, t237);
					x20 = x17;
					let mut t250 = t237;
					loop {
						let t251: R<1> = R([vcltq_u32(x20[0], x18[0])]);
						t250 = R([vandq_u32(t250[0], t251[0])]);
						if !any(&t250) { break; }
						let mut t252 = Z1;
						let t253 = ix_on(t250, t0);
						let t254 = ld_u64(x0b as *const u8, t253, 112);
						let t255: R<2>;
						let t256 = bits(&t250);
						if t256.count_ones() <= 2 {
							let t257 = core::mem::transmute::<R<2>, [u32; 16]>(t254);
							let mut t258 = [0u32; 16];
							let mut t259 = t256;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t257[8 + j] as u64) << 32 | t257[j] as u64) as usize as *const u8);
								let t261: u64 = t260 as usize as u64;
								t258[j] = t261 as u32;
								t258[8 + j] = (t261 >> 32) as u32;
							}
							t255 = core::mem::transmute::<[u32; 16], R<2>>(t258);
						} else {
							t255 = i69fd804c4ed87f4a(l, lid0, t250, t254);
						}
						i7055dc65d8783df3(l, lid0, t250, t255, 1u32);
						let t262 = i4ad2544e10771d8b(l, lid0, t250, x0b, x0i, x1, x19, x20);
						let t263: R<1> = R([vmvnq_u32(t262[0])]);
						let t264: R<1> = R([vandq_u32(t250[0], t263[0])]);
						if any(&t264) {
							t252 = R([vorrq_u32(t252[0], t264[0])]);
						}
						let t265: R<1> = R([vbicq_u32(vandq_u32(t250[0], live[0]), t252[0])]);
						if any(&t265) {
							let t266: R<1>;
							let t267 = bits(&t265);
							if t267.count_ones() <= 2 {
								let t268 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
								let t269 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let mut t270 = [0u32; 8];
								let mut t271 = t267;
								while t271 != 0 {
									let j = t271.trailing_zeros() as usize;
									t271 &= t271 - 1;
									let t272 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t268[8 + j] as u64) << 32 | t268[j] as u64) as usize as *const u8, t269[j]);
									t270[j] = t272 as u32;
								}
								t266 = core::mem::transmute::<[u32; 8], R<1>>(t270);
							} else {
								t266 = i1c16358baa90b734(l, lid0, t265, x19, x20);
							}
							let t273: R<1>;
							let t274 = bits(&t265);
							if t274.count_ones() <= 2 {
								let t275 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
								let t276 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
								let t277 = core::mem::transmute::<R<1>, [u32; 8]>(t266);
								let t278 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
								let t279 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
								let t280 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
								let mut t281 = [0u32; 8];
								let mut t282 = t274;
								while t282 != 0 {
									let j = t282.trailing_zeros() as usize;
									t282 &= t282 - 1;
									let t283 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t275[j], t276[j], t277[j] as i32, ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], t280[j]);
									t281[j] = t283;
								}
								t273 = core::mem::transmute::<[u32; 8], R<1>>(t281);
							} else {
								t273 = i3d5f78fb95b91f37(l, lid0, t265, x0b, x0i, x1, x20, t266, x3, x4, x6);
							}
							x6 = R([vbslq_u32(t265[0], t273[0], x6[0])]);
							if x2 {
								res = R([vbslq_u32(t265[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t265[0])]);
							}
						}
						let t284: R<1> = R([vandq_u32(t250[0], live[0])]);
						let t285 = x20;
						x20 = R([vsubq_u32(x20[0], t284[0])]);
						t250 = R([vandq_u32(t250[0], live[0])]);
					}
					let t286: R<1> = R([vandq_u32(t237[0], live[0])]);
					if any(&t286) {
						res = R([vbslq_u32(t286[0], x6[0], res[0])]);
						live = R([vbicq_u32(live[0], t286[0])]);
					}
				}
			}
			if any(&live) {
				let t287: R<1>;
				let t288 = bits(&live);
				if t288.count_ones() <= 2 {
					let mut t289 = [0u32; 8];
					let mut t290 = t288;
					while t290 != 0 {
						let j = t290.trailing_zeros() as usize;
						t290 &= t290 - 1;
						let t291: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
						let t292 = ic95fc8ed205069ce(l, lid0, splat(u32::MAX), t291);
						t289[j] = if t292 { u32::MAX } else { 0 };
					}
					t287 = core::mem::transmute::<[u32; 8], R<1>>(t289);
				} else {
					t287 = i1a5f7af55f8b9e8e(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t293: R<1> = R([vmvnq_u32(t287[0])]);
				let t294: R<1> = R([vandq_u32(live[0], t293[0])]);
				{
					res = R([vbslq_u32(t294[0], t6[0], res[0])]);
					live = R([vbicq_u32(live[0], t294[0])]);
				}
				if any(&live) {
					let t295 = ix_on(live, t0);
					let t296 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t295, 112);
					let t297: R<1>;
					let t298 = bits(&live);
					if t298.count_ones() <= 2 {
						let t299 = core::mem::transmute::<R<2>, [u32; 16]>(t296);
						let t300 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t301 = [0u32; 8];
						let mut t302 = t298;
						while t302 != 0 {
							let j = t302.trailing_zeros() as usize;
							t302 &= t302 - 1;
							let t303 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t299[8 + j] as u64) << 32 | t299[j] as u64) as usize as *const u8, t300[j], 2u32);
							t301[j] = t303;
						}
						t297 = core::mem::transmute::<[u32; 8], R<1>>(t301);
					} else {
						t297 = i5fc9e3d704c246fd(l, lid0, live, t296, x5, 2u32);
					}
					x21 = R([vbslq_u32(live[0], t297[0], x21[0])]);
					let t304 = ix_on(live, t0);
					let t305 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t304, 112);
					let t306: R<1>;
					let t307 = bits(&live);
					if t307.count_ones() <= 2 {
						let t308 = core::mem::transmute::<R<2>, [u32; 16]>(t305);
						let t309 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
						let mut t310 = [0u32; 8];
						let mut t311 = t307;
						while t311 != 0 {
							let j = t311.trailing_zeros() as usize;
							t311 &= t311 - 1;
							let t312 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t308[8 + j] as u64) << 32 | t308[j] as u64) as usize as *const u8, t309[j], 3u32);
							t310[j] = t312;
						}
						t306 = core::mem::transmute::<[u32; 8], R<1>>(t310);
					} else {
						t306 = i5fc9e3d704c246fd(l, lid0, live, t305, x5, 3u32);
					}
					x22 = t306;
					let t313 = ix_on(live, t0);
					let t314 = ld_u64(x0b as *const u8, t313, 112);
					let t315: R<1>;
					let t316 = bits(&live);
					if t316.count_ones() <= 2 {
						let t317 = core::mem::transmute::<R<2>, [u32; 16]>(t314);
						let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
						let mut t319 = [0u32; 8];
						let mut t320 = t316;
						while t320 != 0 {
							let j = t320.trailing_zeros() as usize;
							t320 &= t320 - 1;
							let t321 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t317[8 + j] as u64) << 32 | t317[j] as u64) as usize as *const u8, t318[j]);
							t319[j] = vgetq_lane_u32::<0>(t321[0]);
						}
						t315 = core::mem::transmute::<[u32; 8], R<1>>(t319);
					} else {
						t315 = ia931b8b27c609d86(l, lid0, live, t314, x21);
					}
					x23 = t315;
					let t322 = ix_on(live, t0);
					let t323 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t322, 112);
					let t324: R<1>;
					let t325 = bits(&live);
					if t325.count_ones() <= 2 {
						let t326 = core::mem::transmute::<R<2>, [u32; 16]>(t323);
						let t327 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t328 = [0u32; 8];
						let mut t329 = t325;
						while t329 != 0 {
							let j = t329.trailing_zeros() as usize;
							t329 &= t329 - 1;
							let t330 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t326[8 + j] as u64) << 32 | t326[j] as u64) as usize as *const u8, t327[j]);
							t328[j] = if t330 { u32::MAX } else { 0 };
						}
						t324 = core::mem::transmute::<[u32; 8], R<1>>(t328);
					} else {
						t324 = i9b718872bf565273(l, lid0, live, t323, x1);
					}
					let mut t331 = Z1;
					let t332: R<1> = R([vandq_u32(live[0], t324[0])]);
					let t333: R<1> = R([vbicq_u32(live[0], t324[0])]);
					{
						let t334 = splat((-1i32) as u32);
						t331 = R([vbslq_u32(t332[0], t334[0], t331[0])]);
					}
					{
						let t335 = splat(1i32 as u32);
						t331 = R([vbslq_u32(t333[0], t335[0], t331[0])]);
					}
					x24 = t331;
					let t336: R<1>;
					let t337 = bits(&live);
					if t337.count_ones() <= 2 {
						let mut t338 = [0u32; 8];
						let mut t339 = t337;
						while t339 != 0 {
							let j = t339.trailing_zeros() as usize;
							t339 &= t339 - 1;
							let t340 = i2f3ce20c262c4bff(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)));
							t338[j] = vgetq_lane_u32::<0>(t340[0]);
						}
						t336 = core::mem::transmute::<[u32; 8], R<1>>(t338);
					} else {
						t336 = i17a7c3cc3c4977be(l, lid0, live, x0b, x0i);
					}
					x25 = R([vbslq_u32(live[0], t336[0], x25[0])]);
					let t341: R<1>;
					let t342 = bits(&live);
					if t342.count_ones() <= 2 {
						let t343 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t344 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t345 = [0u32; 8];
						let mut t346 = t342;
						while t346 != 0 {
							let j = t346.trailing_zeros() as usize;
							t346 &= t346 - 1;
							let t347: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t348 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t347, t343[j] as i32, t344[j] != 0);
							t345[j] = if t348 { u32::MAX } else { 0 };
						}
						t341 = core::mem::transmute::<[u32; 8], R<1>>(t345);
					} else {
						t341 = i0d3979b85dfbf37b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x24, x25);
					}
					x26 = t341;
					let t349: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
					let t350: R<1>;
					let t351 = bits(&live);
					if t351.count_ones() <= 2 {
						let t352 = core::mem::transmute::<R<1>, [u32; 8]>(t349);
						let t353 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
						let mut t354 = [0u32; 8];
						let mut t355 = t351;
						while t355 != 0 {
							let j = t355.trailing_zeros() as usize;
							t355 &= t355 - 1;
							let t356: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
							let t357 = i41f8e7476d06a35e(l, lid0, splat(u32::MAX), t356, t352[j] as i32, t353[j] != 0);
							t354[j] = if t357 { u32::MAX } else { 0 };
						}
						t350 = core::mem::transmute::<[u32; 8], R<1>>(t354);
					} else {
						t350 = i0d3979b85dfbf37b(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t349, x25);
					}
					x27 = t350;
					let t358: R<1> = R([vceqq_u32(x22[0], t7[0])]);
					let t359: R<1> = R([vandq_u32(live[0], t358[0])]);
					if any(&t359) {
						let t360: R<1> = R([vceqq_u32(x21[0], t7[0])]);
						let t361: R<1> = R([vmvnq_u32(x27[0])]);
						let t362: R<1> = R([vorrq_u32(t360[0], t361[0])]);
						let t363: R<1> = R([vandq_u32(t359[0], t362[0])]);
						{
							res = R([vbslq_u32(t363[0], t6[0], res[0])]);
							live = R([vbicq_u32(live[0], t363[0])]);
						}
						let t364: R<1> = R([vandq_u32(t359[0], live[0])]);
						if any(&t364) {
							let t365 = ix_on(t364, t0);
							let t366 = ld_u64(x0b as *const u8, t365, 112);
							let t367 = i834f346c3d6670a6(l, lid0, t364, t366, x21);
							x29 = i740320eb72c95b90(l, lid0, t364, t367.as_ptr() as *const u8, 0u32);
							let mut t368 = t364;
							loop {
								let t369: R<1> = R([vcneq_u32(x29[0], t7[0])]);
								t368 = R([vandq_u32(t368[0], t369[0])]);
								if !any(&t368) { break; }
								let mut t370 = Z1;
								let t371 = id5055d37a0e0748f(l, lid0, t368, x0b, x0i, x1, x5, x21, x29);
								let t372: R<1> = R([vmvnq_u32(t371[0])]);
								let t373: R<1> = R([vbicq_u32(t368[0], t372[0])]);
								let mut t374: R<1> = t372;
								if any(&t373) {
									let t375 = ibcac9405efda14ee(l, lid0, t373, x0b, x0i, x1, x5, x29, -1i32);
									let t376: R<1> = R([vmvnq_u32(t375[0])]);
									t374 = R([vbslq_u32(t373[0], t376[0], t374[0])]);
								}
								let t377: R<1> = R([vandq_u32(t368[0], t374[0])]);
								if any(&t377) {
									t370 = R([vorrq_u32(t370[0], t377[0])]);
								}
								let t378: R<1> = R([vbicq_u32(vandq_u32(t368[0], live[0]), t370[0])]);
								if any(&t378) {
									let t379: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
									let t380: R<1>;
									let t381 = bits(&t378);
									if t381.count_ones() <= 2 {
										let t382 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
										let t383 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
										let t384 = core::mem::transmute::<R<1>, [u32; 8]>(t379);
										let t385 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
										let t386 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t387 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
										let mut t388 = [0u32; 8];
										let mut t389 = t381;
										while t389 != 0 {
											let j = t389.trailing_zeros() as usize;
											t389 &= t389 - 1;
											let t390 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t382[j], t383[j], t384[j] as i32, ((t385[8 + j] as u64) << 32 | t385[j] as u64) as usize as *const u8, t386[j], t387[j]);
											t388[j] = t390;
										}
										t380 = core::mem::transmute::<[u32; 8], R<1>>(t388);
									} else {
										t380 = i3d5f78fb95b91f37(l, lid0, t378, x0b, x0i, x1, x29, t379, x3, x4, x6);
									}
									x6 = R([vbslq_u32(t378[0], t380[0], x6[0])]);
									if x2 {
										res = R([vbslq_u32(t378[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t378[0])]);
									}
								}
								let t391: R<1> = R([vandq_u32(t368[0], live[0])]);
								let t392 = i740320eb72c95b90(l, lid0, t391, t367.as_ptr() as *const u8, 0u32);
								x29 = R([vbslq_u32(t391[0], t392[0], x29[0])]);
								t368 = R([vandq_u32(t368[0], live[0])]);
							}
							let t393: R<1> = R([vandq_u32(t364[0], live[0])]);
							if any(&t393) {
								res = R([vbslq_u32(t393[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t393[0])]);
							}
						}
					}
					if any(&live) {
						let t394 = ix_on(live, t0);
						let t395 = ld_u64(x0b as *const u8, t394, 112);
						let t396: R<2>;
						let t397 = bits(&live);
						if t397.count_ones() <= 2 {
							let t398 = core::mem::transmute::<R<2>, [u32; 16]>(t395);
							let mut t399 = [0u32; 16];
							let mut t400 = t397;
							while t400 != 0 {
								let j = t400.trailing_zeros() as usize;
								t400 &= t400 - 1;
								let t401 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), ((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8);
								let t402: u64 = t401 as usize as u64;
								t399[j] = t402 as u32;
								t399[8 + j] = (t402 >> 32) as u32;
							}
							t396 = core::mem::transmute::<[u32; 16], R<2>>(t399);
						} else {
							t396 = i69fd804c4ed87f4a(l, lid0, live, t395);
						}
						x30 = t396;
						let t403 = addrs_w(x30, live);
						x31 = R([vbslq_u32(live[0], x23[0], x31[0])]);
						let mut t404 = Z1;
						let t405: R<1> = R([vandq_u32(live[0], x26[0])]);
						let t406: R<1> = R([vbicq_u32(live[0], x26[0])]);
						if any(&t405) {
							let t407 = ix_on(t405, t0);
							let t408 = ld_u64(x0b as *const u8, t407, 112);
							let t409: R<1>;
							let t410 = bits(&t405);
							if t410.count_ones() <= 2 {
								let t411 = core::mem::transmute::<R<2>, [u32; 16]>(t408);
								let t412 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
								let mut t413 = [0u32; 8];
								let mut t414 = t410;
								while t414 != 0 {
									let j = t414.trailing_zeros() as usize;
									t414 &= t414 - 1;
									let t415 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j]);
									t413[j] = vgetq_lane_u32::<0>(t415[0]);
								}
								t409 = core::mem::transmute::<[u32; 8], R<1>>(t413);
							} else {
								t409 = ia931b8b27c609d86(l, lid0, t405, t408, x22);
							}
							t404 = R([vbslq_u32(t405[0], t409[0], t404[0])]);
						}
						{
							t404 = R([vbslq_u32(t406[0], x23[0], t404[0])]);
						}
						x32 = R([vbslq_u32(live[0], t404[0], x32[0])]);
						let mut t416 = live;
						loop {
							let t417: R<1> = R([vcltq_u32(x31[0], x32[0])]);
							t416 = R([vandq_u32(t416[0], t417[0])]);
							if !any(&t416) { break; }
							let mut t418 = Z1;
							i7055dc65d8783df3(l, lid0, t416, x30, 1u32);
							let t419 = ix_on(t416, t0);
							let t420 = ld_u64(x0b as *const u8, t419, 112);
							let t421 = idef096152e91649b(l, lid0, t416, t420, x22, x31);
							let t422: R<1> = R([vmvnq_u32(t421[0])]);
							let t423: R<1> = R([vbicq_u32(t416[0], t422[0])]);
							let mut t424: R<1> = t422;
							if any(&t423) {
								let t425 = id5055d37a0e0748f(l, lid0, t423, x0b, x0i, x1, x5, x22, x31);
								let t426: R<1> = R([vmvnq_u32(t425[0])]);
								t424 = R([vbslq_u32(t423[0], t426[0], t424[0])]);
							}
							let t427: R<1> = R([vbicq_u32(t416[0], t424[0])]);
							let mut t428: R<1> = t424;
							if any(&t427) {
								let t429 = ibcac9405efda14ee(l, lid0, t427, x0b, x0i, x1, x5, x31, 1i32);
								let t430: R<1> = R([vmvnq_u32(t429[0])]);
								t428 = R([vbslq_u32(t427[0], t430[0], t428[0])]);
							}
							let t431: R<1> = R([vandq_u32(t416[0], t428[0])]);
							if any(&t431) {
								t418 = R([vorrq_u32(t418[0], t431[0])]);
							}
							let t432: R<1> = R([vbicq_u32(vandq_u32(t416[0], live[0]), t418[0])]);
							if any(&t432) {
								let t433: R<1>;
								let t434 = bits(&t432);
								if t434.count_ones() <= 2 {
									let t435 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
									let t436 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
									let t437 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t438 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
									let t439 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t440 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
									let mut t441 = [0u32; 8];
									let mut t442 = t434;
									while t442 != 0 {
										let j = t442.trailing_zeros() as usize;
										t442 &= t442 - 1;
										let t443 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t435[j], t436[j], t437[j] as i32, ((t438[8 + j] as u64) << 32 | t438[j] as u64) as usize as *const u8, t439[j], t440[j]);
										t441[j] = t443;
									}
									t433 = core::mem::transmute::<[u32; 8], R<1>>(t441);
								} else {
									t433 = i3d5f78fb95b91f37(l, lid0, t432, x0b, x0i, x1, x31, x24, x3, x4, x6);
								}
								x6 = R([vbslq_u32(t432[0], t433[0], x6[0])]);
								if x2 {
									res = R([vbslq_u32(t432[0], x6[0], res[0])]);
									live = R([vbicq_u32(live[0], t432[0])]);
								}
							}
							let t444: R<1> = R([vandq_u32(t416[0], live[0])]);
							let t445 = x31;
							x31 = R([vsubq_u32(x31[0], t444[0])]);
							t416 = R([vandq_u32(t416[0], live[0])]);
						}
						if any(&live) {
							let t446: R<1> = R([vceqq_u32(x21[0], t7[0])]);
							let t447: R<1> = R([vmvnq_u32(x27[0])]);
							let t448: R<1> = R([vorrq_u32(t446[0], t447[0])]);
							let t449: R<1> = R([vandq_u32(live[0], t448[0])]);
							{
								res = R([vbslq_u32(t449[0], x6[0], res[0])]);
								live = R([vbicq_u32(live[0], t449[0])]);
							}
							if any(&live) {
								x33 = R([vbslq_u32(live[0], x22[0], x33[0])]);
								let mut t450 = live;
								loop {
									let t451: R<1> = R([vcneq_u32(x33[0], t7[0])]);
									let t452: R<1> = R([vcneq_u32(x33[0], x21[0])]);
									let t453: R<1> = R([vandq_u32(t451[0], t452[0])]);
									t450 = R([vandq_u32(t450[0], t453[0])]);
									if !any(&t450) { break; }
									let t454 = ix_on(t450, t0);
									let t455 = ld_u64(x0b as *const u8, t454, 112);
									let t456 = i8606449c724b172b(l, lid0, t450, t455, x33);
									let t457 = iota(0u32);
									let t458 = ix_on(t450, t457);
									let t459 = ld_u32((t456.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t458, 80);
									x33 = R([vbslq_u32(t450[0], t459[0], x33[0])]);
								}
								let t460: R<1> = R([vceqq_u32(x33[0], x21[0])]);
								let t461: R<1> = R([vandq_u32(live[0], t460[0])]);
								if any(&t461) {
									x33 = x22;
									let mut t462 = t461;
									loop {
										let t463: R<1> = R([vcneq_u32(x33[0], x21[0])]);
										t462 = R([vandq_u32(t462[0], t463[0])]);
										if !any(&t462) { break; }
										let mut t464 = Z1;
										let t465 = ix_on(t462, t0);
										let t466 = ld_u64(x0b as *const u8, t465, 112);
										let t467 = i8606449c724b172b(l, lid0, t462, t466, x33);
										x35 = 0u32;
										let t468: R<1>;
										let t469 = bits(&t462);
										if t469.count_ones() <= 2 {
											let mut t470 = [0u32; 8];
											let mut t471 = t469;
											while t471 != 0 {
												let j = t471.trailing_zeros() as usize;
												t471 &= t471 - 1;
												let t472: *const u8 = ((t467.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
												let t473 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t472);
												t470[j] = t473;
											}
											t468 = core::mem::transmute::<[u32; 8], R<1>>(t470);
										} else {
											t468 = i54e2521cc0e44927(l, lid0, t462, t467.as_ptr() as *const u8, 0u32);
										}
										x36 = t468;
										let mut t474 = t462;
										loop {
											let t475 = splat(x35);
											let t476: R<1> = R([vcltq_u32(t475[0], x36[0])]);
											t474 = R([vandq_u32(t474[0], t476[0])]);
											if !any(&t474) { break; }
											let mut t477 = Z1;
											i7055dc65d8783df3(l, lid0, t474, x30, 1u32);
											let t478 = ix_on(t474, t0);
											let t479 = ld_u64(x0b as *const u8, t478, 112);
											let t480 = splat(x35);
											x37 = i2c9da2e86d51bc89(l, lid0, t474, t479, t467.as_ptr() as *const u8, 0u32, t480);
											let t481: R<1> = R([vceqq_u32(x37[0], t7[0])]);
											let t482: R<1> = R([vcgeq_u32(x37[0], x23[0])]);
											let t483: R<1> = R([vorrq_u32(t481[0], t482[0])]);
											let t484: R<1> = R([vbicq_u32(t474[0], t483[0])]);
											let mut t485: R<1> = t483;
											if any(&t484) {
												let t486 = ix_on(t484, t0);
												let t487 = ld_u64(x0b as *const u8, t486, 112);
												let t488 = iota(0u32);
												let t489 = ix_on(t484, t488);
												let t490 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t489, 80);
												let t491 = idef096152e91649b(l, lid0, t484, t487, t490, x37);
												let t492: R<1> = R([vmvnq_u32(t491[0])]);
												t485 = R([vbslq_u32(t484[0], t492[0], t485[0])]);
											}
											let t493: R<1> = R([vbicq_u32(t474[0], t485[0])]);
											let mut t494: R<1> = t485;
											if any(&t493) {
												let t495 = id5055d37a0e0748f(l, lid0, t493, x0b, x0i, x1, x5, x21, x37);
												let t496: R<1> = R([vmvnq_u32(t495[0])]);
												t494 = R([vbslq_u32(t493[0], t496[0], t494[0])]);
											}
											let t497: R<1> = R([vbicq_u32(t474[0], t494[0])]);
											let mut t498: R<1> = t494;
											if any(&t497) {
												let t499 = ibcac9405efda14ee(l, lid0, t497, x0b, x0i, x1, x5, x37, -1i32);
												let t500: R<1> = R([vmvnq_u32(t499[0])]);
												t498 = R([vbslq_u32(t497[0], t500[0], t498[0])]);
											}
											let t501: R<1> = R([vandq_u32(t474[0], t498[0])]);
											if any(&t501) {
												t477 = R([vorrq_u32(t477[0], t501[0])]);
											}
											let t502: R<1> = R([vbicq_u32(vandq_u32(t474[0], live[0]), t477[0])]);
											if any(&t502) {
												let t503: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
												let t504: R<1>;
												let t505 = bits(&t502);
												if t505.count_ones() <= 2 {
													let t506 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
													let t507 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
													let t508 = core::mem::transmute::<R<1>, [u32; 8]>(t503);
													let t509 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
													let t510 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t511 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let mut t512 = [0u32; 8];
													let mut t513 = t505;
													while t513 != 0 {
														let j = t513.trailing_zeros() as usize;
														t513 &= t513 - 1;
														let t514 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t506[j], t507[j], t508[j] as i32, ((t509[8 + j] as u64) << 32 | t509[j] as u64) as usize as *const u8, t510[j], t511[j]);
														t512[j] = t514;
													}
													t504 = core::mem::transmute::<[u32; 8], R<1>>(t512);
												} else {
													t504 = i3d5f78fb95b91f37(l, lid0, t502, x0b, x0i, x1, x37, t503, x3, x4, x6);
												}
												x6 = R([vbslq_u32(t502[0], t504[0], x6[0])]);
												if x2 {
													res = R([vbslq_u32(t502[0], x6[0], res[0])]);
													live = R([vbicq_u32(live[0], t502[0])]);
												}
											}
											let t515: R<1> = R([vandq_u32(t474[0], live[0])]);
											let t516 = x35;
											x35 = x35.wrapping_add(1u32);
											t474 = R([vandq_u32(t474[0], live[0])]);
										}
										let t517: R<1> = R([vbicq_u32(vandq_u32(t462[0], live[0]), t464[0])]);
										if any(&t517) {
											let t518 = iota(0u32);
											let t519 = ix_on(t517, t518);
											let t520 = ld_u32((t467.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t519, 80);
											x33 = R([vbslq_u32(t517[0], t520[0], x33[0])]);
										}
										let t521: R<1> = R([vandq_u32(t462[0], live[0])]);
										t462 = R([vandq_u32(t462[0], live[0])]);
									}
									let t522: R<1> = R([vandq_u32(t461[0], live[0])]);
									if any(&t522) {
										res = R([vbslq_u32(t522[0], x6[0], res[0])]);
										live = R([vbicq_u32(live[0], t522[0])]);
									}
								}
								if any(&live) {
									x38 = 0u32;
									let mut t523 = live;
									loop {
										let t524 = splat(x38);
										let t525: R<1> = R([vcltq_u32(t524[0], x23[0])]);
										t523 = R([vandq_u32(t523[0], t525[0])]);
										if !any(&t523) { break; }
										let mut t526 = Z1;
										i7055dc65d8783df3(l, lid0, t523, x30, 1u32);
										let t527 = ix_on(t523, t0);
										let t528 = ld_u64(x0b as *const u8, t527, 112);
										let t529 = splat(x38);
										let t530 = idef096152e91649b(l, lid0, t523, t528, x21, t529);
										let t531: R<1> = R([vmvnq_u32(t530[0])]);
										let t532: R<1> = R([vbicq_u32(t523[0], t531[0])]);
										let mut t533: R<1> = t531;
										if any(&t532) {
											let t534 = ix_on(t532, t0);
											let t535 = ld_u64(x0b as *const u8, t534, 112);
											let t536 = splat(x38);
											let t537 = idef096152e91649b(l, lid0, t532, t535, x22, t536);
											t533 = R([vbslq_u32(t532[0], t537[0], t533[0])]);
										}
										let t538: R<1> = R([vbicq_u32(t523[0], t533[0])]);
										let mut t539: R<1> = t533;
										if any(&t538) {
											let t540 = splat(x38);
											let t541 = id5055d37a0e0748f(l, lid0, t538, x0b, x0i, x1, x5, x21, t540);
											let t542: R<1> = R([vmvnq_u32(t541[0])]);
											t539 = R([vbslq_u32(t538[0], t542[0], t539[0])]);
										}
										let t543: R<1> = R([vbicq_u32(t523[0], t539[0])]);
										let mut t544: R<1> = t539;
										if any(&t543) {
											let t545 = splat(x38);
											let t546 = ibcac9405efda14ee(l, lid0, t543, x0b, x0i, x1, x5, t545, -1i32);
											let t547: R<1> = R([vmvnq_u32(t546[0])]);
											t544 = R([vbslq_u32(t543[0], t547[0], t544[0])]);
										}
										let t548: R<1> = R([vandq_u32(t523[0], t544[0])]);
										if any(&t548) {
											t526 = R([vorrq_u32(t526[0], t548[0])]);
										}
										let t549: R<1> = R([vbicq_u32(vandq_u32(t523[0], live[0]), t526[0])]);
										if any(&t549) {
											let t550: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x24[0])))]);
											let t551: R<1>;
											let t552 = bits(&t549);
											if t552.count_ones() <= 2 {
												let t553 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
												let t554 = core::mem::transmute::<R<1>, [u32; 8]>(t550);
												let t555 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
												let t556 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
												let t557 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
												let mut t558 = [0u32; 8];
												let mut t559 = t552;
												while t559 != 0 {
													let j = t559.trailing_zeros() as usize;
													t559 &= t559 - 1;
													let t560 = i4fe33aa207b2ca18(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t553[j], x38, t554[j] as i32, ((t555[8 + j] as u64) << 32 | t555[j] as u64) as usize as *const u8, t556[j], t557[j]);
													t558[j] = t560;
												}
												t551 = core::mem::transmute::<[u32; 8], R<1>>(t558);
											} else {
												let t561 = splat(x38);
												t551 = i3d5f78fb95b91f37(l, lid0, t549, x0b, x0i, x1, t561, t550, x3, x4, x6);
											}
											x6 = R([vbslq_u32(t549[0], t551[0], x6[0])]);
											if x2 {
												res = R([vbslq_u32(t549[0], x6[0], res[0])]);
												live = R([vbicq_u32(live[0], t549[0])]);
											}
										}
										let t562: R<1> = R([vandq_u32(t523[0], live[0])]);
										let t563 = x38;
										x38 = x38.wrapping_add(1u32);
										t523 = R([vandq_u32(t523[0], live[0])]);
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

/// `wave_gate_pick_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ddaa22e51d8ed7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i2f8c22e78badfcdb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2f8c22e78badfcdb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `chains_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e2258eb03ac7421(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 11u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i8a1363d6eef2c7ca(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `seq_val`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e3314e1ee4283be(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id160957a9f8a9113(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13: R<1> = R([vcgeq_u32(t11[0], t12[0])]);
		let t14 = ib7b1bb85d32fbcad(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t9);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefb0112ff9c6b25b(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			t15 = ie95de5869cc4d87b(l, lid0, t6, t9, x3, t14);
		}
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t15[r], t5[r])));
	}
	{
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], x3[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `plan_lines_fold_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e3ffe6bee5b4522(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `one_chunk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8c38cba9212e07(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	loop {
		let t0: u32;
		if ((x0) > (1u32)) {
			t0 = x0;
		} else {
			t0 = 1u32;
		}
		if !(1u32.wrapping_shl(x1 as u32) < t0) { break; }
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t2: u32;
	if (((x1).wrapping_add(2u32)) > (4u32)) {
		t2 = x1.wrapping_add(2u32);
	} else {
		t2 = 4u32;
	}
	res = t2;
	return res;
}

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eed04bc3e56aedf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = ic9c37b461257cb30(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = iba4b1aab4d86ce52(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = ic9c37b461257cb30(l, lid0, live, x0, 0u32);
	x4 = iba4b1aab4d86ce52(l, lid0, live, t0, x1);
	x5 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i69b7e33750a67faf(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `sk_sign`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ef947b75eb11bf3(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i32 {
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

/// `ic_data`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f64ced9b7cb9384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ff7f83863c5fd9d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i5a8e63d4f8652547(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `wv_xown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia001bf38c3ff5d70(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 112);
		let t12: R<1>;
		let t13 = bits(&t8);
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
			t12 = i4e7f85ed6c92bde8(l, lid0, t8, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		t9 = R([vbslq_u32(t8[0], t20[0], t9[0])]);
	}
	let t21: R<1> = R([vbicq_u32(live[0], t9[0])]);
	let mut t22: R<1> = t9;
	if any(&t21) {
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t23, 112);
		let t25: R<1>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t32 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t31, t28[j]);
				t29[j] = t32;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
		} else {
			t25 = i293d7a00d2d7d386(l, lid0, t21, t24, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		let t33: R<1> = R([vcneq_u32(t25[0], t6[0])]);
		t22 = R([vbslq_u32(t21[0], t33[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `sk_group_steps`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia01531419c4b9ef8(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<1>, x5: u32, x6: u32, arg8: *const u8) -> R<1> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z1; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = Z1;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let mut t6: R<1>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z1;
				let t11 = words1(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x11 = t4;
		let t12: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vmvnq_u32(t12[0])]);
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = R([vbslq_u32(t12[0], t15[0], t13[0])]);
		}
		{
			t13 = R([vbslq_u32(t14[0], t0[0], t13[0])]);
		}
		let t16 = i3623d47dbc186c85(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18: R<1> = R([vcneq_u32(x12_0[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vmvnq_u32(t18[0])]);
		{
			let t21 = splat(1u32);
			let t22: R<1> = R([vsubq_u32(x12_0[0], t21[0])]);
			t19 = R([vbslq_u32(t18[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t20[0], x8[0], t19[0])]);
		}
		x13 = t19;
		let t23: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vmvnq_u32(t23[0])]);
		if any(&t23) {
			let t26: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t27: R<1>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = cat_w(lo(t26), Z1);
				t27 = ibbee39a3eaa4acd2(l, lid0, t23, t33);
			}
			let t34: R<1>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ib74f182592f6f703(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = cat_w(lo(x11), Z1);
				t34 = ibbee39a3eaa4acd2(l, lid0, t23, t40);
			}
			let t41: R<1> = R([vaddq_u32(t27[0], t34[0])]);
			t24 = R([vbslq_u32(t23[0], t41[0], t24[0])]);
		}
		{
			t24 = R([vbslq_u32(t25[0], t0[0], t24[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43: R<1> = R([vcneq_u32(x11[0], t0[0])]);
		let t44: R<1> = R([vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[0])]);
		{
			let t45 = splat(x3);
			let t46: R<1> = R([vaddq_u32(t45[0], x4[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x14_0[0])]);
			let t48: R<1> = R([vsubq_u32(t1[0], x13[0])]);
			let t49: R<1>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				let t56 = cat_w(lo(t48), Z1);
				t49 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<1>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = core::mem::transmute::<[u32; 8], R<1>>(t61);
			} else {
				let t64 = cat_w(lo(x11), Z1);
				t57 = iea1ff49f07fdfdc2(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = R([vaddq_u32(x4[0], x14_4[0])]);
		let t65: R<1> = R([vcneq_u32(x12_4[0], t0[0])]);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = R([vsubq_u32(x12_4[0], t66[0])]);
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `wave_seed_seed_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia078b85ac9e58f21(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ida2fd85f5e9bcda1(l, lid0, live, t0, t1, t2, t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia093cc804de6ba16(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 88);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 88);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia09bbbf3a58217a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i19643f5bde274112(l, lid0, live, x0, t1, t2);
	return res;
}

/// `layer_reading`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0ce414eb51cec14(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: &mut [R<2>; 3]) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i70926e701b833e67(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	let mut t2: R<1> = t0;
	if any(&t1) {
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 80);
		let t6 = i85aad59ef921ffa9(l, lid0, t1, t5, x3, x4, &mut (*x2));
		t2 = R([vbslq_u32(t1[0], t6[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `consolidate_encplan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1004dabfceaa1dd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = ie1fec8637276fbaf(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie1fec8637276fbaf(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `plan_order_order_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1208eef4a29f373(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14 = Z1;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		let t11: R<1>;
		if (((arg2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
			let t12: R<1>;
			if (4u32) == 4u32 && ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
				let t13 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
				t12 = R(core::array::from_fn(|r| vld1q_u32((t13 as *const u32).add(8 * r))));
			} else {
				let mut t14 = Z1;
				if ((x10.wrapping_mul(4u32).wrapping_add((336u32).wrapping_add((1704u32).wrapping_mul(x13)))) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
					let t15 = (x12 as *const u8).add((x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13))) as usize) * 1);
					let t16 = (4u32 as usize) * 1;
					t14 = ldj_u32(|j| t15.add(j * t16) as *const u8);
				} else {
					let t17: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32).wrapping_add(336u32.wrapping_add(1704u32.wrapping_mul(x13)))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t18 = ix_on(live, t17);
					t14 = ld_u32(x12 as *const u8, t18, 1);
				}
				t12 = t14;
			}
			t11 = t12;
		} else {
			t11 = t0;
		}
		x14 = t11;
		let t19 = ideb53d7c30006c60(l, lid0, live, arg0, arg2);
		let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d85de60905ebc55(l, lid0, live, t19.as_ptr(), x11, x12, t20, t21, x14, (arg2.wrapping_add(72usize) as *const u64).read_unaligned());
	}
}

/// `wv_flips`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a8af36e2126c72(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: i32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = i9b718872bf565273(l, lid0, live, t2, x1);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 112);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = i5fc9e3d704c246fd(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 112);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t18);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t24);
		} else {
			t20 = i5fc9e3d704c246fd(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i7e99c95e87837a62(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29: R<1> = R([vceqq_u32(t27[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		let mut t31: R<1> = t29;
		if any(&t30) {
			let t32 = i7e99c95e87837a62(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33: R<1> = R([vceqq_u32(t32[0], x3[0])]);
			t31 = R([vbslq_u32(t30[0], t33[0], t31[0])]);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_args`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1d10dbda523ea93(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 31], x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>, x5: &mut R<1>) -> R<1> {
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = splat(0i32 as u32);
	x7 = i667b6e8fc9876fb8(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x7[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let mut t3 = Z1;
		let t4 = i2413832403de62db(l, lid0, t0, &mut (*x0), x7);
		let t5: R<1> = R([vmvnq_u32(t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t3 = R([vorrq_u32(t3[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t3[0])]);
		if any(&t7) {
			let t8 = sx64(x3);
			let t9 = x6;
			x6 = R([vsubq_u32(x6[0], t7[0])]);
			let t10 = sx64(t9);
			let t11 = cat_w(lo(x2), Z1);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = cat_w(lo(x7), Z1);
			id3fd4ead39d0f9ab(l, lid0, t7, x1b, x1i, 2u32, (*x0)[21], t11, t8, t12, t10, t13);
			let mut t14 = t7;
			loop {
				x8 = i55fdb94d6e0ad157(l, lid0, t14, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t15: R<1> = R([vcneq_u32(x8[0], t1[0])]);
				let t16: R<1> = R([vandq_u32(t14[0], t15[0])]);
				{
					res = R([vbslq_u32(t16[0], x8[0], res[0])]);
					live = R([vbicq_u32(live[0], t16[0])]);
				}
				t14 = R([vandq_u32(t14[0], live[0])]);
				if any(&t14) {
					let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t14 = R([vandq_u32(t14[0], t17[0])]);
				}
				if !any(&t14) { break; }
			}
		}
		let t18: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t19 = i3ca9235d3215676e(l, lid0, t18, &mut (*x0), x4, x7);
		x7 = R([vbslq_u32(t18[0], t19[0], x7[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t20 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1f2cc7bc661e21e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `text_ascii`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia20f4848a2810d42(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	x4 = idac1e0f63776b4cc(l, lid0, live, t1, x2);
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

