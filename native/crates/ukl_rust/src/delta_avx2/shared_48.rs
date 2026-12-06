//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d8988cb486d1ec(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x11, mut x13, mut x15, mut x16] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = ieda06b98f7c9ce3e(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6 = splat64(x2 as usize as u64);
		let t7 = splat64(x3 as usize as u64);
		let t8 = splat64(x4 as usize as u64);
		let t9 = iota(x8);
		let t10 = i059a587612f496b9(l, lid0, live, arg0, x1, t6, t7, t8, x6, x7, t9);
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = iae936be207cd9ed6(l, lid0, x1, x7, x8.wrapping_add(j as u32), t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i0fc68c3535e1526c(l, lid0, live, x1, x7, x8, x9);
		}
		let t17: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t17) {
			let t18 = splat(3u32);
			let t19: R<1> = R([vceqq_u32(x11[0], t18[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vceqq_u32(x11[0], t20[0])]);
			let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t17[0], t22[0])]);
			{
				let t24 = splat(1u32);
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			let t25: R<1> = R([vandq_u32(t17[0], live[0])]);
			if any(&t25) {
				let t26 = splat(1u32);
				let t27: R<1> = R([vcneq_u32(x11[0], t26[0])]);
				let t28 = splat(2u32);
				let t29: R<1> = R([vcneq_u32(x11[0], t28[0])]);
				let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
				let t31: R<1> = R([vandq_u32(t25[0], t30[0])]);
				if any(&t31) {
					let t32 = splat64(0u64);
					let t33 = Z1;
					let t34 = ieda06b98f7c9ce3e(l, lid0, t31, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t32, t33);
					res = R([vbslq_u32(t31[0], t34[0], res[0])]);
					live = R([vbicq_u32(live[0], t31[0])]);
				}
				let t35: R<1> = R([vandq_u32(t25[0], live[0])]);
				if any(&t35) {
					let t36: R<1>;
					let t37 = bits(&t35);
					if t37.count_ones() <= 2 {
						let mut t38 = [0u32; 8];
						let mut t39 = t37;
						while t39 != 0 {
							let j = t39.trailing_zeros() as usize;
							t39 &= t39 - 1;
							let t40 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t38[j] = t40;
						}
						t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
					} else {
						let t41 = splat64(x7 as usize as u64);
						t36 = i5eb6b67aede8ef98(l, lid0, t35, t41, t9, t26);
					}
					let t42 = ix_on(t35, t36);
					x13 = ld_u32(x7 as *const u8, t42, 1);
					let t43 = splat64(arg0 as usize as u64);
					let t44 = splat64(x2 as usize as u64);
					let t45 = splat64(x3 as usize as u64);
					let t46 = splat64(a0 as usize as u64);
					let t47 = i3a93a59dfc129fa1(l, lid0, t35, t43, t44, x13, t45, t46);
					let t48: R<2>;
					let t49 = bits(&t35);
					if t49.count_ones() <= 2 {
						let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
						let mut t51 = [0u32; 16];
						let mut t52 = t49;
						while t52 != 0 {
							let j = t52.trailing_zeros() as usize;
							t52 &= t52 - 1;
							let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
							let t54: u64 = t53 as u64;
							t51[j] = t54 as u32;
							t51[8 + j] = (t54 >> 32) as u32;
						}
						t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
					} else {
						let t55 = splat64(x2 as usize as u64);
						t48 = i075147a08bfd61a8(l, lid0, t35, t55, x13);
					}
					let t56 = iota(0u32);
					let t57: R<1> = R([vmulq_u32(t56[0], vdupq_n_u32(176))]);
					let t58: R<1> = R([vmulhiq_u32(t56[0], vdupq_n_u32(176))]);
					let t59 = cat_w(lo(t57), lo(t58));
					let t60 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t59;
					let t61 = cat_w(lo(t60), hi(t60));
					let t62 = i3d0908fef8ae726e(l, lid0, t35, t10.as_ptr() as *const u8, 0u32, t61, t48, x9);
					res = R([vbslq_u32(t35[0], t62[0], res[0])]);
					live = R([vbicq_u32(live[0], t35[0])]);
				}
			}
		}
		if any(&live) {
			let t63 = splat(1u32);
			let t64: R<1> = R([vceqq_u32(x11[0], t63[0])]);
			let t65: R<1> = R([vandq_u32(live[0], t64[0])]);
			if any(&t65) {
				let t66 = ib699f89960e8a512(l, lid0, t65, t10.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t65[0], t66[0], res[0])]);
				live = R([vbicq_u32(live[0], t65[0])]);
			}
			if any(&live) {
				let t67 = splat(2u32);
				let t68: R<1> = R([vceqq_u32(x11[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(live[0], t68[0])]);
				if any(&t69) {
					let t70 = Z1;
					x15 = t70;
					x16 = t70;
					let t71 = t10.as_ptr() as *const u8;
					let t72 = ifef90e3677b036c0(l, lid0, t69, t71, 0u32, x9, &mut x15, &mut x16);
					res = R([vbslq_u32(t69[0], x15[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				if any(&live) {
					let t73 = splat(3u32);
					let t74: R<1> = R([vceqq_u32(x11[0], t73[0])]);
					let t75 = splat(4u32);
					let t76: R<1> = R([vceqq_u32(x11[0], t75[0])]);
					let t77: R<1> = R([vorrq_u32(t74[0], t76[0])]);
					let t78: R<1> = R([vandq_u32(live[0], t77[0])]);
					{
						res = R([vbslq_u32(t78[0], t63[0], res[0])]);
						live = R([vbicq_u32(live[0], t78[0])]);
					}
					if any(&live) {
						let t79 = splat64(0u64);
						let t80 = Z1;
						let t81 = ieda06b98f7c9ce3e(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t79, t80);
						res = R([vbslq_u32(live[0], t81[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cb599f3538252b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = i180ca8d5ab5706b0(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = ic9c97a18f7cd0212(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}

/// `wv_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cf2dce7d59f241(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = ibc0c30cbf3bd0e8e(l, lid0, live, t5, t4, t6);
	let t7 = i352b517dfcf1cf6b(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8: R<1> = R([vceqq_u32(t7[0], x9[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x13);
		}
		let t17: R<1>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t17 = ifbdf1c5eaa55e07d(l, lid0, t9, x1, x8);
		}
		let t23: R<1> = R([vceqq_u32(t11[0], t17[0])]);
		t10 = R([vbslq_u32(t9[0], t23[0], t10[0])]);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t24 = live;
	loop {
		let t25: R<1>;
		let t26 = bits(&t24);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = ifbdf1c5eaa55e07d(l, lid0, t24, x1, x8);
		}
		let t31 = splat(x15);
		let t32: R<1> = R([vcltq_u32(t31[0], t25[0])]);
		let t33: R<1> = R([vandq_u32(t32[0], x14[0])]);
		t24 = R([vandq_u32(t24[0], t33[0])]);
		if !any(&t24) { break; }
		let t34 = splat(x15);
		let t35 = ie8666bb713acc52c(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t34);
		let t36 = splat(x15);
		let t37 = ie8666bb713acc52c(l, lid0, t24, arg0, x1, x2, x3, x4, x5, x6, x10, x13, t36);
		let t38 = eq64(t35, t37);
		x14 = R([vbslq_u32(t24[0], t38[0], x14[0])]);
		let t39: R<1> = R([vandq_u32(t24[0], live[0])]);
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `wn_old`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d06f656306a843(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i8dd9a45872524970(l, lid0, live, x0);
	let t1: u32;
	if t0 {
		t1 = ((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32).wrapping_add(7u32) & (!7u32);
	} else {
		t1 = 0u32;
	}
	res = t1;
	return res;
}

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8e10973db4c874c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x27: [R<1>; 6] = [Z1; 6];
	let mut x41 = [[0u8; 208]; 8];
	let mut x63 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x50: u32 = 0;
	let mut x55: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x67: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x28, mut x29, mut x30, mut x31, mut x34, mut x35, mut x36, mut x42, mut x43, mut x44, mut x51, mut x56, mut x60, mut x61, mut x62, mut x65] = [Z1; 23];
	let [mut x32, mut x33, mut x37, mut x40, mut x45, mut x46, mut x47, mut x49, mut x52, mut x53, mut x54, mut x57, mut x64, mut x66] = [Z2; 14];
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
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = i5d4b6f6fcc7c03a8(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i2deab225c6df8a25(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = ibc0c30cbf3bd0e8e(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = id37f2151bf82602a(l, lid0, live, x11, x22);
				let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
				if any(&t39) {
					let t40 = t34.as_ptr();
					x28 = ie8bafc4e07baeee7(l, lid0, t39, arg0, x11, x12, x13, x14, t40, x15, x16, t0, x18, x19, &mut x27);
					let t41 = splat(4294967295u32);
					let t42: R<1> = R([vceqq_u32(x28[0], t41[0])]);
					let t43: R<1> = R([vandq_u32(t39[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t39[0], live[0])]);
					if any(&t44) {
						let t45 = x27[1];
						let t46 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
						let t47 = i7bdb71eb5cab45d5(l, lid0, t44, x16, x28, t45, t46, &mut x29, &mut x32, &mut x30, &mut x33, &mut x31);
						let t48: R<1>;
						let t49 = bits(&t44);
						if t49.count_ones() <= 2 {
							let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t51 = [0u32; 8];
							let mut t52 = t49;
							while t52 != 0 {
								let j = t52.trailing_zeros() as usize;
								t52 &= t52 - 1;
								let t53 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t50[j]);
								t51[j] = t53;
							}
							t48 = core::mem::transmute::<[u32; 8], R<1>>(t51);
						} else {
							t48 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t54 = splat(9u32);
						let t55: R<1> = R([vaddq_u32(x27[1][0], t54[0])]);
						let t56 = splat(8u32);
						let t57: R<1> = R([vmulq_u32(t56[0], t55[0])]);
						let t58: R<1> = R([vaddq_u32(t48[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u64(x16 as *const u8, t59, 1);
						x34 = R([t60[0]]);
						let t61: R<1>;
						let t62 = bits(&t44);
						if t62.count_ones() <= 2 {
							let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t64 = [0u32; 8];
							let mut t65 = t62;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t63[j]);
								t64[j] = t66;
							}
							t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
						} else {
							t61 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						x35 = t61;
						let t67: R<1>;
						let t68 = bits(&t44);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let mut t70 = [0u32; 8];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 8], R<1>>(t70);
						} else {
							t67 = i2566268ce603d243(l, lid0, t44, x16, x28);
						}
						let t73 = splat(10u32);
						let t74: R<1> = R([vaddq_u32(x27[1][0], t73[0])]);
						let t75: R<1> = R([vmulq_u32(t56[0], t74[0])]);
						let t76: R<1> = R([vaddq_u32(t67[0], t75[0])]);
						let t77 = ix_on(t44, t76);
						let t78 = ld_u64(x16 as *const u8, t77, 1);
						x36 = R([t78[0]]);
						let t79: R<1> = R([vcneq_u32(x34[0], t29[0])]);
						let t80: R<1> = R([vorrq_u32(x29[0], x30[0])]);
						let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vandq_u32(t44[0], t81[0])]);
						if any(&t82) {
							let t83 = splat(5u32);
							let t84: R<1> = R([vaddq_u32(t83[0], x27[4][0])]);
							let t85 = ix_on(t82, t84);
							let t86 = arg1 as *const u32;
							let mut t87 = Z1;
							let t88 = words1(t85);
							t87 = ldj_u32(|j| t86.add(t88[j] as usize) as *const u8);
							let t89: R<2>;
							let t90 = bits(&t82);
							if t90.count_ones() <= 2 {
								let t91 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
								let mut t92 = [0u32; 16];
								let mut t93 = t90;
								while t93 != 0 {
									let j = t93.trailing_zeros() as usize;
									t93 &= t93 - 1;
									let t94 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t91[j]);
									let t95: u64 = t94 as usize as u64;
									t92[j] = t95 as u32;
									t92[8 + j] = (t95 >> 32) as u32;
								}
								t89 = core::mem::transmute::<[u32; 16], R<2>>(t92);
							} else {
								let t96 = splat64(arg0 as usize as u64);
								t89 = i46ba30499d95dd4a(l, lid0, t82, t96, t87);
							}
							x37 = t89;
							let t97 = addrs_w(x37, t82);
							x38 = 0u32;
							loop {
								if !(x38 < 2u32) { break; }
								let mut t98 = Z1;
								let t99: R<1>;
								if ((x38) == (0u32)) {
									t99 = R([vshrq_n_u32::<31>(x29[0])]);
								} else {
									t99 = R([vshrq_n_u32::<31>(x30[0])]);
								}
								let t100: R<1> = R([vtstq_u32(t99[0], t99[0])]);
								let t101: R<1> = R([vmvnq_u32(t100[0])]);
								let t102: R<1> = R([vandq_u32(t82[0], t101[0])]);
								if any(&t102) {
									t98 = R([vorrq_u32(t98[0], t102[0])]);
								}
								let t103: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t98[0])]);
								if any(&t103) {
									x39 = 0u32;
									let mut t104 = t103;
									loop {
										let t105 = splat(x39);
										let t106: R<1> = R([vcltq_u32(t105[0], x27[1][0])]);
										t104 = R([vandq_u32(t104[0], t106[0])]);
										if !any(&t104) { break; }
										let t107 = splat(8u32.wrapping_mul(x39));
										let t108: R<1> = R([vaddq_u32(x35[0], t107[0])]);
										let t109 = ix_on(t104, t108);
										let t110 = ld_u64(x16 as *const u8, t109, 1);
										let t111 = bits(&t104);
										if t111.count_ones() <= 2 {
											let t112 = core::mem::transmute::<R<2>, [u32; 16]>(x37);
											let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
											let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
											let mut t115 = t111;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], x39, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat(x39);
											ieada0311f9031904(l, lid0, t104, x37, x34, t116, t110);
										}
										let t117: R<1> = R([vandq_u32(t104[0], live[0])]);
										let t118 = x39;
										x39 = x39.wrapping_add(1u32);
									}
									let t119: R<2>;
									if ((x38) == (0u32)) {
										t119 = x32;
									} else {
										t119 = x33;
									}
									let t120 = bits(&t103);
									if t120.count_ones() <= 2 {
										let t121 = core::mem::transmute::<R<2>, [u32; 16]>(x37);
										let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
										let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x27[1]);
										let t124 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
										let mut t125 = t120;
										while t125 != 0 {
											let j = t125.trailing_zeros() as usize;
											t125 &= t125 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, t122[j], t123[j], ((t124[8 + j] as u64) << 32 | t124[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t103, x37, x34, x27[1], t119);
									}
									let t126: i32;
									if ((x38) == (0u32)) {
										t126 = -1i32;
									} else {
										t126 = 1i32;
									}
									let t127 = splat(t126 as u32);
									iaee5656c67a2d849(l, lid0, t103, x37, x34, t127);
									let t128 = x34;
									x34 = R([vsubq_u32(x34[0], t103[0])]);
								}
								let t129 = x38;
								x38 = x38.wrapping_add(1u32);
							}
						}
						let t130: R<1> = R([vcneq_u32(x36[0], t29[0])]);
						let t131: R<1> = R([vandq_u32(x31[0], t130[0])]);
						let t132: R<1> = R([vandq_u32(t44[0], t131[0])]);
						if any(&t132) {
							let t133: R<2>;
							let t134 = bits(&t132);
							if t134.count_ones() <= 2 {
								let mut t135 = [0u32; 16];
								let mut t136 = t134;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									let t137 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t138: u64 = t137 as usize as u64;
									t135[j] = t138 as u32;
									t135[8 + j] = (t138 >> 32) as u32;
								}
								t133 = core::mem::transmute::<[u32; 16], R<2>>(t135);
							} else {
								let t139 = i23fa898e87babca6(l, lid0, t132, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t133 = splat64(t139 as usize as u64);
							}
							x40 = t133;
							let t140 = addrs_w(x40, t132);
							let t141: R<1>;
							let t142 = bits(&t132);
							if t142.count_ones() <= 2 {
								let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x27[3]);
								let mut t144 = [0u32; 8];
								let mut t145 = t142;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t143[j], 2u32);
									t144[j] = t146;
								}
								t141 = core::mem::transmute::<[u32; 8], R<1>>(t144);
							} else {
								let t147 = splat64(x14 as usize as u64);
								t141 = i5fc9e3d704c246fd(l, lid0, t132, t147, x27[3], 2u32);
							}
							let t148 = i22aa461a083dab99(l, lid0, t132, arg0, t141, x16, x35, x27[1]);
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(t132);
							for j in 0..8 { if t149[j] != 0 { core::ptr::copy(((t148.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t150: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t151: R<1> = R([vaddq_u32(t150[0], t23[0])]);
							let t152 = splat(4u32);
							let t153: R<1> = R([vmulq_u32(t152[0], t151[0])]);
							let t154 = splat(480u32);
							let t155: R<1> = R([vaddq_u32(t154[0], t153[0])]);
							let t156: R<1> = R([t155[0]]);
							let t157 = x40 + cat_w(t156, Z1);
							sta_u32(t157, t132, x27[3]);
							let t158 = i2b3b70dd274c23c8(l, lid0, t132, x41.as_mut_ptr() as *const u8, 0u32);
							let t159: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t160 = splat(1u32);
							let t161: R<1> = R([vaddq_u32(t159[0], t160[0])]);
							let t162: R<1> = R([vmulq_u32(t152[0], t161[0])]);
							let t163: R<1> = R([vaddq_u32(t154[0], t162[0])]);
							let t164: R<1> = R([t163[0]]);
							let t165 = x40 + cat_w(t164, Z1);
							sta_u32(t165, t132, t158);
							let t166: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t167 = splat(2u32);
							let t168: R<1> = R([vaddq_u32(t166[0], t167[0])]);
							let t169: R<1> = R([vmulq_u32(t152[0], t168[0])]);
							let t170: R<1> = R([vaddq_u32(t154[0], t169[0])]);
							let t171: R<1> = R([t170[0]]);
							let t172 = x40 + cat_w(t171, Z1);
							sta_u32(t172, t132, t23);
							let t173: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t174: R<1> = R([vaddq_u32(t173[0], t12[0])]);
							let t175: R<1> = R([vmulq_u32(t152[0], t174[0])]);
							let t176: R<1> = R([vaddq_u32(t154[0], t175[0])]);
							let t177: R<1> = R([t176[0]]);
							let t178 = x40 + cat_w(t177, Z1);
							sta_u32(t178, t132, t29);
							let t179: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t180: R<1> = R([vaddq_u32(t179[0], t152[0])]);
							let t181: R<1> = R([vmulq_u32(t152[0], t180[0])]);
							let t182: R<1> = R([vaddq_u32(t154[0], t181[0])]);
							let t183: R<1> = R([t182[0]]);
							let t184 = x40 + cat_w(t183, Z1);
							sta_u32(t184, t132, t23);
							let t185: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t186 = splat(5u32);
							let t187: R<1> = R([vaddq_u32(t185[0], t186[0])]);
							let t188: R<1> = R([vmulq_u32(t152[0], t187[0])]);
							let t189: R<1> = R([vaddq_u32(t154[0], t188[0])]);
							let t190: R<1> = R([t189[0]]);
							let t191 = x40 + cat_w(t190, Z1);
							sta_u32(t191, t132, t56);
							let t192: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t193: R<1> = R([vaddq_u32(t192[0], t16[0])]);
							let t194: R<1> = R([vmulq_u32(t152[0], t193[0])]);
							let t195: R<1> = R([vaddq_u32(t154[0], t194[0])]);
							let t196: R<1> = R([t195[0]]);
							let t197 = x40 + cat_w(t196, Z1);
							sta_u32(t197, t132, t23);
							let t198: R<1> = R([vmulq_u32(t56[0], x36[0])]);
							let t199 = splat(7u32);
							let t200: R<1> = R([vaddq_u32(t198[0], t199[0])]);
							let t201: R<1> = R([vmulq_u32(t152[0], t200[0])]);
							let t202: R<1> = R([vaddq_u32(t154[0], t201[0])]);
							let t203: R<1> = R([t202[0]]);
							let t204 = x40 + cat_w(t203, Z1);
							sta_u32(t204, t132, t23);
						}
						live = R([vbicq_u32(live[0], t44[0])]);
					}
				}
				if any(&live) {
					let t205 = i4abf703d0837b218(l, lid0, live, x11, x22);
					let t206: R<1> = R([vandq_u32(live[0], t205[0])]);
					if any(&t206) {
						x42 = ie28ab5da26615cbe(l, lid0, t206, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
						let t207 = splat(1u32);
						x43 = R([vsubq_u32(x24[0], t207[0])]);
						let t208 = splat(4294967295u32);
						let t209: R<1> = R([vceqq_u32(x42[0], t208[0])]);
						let t210: R<1> = R([vceqq_u32(x23[0], t29[0])]);
						let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
						let t212 = splat(268435454u32);
						let t213: R<1> = R([vceqq_u32(x23[0], t212[0])]);
						let t214: R<1> = R([vorrq_u32(t211[0], t213[0])]);
						let t215: R<1> = R([vandq_u32(t206[0], t214[0])]);
						{
							live = R([vbicq_u32(live[0], t215[0])]);
						}
						let t216: R<1> = R([vandq_u32(t206[0], live[0])]);
						if any(&t216) {
							let t217: R<1>;
							let t218 = bits(&t216);
							if t218.count_ones() <= 2 {
								let t219 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
								let mut t220 = [0u32; 8];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t219[j]);
									t220[j] = t222;
								}
								t217 = core::mem::transmute::<[u32; 8], R<1>>(t220);
							} else {
								t217 = ibd061457d81b382a(l, lid0, t216, x16, x42);
							}
							x44 = t217;
							let t223 = splat(8u32);
							let t224: R<1> = R([vmulq_u32(t223[0], x43[0])]);
							let t225: R<1> = R([vaddq_u32(x44[0], t224[0])]);
							let t226 = ix_on(t216, t225);
							x45 = ld_u64(x16 as *const u8, t226, 1);
							let t227: R<2>;
							let t228 = bits(&t216);
							if t228.count_ones() <= 2 {
								let t229 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
								let mut t230 = [0u32; 16];
								let mut t231 = t228;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x16, t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[8 + j] = (t233 >> 32) as u32;
								}
								t227 = core::mem::transmute::<[u32; 16], R<2>>(t230);
							} else {
								t227 = i3428aa567cd1dffa(l, lid0, t216, x16, x42);
							}
							x46 = x45 + t227;
							let t234 = splat(5u32);
							let t235: R<1> = R([vaddq_u32(t234[0], x21[0])]);
							let t236 = ix_on(t216, t235);
							let t237 = arg1 as *const u32;
							let mut t238 = Z1;
							let t239 = words1(t236);
							t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
							let t240: R<2>;
							let t241 = bits(&t216);
							if t241.count_ones() <= 2 {
								let t242 = core::mem::transmute::<R<1>, [u32; 8]>(t238);
								let mut t243 = [0u32; 16];
								let mut t244 = t241;
								while t244 != 0 {
									let j = t244.trailing_zeros() as usize;
									t244 &= t244 - 1;
									let t245 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t242[j]);
									let t246: u64 = t245 as usize as u64;
									t243[j] = t246 as u32;
									t243[8 + j] = (t246 >> 32) as u32;
								}
								t240 = core::mem::transmute::<[u32; 16], R<2>>(t243);
							} else {
								let t247 = splat64(arg0 as usize as u64);
								t240 = i46ba30499d95dd4a(l, lid0, t216, t247, t238);
							}
							x47 = t240;
							let t248 = addrs_w(x47, t216);
							x48 = 0u32;
							loop {
								if !(x48 < 2u32) { break; }
								let mut t249 = Z1;
								let t250: R<2>;
								if ((x48) == (0u32)) {
									t250 = x45;
								} else {
									t250 = x46;
								}
								x49 = t250;
								let t251 = eq64(x49, splat64(0i64 as u64));
								let t252: R<1> = R([vandq_u32(t216[0], t251[0])]);
								if any(&t252) {
									t249 = R([vorrq_u32(t249[0], t252[0])]);
								}
								let t253: R<1> = R([vbicq_u32(vandq_u32(t216[0], live[0]), t249[0])]);
								if any(&t253) {
									x50 = 0u32;
									let mut t254 = t253;
									loop {
										let t255 = splat(x50);
										let t256: R<1> = R([vcltq_u32(t255[0], x43[0])]);
										t254 = R([vandq_u32(t254[0], t256[0])]);
										if !any(&t254) { break; }
										let t257 = splat(8u32.wrapping_mul(x50));
										let t258: R<1> = R([vaddq_u32(x44[0], t257[0])]);
										let t259 = ix_on(t254, t258);
										let t260 = ld_u64(x16 as *const u8, t259, 1);
										let t261 = bits(&t254);
										if t261.count_ones() <= 2 {
											let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x47);
											let t263 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t264 = core::mem::transmute::<R<2>, [u32; 16]>(t260);
											let mut t265 = t261;
											while t265 != 0 {
												let j = t265.trailing_zeros() as usize;
												t265 &= t265 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, t263[j], x50, ((t264[8 + j] as u64) << 32 | t264[j] as u64) as i64);
											}
										} else {
											let t266 = splat(x50);
											ieada0311f9031904(l, lid0, t254, x47, x23, t266, t260);
										}
										let t267: R<1> = R([vandq_u32(t254[0], live[0])]);
										let t268 = x50;
										x50 = x50.wrapping_add(1u32);
									}
									let t269 = bits(&t253);
									if t269.count_ones() <= 2 {
										let t270 = core::mem::transmute::<R<2>, [u32; 16]>(x47);
										let t271 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
										let t272 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
										let t273 = core::mem::transmute::<R<2>, [u32; 16]>(x49);
										let mut t274 = t269;
										while t274 != 0 {
											let j = t274.trailing_zeros() as usize;
											t274 &= t274 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t270[8 + j] as u64) << 32 | t270[j] as u64) as usize as *const u8, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
										}
									} else {
										ieada0311f9031904(l, lid0, t253, x47, x23, x43, x49);
									}
									let t275: i32;
									if ((x48) == (0u32)) {
										t275 = -1i32;
									} else {
										t275 = 1i32;
									}
									let t276 = splat(t275 as u32);
									iaee5656c67a2d849(l, lid0, t253, x47, x23, t276);
									let t277 = x23;
									x23 = R([vsubq_u32(x23[0], t253[0])]);
								}
								let t278 = x48;
								x48 = x48.wrapping_add(1u32);
							}
							live = R([vbicq_u32(live[0], t216[0])]);
						}
					}
					if any(&live) {
						let t279 = i6a0fbf475d364e11(l, lid0, live, x11, x14, x15, t0, x18);
						let t280 = splat(4294967295u32);
						let t281: R<1> = R([vcneq_u32(t279[0], t280[0])]);
						let t282: R<1> = R([vandq_u32(live[0], t281[0])]);
						if any(&t282) {
							x51 = i336d69a3e09cb8a3(l, lid0, t282, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
							let t283: R<1> = R([vceqq_u32(x51[0], t280[0])]);
							let t284: R<1> = R([vandq_u32(t282[0], t283[0])]);
							{
								live = R([vbicq_u32(live[0], t284[0])]);
							}
							let t285: R<1> = R([vandq_u32(t282[0], live[0])]);
							if any(&t285) {
								let t286 = splat(4u32);
								let t287: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t288 = splat(2u32);
								let t289: R<1> = R([vaddq_u32(t287[0], t288[0])]);
								let t290: R<1> = R([vmulq_u32(t286[0], t289[0])]);
								let t291 = splat(384u32);
								let t292: R<1> = R([vaddq_u32(t291[0], t290[0])]);
								let t293 = ix_on(t285, t292);
								let t294 = ld_u32(x16 as *const u8, t293, 1);
								x52 = cat_w(lo(t294), Z1);
								let t295: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t296 = splat(1u32);
								let t297: R<1> = R([vaddq_u32(t295[0], t296[0])]);
								let t298: R<1> = R([vmulq_u32(t286[0], t297[0])]);
								let t299: R<1> = R([vaddq_u32(t291[0], t298[0])]);
								let t300 = ix_on(t285, t299);
								let t301 = ld_u32(x16 as *const u8, t300, 1);
								let t302 = sx64(t301);
								x53 = x52 + t302;
								let t303: R<1> = R([vcneq_u32(x23[0], t29[0])]);
								let t304 = splat(268435454u32);
								let t305: R<1> = R([vcneq_u32(x23[0], t304[0])]);
								let t306: R<1> = R([vandq_u32(t303[0], t305[0])]);
								let t307: R<1> = R([vandq_u32(t285[0], t306[0])]);
								if any(&t307) {
									let t308 = splat(5u32);
									let t309: R<1> = R([vaddq_u32(t308[0], x21[0])]);
									let t310 = ix_on(t307, t309);
									let t311 = arg1 as *const u32;
									let mut t312 = Z1;
									let t313 = words1(t310);
									t312 = ldj_u32(|j| t311.add(t313[j] as usize) as *const u8);
									let t314: R<2>;
									let t315 = bits(&t307);
									if t315.count_ones() <= 2 {
										let t316 = core::mem::transmute::<R<1>, [u32; 8]>(t312);
										let mut t317 = [0u32; 16];
										let mut t318 = t315;
										while t318 != 0 {
											let j = t318.trailing_zeros() as usize;
											t318 &= t318 - 1;
											let t319 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t316[j]);
											let t320: u64 = t319 as usize as u64;
											t317[j] = t320 as u32;
											t317[8 + j] = (t320 >> 32) as u32;
										}
										t314 = core::mem::transmute::<[u32; 16], R<2>>(t317);
									} else {
										let t321 = splat64(arg0 as usize as u64);
										t314 = i46ba30499d95dd4a(l, lid0, t307, t321, t312);
									}
									x54 = t314;
									let t322 = addrs_w(x54, t307);
									x55 = 0u32;
									let mut t323 = t307;
									loop {
										let t324 = splat(x55);
										let t325: R<1> = R([vcltq_u32(t324[0], x24[0])]);
										t323 = R([vandq_u32(t323[0], t325[0])]);
										if !any(&t323) { break; }
										let t326 = splat(x55);
										let t327 = ie8666bb713acc52c(l, lid0, t323, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t326);
										let t328 = bits(&t323);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
											let t330 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t331 = core::mem::transmute::<R<2>, [u32; 16]>(t327);
											let mut t332 = t328;
											while t332 != 0 {
												let j = t332.trailing_zeros() as usize;
												t332 &= t332 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8, t330[j], x55, ((t331[8 + j] as u64) << 32 | t331[j] as u64) as i64);
											}
										} else {
											let t333 = splat(x55);
											ieada0311f9031904(l, lid0, t323, x54, x23, t333, t327);
										}
										let t334: R<1> = R([vandq_u32(t323[0], live[0])]);
										let t335 = x55;
										x55 = x55.wrapping_add(1u32);
									}
									let t336: R<1> = R([vandq_u32(t307[0], x26[0])]);
									if any(&t336) {
										let t337 = ib76d89f6ac97fa1f(l, lid0, t336, arg0, x11, x14, t34.as_ptr(), x15, x10);
										let t338 = bits(&t336);
										if t338.count_ones() <= 2 {
											let t339 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
											let t340 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t341 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t342 = core::mem::transmute::<R<2>, [u32; 16]>(t337);
											let mut t343 = t338;
											while t343 != 0 {
												let j = t343.trailing_zeros() as usize;
												t343 &= t343 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t339[8 + j] as u64) << 32 | t339[j] as u64) as usize as *const u8, t340[j], t341[j], ((t342[8 + j] as u64) << 32 | t342[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t336, x54, x23, x24, t337);
										}
									}
									let t344 = eq64(x52, splat64(0i64 as u64));
									let mut t345 = Z1;
									let t346: R<1> = R([vandq_u32(t307[0], t344[0])]);
									let t347: R<1> = R([vbicq_u32(t307[0], t344[0])]);
									{
										let t348 = splat(1i32 as u32);
										t345 = R([vbslq_u32(t346[0], t348[0], t345[0])]);
									}
									{
										let t349 = splat((-1i32) as u32);
										t345 = R([vbslq_u32(t347[0], t349[0], t345[0])]);
									}
									iaee5656c67a2d849(l, lid0, t307, x54, x23, t345);
								}
								let t350: R<1> = R([vmulq_u32(t286[0], x51[0])]);
								let t351: R<1> = R([vaddq_u32(t350[0], t12[0])]);
								let t352: R<1> = R([vmulq_u32(t286[0], t351[0])]);
								let t353: R<1> = R([vaddq_u32(t291[0], t352[0])]);
								let t354 = ix_on(t285, t353);
								x56 = ld_u32(x16 as *const u8, t354, 1);
								let t355 = eq64(x52, x53);
								let t356: R<1> = R([vceqq_u32(x56[0], t29[0])]);
								let t357: R<1> = R([vorrq_u32(t355[0], t356[0])]);
								let t358: R<1> = R([vandq_u32(t285[0], t357[0])]);
								{
									live = R([vbicq_u32(live[0], t358[0])]);
								}
								let t359: R<1> = R([vandq_u32(t285[0], live[0])]);
								if any(&t359) {
									let t360: R<1>;
									let t361 = bits(&t359);
									if t361.count_ones() <= 2 {
										let mut t362 = [0u32; 8];
										let mut t363 = t361;
										while t363 != 0 {
											let j = t363.trailing_zeros() as usize;
											t363 &= t363 - 1;
											let t364 = id14246c281286f5c(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
											t362[j] = vgetq_lane_u32::<0>(t364[0]);
										}
										t360 = core::mem::transmute::<[u32; 8], R<1>>(t362);
									} else {
										t360 = i543f9048e6d36425(l, lid0, t359, x11, x14, x15, x10, x18);
									}
									let t365 = splat(5u32);
									let t366: R<1> = R([vaddq_u32(t365[0], t360[0])]);
									let t367 = ix_on(t359, t366);
									let t368 = arg1 as *const u32;
									let mut t369 = Z1;
									let t370 = words1(t367);
									t369 = ldj_u32(|j| t368.add(t370[j] as usize) as *const u8);
									let t371: R<2>;
									let t372 = bits(&t359);
									if t372.count_ones() <= 2 {
										let t373 = core::mem::transmute::<R<1>, [u32; 8]>(t369);
										let mut t374 = [0u32; 16];
										let mut t375 = t372;
										while t375 != 0 {
											let j = t375.trailing_zeros() as usize;
											t375 &= t375 - 1;
											let t376 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t373[j]);
											let t377: u64 = t376 as usize as u64;
											t374[j] = t377 as u32;
											t374[8 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 16], R<2>>(t374);
									} else {
										let t378 = splat64(arg0 as usize as u64);
										t371 = i46ba30499d95dd4a(l, lid0, t359, t378, t369);
									}
									x57 = t371;
									let t379 = addrs_w(x57, t359);
									let t380 = lt64s(splat64(0i64 as u64), x52);
									let t381: R<1> = R([vandq_u32(t359[0], t380[0])]);
									if any(&t381) {
										x58 = 0u32;
										let mut t382 = t381;
										loop {
											let t383 = splat(x58);
											let t384: R<1> = R([vcltq_u32(t383[0], x24[0])]);
											t382 = R([vandq_u32(t382[0], t384[0])]);
											if !any(&t382) { break; }
											let t385 = splat(x58);
											let t386 = ie8666bb713acc52c(l, lid0, t382, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t385);
											let t387 = bits(&t382);
											if t387.count_ones() <= 2 {
												let t388 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
												let t389 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
												let t390 = core::mem::transmute::<R<2>, [u32; 16]>(t386);
												let mut t391 = t387;
												while t391 != 0 {
													let j = t391.trailing_zeros() as usize;
													t391 &= t391 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t388[8 + j] as u64) << 32 | t388[j] as u64) as usize as *const u8, t389[j], x58, ((t390[8 + j] as u64) << 32 | t390[j] as u64) as i64);
												}
											} else {
												let t392 = splat(x58);
												ieada0311f9031904(l, lid0, t382, x57, x56, t392, t386);
											}
											let t393: R<1> = R([vandq_u32(t382[0], live[0])]);
											let t394 = x58;
											x58 = x58.wrapping_add(1u32);
										}
										let t395 = bits(&t381);
										if t395.count_ones() <= 2 {
											let t396 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
											let t397 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let t398 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t399 = core::mem::transmute::<R<2>, [u32; 16]>(x52);
											let mut t400 = t395;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t396[8 + j] as u64) << 32 | t396[j] as u64) as usize as *const u8, t397[j], t398[j], ((t399[8 + j] as u64) << 32 | t399[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t381, x57, x56, x24, x52);
										}
										let t401 = splat((-1i32) as u32);
										iaee5656c67a2d849(l, lid0, t381, x57, x56, t401);
										let t402 = x56;
										x56 = R([vsubq_u32(x56[0], t381[0])]);
									}
									let t403 = lt64s(splat64(0i64 as u64), x53);
									let t404: R<1> = R([vandq_u32(t359[0], t403[0])]);
									if any(&t404) {
										x59 = 0u32;
										let mut t405 = t404;
										loop {
											let t406 = splat(x59);
											let t407: R<1> = R([vcltq_u32(t406[0], x24[0])]);
											t405 = R([vandq_u32(t405[0], t407[0])]);
											if !any(&t405) { break; }
											let t408 = splat(x59);
											let t409 = ie8666bb713acc52c(l, lid0, t405, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t408);
											let t410 = bits(&t405);
											if t410.count_ones() <= 2 {
												let t411 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
												let t412 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
												let t413 = core::mem::transmute::<R<2>, [u32; 16]>(t409);
												let mut t414 = t410;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t411[8 + j] as u64) << 32 | t411[j] as u64) as usize as *const u8, t412[j], x59, ((t413[8 + j] as u64) << 32 | t413[j] as u64) as i64);
												}
											} else {
												let t415 = splat(x59);
												ieada0311f9031904(l, lid0, t405, x57, x56, t415, t409);
											}
											let t416: R<1> = R([vandq_u32(t405[0], live[0])]);
											let t417 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t418 = bits(&t404);
										if t418.count_ones() <= 2 {
											let t419 = core::mem::transmute::<R<2>, [u32; 16]>(x57);
											let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x56);
											let t421 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t422 = core::mem::transmute::<R<2>, [u32; 16]>(x53);
											let mut t423 = t418;
											while t423 != 0 {
												let j = t423.trailing_zeros() as usize;
												t423 &= t423 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t419[8 + j] as u64) << 32 | t419[j] as u64) as usize as *const u8, t420[j], t421[j], ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64);
											}
										} else {
											ieada0311f9031904(l, lid0, t404, x57, x56, x24, x53);
										}
										let t424 = splat(1i32 as u32);
										iaee5656c67a2d849(l, lid0, t404, x57, x56, t424);
									}
									live = R([vbicq_u32(live[0], t359[0])]);
								}
							}
						}
						if any(&live) {
							let t425: R<1> = R([vceqq_u32(x23[0], t29[0])]);
							let t426: R<1> = R([vandq_u32(live[0], t425[0])]);
							{
								live = R([vbicq_u32(live[0], t426[0])]);
							}
							if any(&live) {
								let t427 = splat64(x15 as usize as u64);
								let t428 = splat(2u32);
								let t429 = i5eb6b67aede8ef98(l, lid0, live, t427, t0, t428);
								let t430 = ix_on(live, t429);
								x60 = ld_u32(x15 as *const u8, t430, 1);
								let t431 = i352b517dfcf1cf6b(l, lid0, live, x11, x14, x15, t0, x18, x19);
								x61 = i9a36d44e0b53e5da(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t431, x18, x19);
								let t432 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
								x62 = R([vandq_u32(x26[0], t432[0])]);
								let t433: R<1> = R([vandq_u32(live[0], x62[0])]);
								if any(&t433) {
									let t434 = id1aa5a8305e97e80(l, lid0, t433, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x63.as_mut_ptr() as *const u8, 0u32);
								}
								let t435 = splat(0i32 as u32);
								let t436: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
								let t437: R<1> = R([vandq_u32(live[0], t436[0])]);
								if any(&t437) {
									let t438: R<2>;
									let t439 = bits(&t437);
									if t439.count_ones() <= 2 {
										let mut t440 = [0u32; 16];
										let mut t441 = t439;
										while t441 != 0 {
											let j = t441.trailing_zeros() as usize;
											t441 &= t441 - 1;
											let t442 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t443: u64 = t442 as usize as u64;
											t440[j] = t443 as u32;
											t440[8 + j] = (t443 >> 32) as u32;
										}
										t438 = core::mem::transmute::<[u32; 16], R<2>>(t440);
									} else {
										let t444 = i23fa898e87babca6(l, lid0, t437, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										t438 = splat64(t444 as usize as u64);
									}
									x64 = t438;
									let t445 = addrs_w(x64, t437);
									x65 = ic0e10576fc7afa4b(l, lid0, t437, arg0, x14, x16, x61, x24, x20);
									let t446 = splat(8u32);
									let t447: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t448: R<1> = R([vaddq_u32(t447[0], t23[0])]);
									let t449 = splat(4u32);
									let t450: R<1> = R([vmulq_u32(t449[0], t448[0])]);
									let t451 = splat(480u32);
									let t452: R<1> = R([vaddq_u32(t451[0], t450[0])]);
									let t453: R<1> = R([t452[0]]);
									let t454 = x64 + cat_w(t453, Z1);
									sta_u32(t454, t437, x20);
									let t455: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t456 = splat(1u32);
									let t457: R<1> = R([vaddq_u32(t455[0], t456[0])]);
									let t458: R<1> = R([vmulq_u32(t449[0], t457[0])]);
									let t459: R<1> = R([vaddq_u32(t451[0], t458[0])]);
									let t460: R<1> = R([t459[0]]);
									let t461 = x64 + cat_w(t460, Z1);
									sta_u32(t461, t437, x65);
									let t462: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t463: R<1> = R([vaddq_u32(t462[0], t428[0])]);
									let t464: R<1> = R([vmulq_u32(t449[0], t463[0])]);
									let t465: R<1> = R([vaddq_u32(t451[0], t464[0])]);
									let t466: R<1> = R([t465[0]]);
									let t467 = x64 + cat_w(t466, Z1);
									sta_u32(t467, t437, t23);
									let t468: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t469: R<1> = R([vaddq_u32(t468[0], t12[0])]);
									let t470: R<1> = R([vmulq_u32(t449[0], t469[0])]);
									let t471: R<1> = R([vaddq_u32(t451[0], t470[0])]);
									let t472: R<1> = R([t471[0]]);
									let t473 = x64 + cat_w(t472, Z1);
									sta_u32(t473, t437, t29);
									let mut t474 = Z1;
									let t475: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t476: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									if any(&t475) {
										let t477: R<1>;
										let t478 = bits(&t475);
										if t478.count_ones() <= 2 {
											let t479 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
											let mut t480 = [0u32; 8];
											let mut t481 = t478;
											while t481 != 0 {
												let j = t481.trailing_zeros() as usize;
												t481 &= t481 - 1;
												let t482 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t479[j], 2u32);
												t480[j] = t482;
											}
											t477 = core::mem::transmute::<[u32; 8], R<1>>(t480);
										} else {
											let t483 = splat64(x14 as usize as u64);
											t477 = i5fc9e3d704c246fd(l, lid0, t475, t483, x20, 2u32);
										}
										let t484: R<1>;
										let t485 = bits(&t475);
										if t485.count_ones() <= 2 {
											let t486 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
											let mut t487 = [0u32; 8];
											let mut t488 = t485;
											while t488 != 0 {
												let j = t488.trailing_zeros() as usize;
												t488 &= t488 - 1;
												let t489 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t486[j], 1u32);
												t487[j] = t489;
											}
											t484 = core::mem::transmute::<[u32; 8], R<1>>(t487);
										} else {
											let t490 = splat64(x14 as usize as u64);
											t484 = i5fc9e3d704c246fd(l, lid0, t475, t490, x20, 1u32);
										}
										let t491: R<1> = R([vsubq_u32(t484[0], t456[0])]);
										let t492 = splat64(arg0 as usize as u64);
										let t493 = i726eb9c947aab882(l, lid0, t475, t492, t477, x65, t491);
										let t494: R<1> = R([t493[0]]);
										t474 = R([vbslq_u32(t475[0], t494[0], t474[0])]);
									}
									{
										t474 = R([vbslq_u32(t476[0], t23[0], t474[0])]);
									}
									let t495: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t496: R<1> = R([vaddq_u32(t495[0], t449[0])]);
									let t497: R<1> = R([vmulq_u32(t449[0], t496[0])]);
									let t498: R<1> = R([vaddq_u32(t451[0], t497[0])]);
									let t499: R<1> = R([t498[0]]);
									let t500 = x64 + cat_w(t499, Z1);
									sta_u32(t500, t437, t474);
									let mut t501 = Z1;
									let t502: R<1> = R([vandq_u32(t437[0], x62[0])]);
									let t503: R<1> = R([vbicq_u32(t437[0], x62[0])]);
									{
										t501 = R([vbslq_u32(t502[0], t456[0], t501[0])]);
									}
									{
										t501 = R([vbslq_u32(t503[0], t23[0], t501[0])]);
									}
									let t504: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t505 = splat(5u32);
									let t506: R<1> = R([vaddq_u32(t504[0], t505[0])]);
									let t507: R<1> = R([vmulq_u32(t449[0], t506[0])]);
									let t508: R<1> = R([vaddq_u32(t451[0], t507[0])]);
									let t509: R<1> = R([t508[0]]);
									let t510 = x64 + cat_w(t509, Z1);
									sta_u32(t510, t437, t501);
									let t511: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t512: R<1> = R([vaddq_u32(t511[0], t16[0])]);
									let t513: R<1> = R([vmulq_u32(t449[0], t512[0])]);
									let t514: R<1> = R([vaddq_u32(t451[0], t513[0])]);
									let t515: R<1> = R([t514[0]]);
									let t516 = x64 + cat_w(t515, Z1);
									sta_u32(t516, t437, t23);
									let t517: R<1> = R([vmulq_u32(t446[0], x23[0])]);
									let t518 = splat(7u32);
									let t519: R<1> = R([vaddq_u32(t517[0], t518[0])]);
									let t520: R<1> = R([vmulq_u32(t449[0], t519[0])]);
									let t521: R<1> = R([vaddq_u32(t451[0], t520[0])]);
									let t522: R<1> = R([t521[0]]);
									let t523 = x64 + cat_w(t522, Z1);
									sta_u32(t523, t437, t23);
									let t524: R<1> = R([vandq_u32(t437[0], x62[0])]);
									if any(&t524) {
										let t525: R<2>;
										let t526 = bits(&t524);
										if t526.count_ones() <= 2 {
											let mut t527 = [0u32; 16];
											let mut t528 = t526;
											while t528 != 0 {
												let j = t528.trailing_zeros() as usize;
												t528 &= t528 - 1;
												let t529 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t530: u64 = t529 as usize as u64;
												t527[j] = t530 as u32;
												t527[8 + j] = (t530 >> 32) as u32;
											}
											t525 = core::mem::transmute::<[u32; 16], R<2>>(t527);
										} else {
											let t531 = i23fa898e87babca6(l, lid0, t524, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t525 = splat64(t531 as usize as u64);
										}
										let t532: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t533 = splat(2147483648u32);
										let t534: R<1> = R([vorrq_u32(t533[0], t532[0])]);
										let t535: R<1> = R([vaddq_u32(x23[0], t456[0])]);
										let t536: R<1> = R([vorrq_u32(t534[0], t535[0])]);
										let t537 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										i3d352a8b0aea908d(l, lid0, t524, arg0, x14, t34.as_ptr(), t525, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t537, t536);
									}
									live = R([vbicq_u32(live[0], t437[0])]);
								}
								if any(&live) {
									let t538 = splat(5u32);
									let t539: R<1> = R([vaddq_u32(t538[0], x21[0])]);
									let t540 = ix_on(live, t539);
									let t541 = arg1 as *const u32;
									let mut t542 = Z1;
									let t543 = words1(t540);
									t542 = ldj_u32(|j| t541.add(t543[j] as usize) as *const u8);
									let t544 = splat64(arg0 as usize as u64);
									x66 = i46ba30499d95dd4a(l, lid0, live, t544, t542);
									let t545 = addrs_w(x66, live);
									x67 = 0u32;
									let mut t546 = live;
									loop {
										let t547 = splat(x67);
										let t548: R<1> = R([vcltq_u32(t547[0], x24[0])]);
										t546 = R([vandq_u32(t546[0], t548[0])]);
										if !any(&t546) { break; }
										let t549 = splat(x67);
										let t550 = ie8666bb713acc52c(l, lid0, t546, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, t549);
										let t551 = bits(&t546);
										if t551.count_ones() <= 2 {
											let t552 = core::mem::transmute::<R<2>, [u32; 16]>(x66);
											let t553 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t554 = core::mem::transmute::<R<2>, [u32; 16]>(t550);
											let mut t555 = t551;
											while t555 != 0 {
												let j = t555.trailing_zeros() as usize;
												t555 &= t555 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t552[8 + j] as u64) << 32 | t552[j] as u64) as usize as *const u8, t553[j], x67, ((t554[8 + j] as u64) << 32 | t554[j] as u64) as i64);
											}
										} else {
											let t556 = splat(x67);
											ieada0311f9031904(l, lid0, t546, x66, x23, t556, t550);
										}
										let t557: R<1> = R([vandq_u32(t546[0], live[0])]);
										let t558 = x67;
										x67 = x67.wrapping_add(1u32);
									}
									let t559: R<1> = R([vandq_u32(live[0], x26[0])]);
									if any(&t559) {
										let t560 = splat(4u32);
										let t561: R<1> = R([vmulq_u32(t560[0], x61[0])]);
										let t562: R<1> = R([vaddq_u32(t561[0], t428[0])]);
										let t563: R<1> = R([vmulq_u32(t560[0], t562[0])]);
										let t564 = splat(384u32);
										let t565: R<1> = R([vaddq_u32(t564[0], t563[0])]);
										let t566 = ix_on(t559, t565);
										let t567 = ld_u32(x16 as *const u8, t566, 1);
										let t568: R<1> = R([vsubq_u32(t280[0], t567[0])]);
										let t569 = bits(&t559);
										if t569.count_ones() <= 2 {
											let t570 = core::mem::transmute::<R<2>, [u32; 16]>(x66);
											let t571 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
											let t572 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
											let t573 = core::mem::transmute::<R<1>, [u32; 8]>(t568);
											let mut t574 = t569;
											while t574 != 0 {
												let j = t574.trailing_zeros() as usize;
												t574 &= t574 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t570[8 + j] as u64) << 32 | t570[j] as u64) as usize as *const u8, t571[j], t572[j], ((t573[j] as usize).wrapping_mul(1) as u64) as i64);
											}
										} else {
											let t575 = cat_w(lo(t568), Z1);
											ieada0311f9031904(l, lid0, t559, x66, x23, x24, t575);
										}
									}
									iaee5656c67a2d849(l, lid0, live, x66, x23, x60);
									let t576: R<1> = R([vandq_u32(live[0], x62[0])]);
									if any(&t576) {
										let t577: R<2>;
										let t578 = bits(&t576);
										if t578.count_ones() <= 2 {
											let mut t579 = [0u32; 16];
											let mut t580 = t578;
											while t580 != 0 {
												let j = t580.trailing_zeros() as usize;
												t580 &= t580 - 1;
												let t581 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t582: u64 = t581 as usize as u64;
												t579[j] = t582 as u32;
												t579[8 + j] = (t582 >> 32) as u32;
											}
											t577 = core::mem::transmute::<[u32; 16], R<2>>(t579);
										} else {
											let t583 = i23fa898e87babca6(l, lid0, t576, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t577 = splat64(t583 as usize as u64);
										}
										let t584 = ic0e10576fc7afa4b(l, lid0, t576, arg0, x14, x16, x61, x24, x20);
										let t585: R<1> = R([vcneq_u32(t584[0], t280[0])]);
										let t586: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
										let t587 = splat(1u32);
										let t588: R<1> = R([vaddq_u32(x23[0], t587[0])]);
										let t589: R<1> = R([vorrq_u32(t586[0], t588[0])]);
										i3d352a8b0aea908d(l, lid0, t576, arg0, x14, t34.as_ptr(), t577, x21, x63.as_mut_ptr() as *const u8, 0u32, x24, t585, t589);
									}
									let t590: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x60[0]), vreinterpretq_s32_u32(t435[0]))]);
									let t591: R<1> = R([vandq_u32(x62[0], t590[0])]);
									let t592: R<1> = R([vandq_u32(live[0], t591[0])]);
									{
										let t593: R<2>;
										let t594 = bits(&t592);
										if t594.count_ones() <= 2 {
											let mut t595 = [0u32; 16];
											let mut t596 = t594;
											while t596 != 0 {
												let j = t596.trailing_zeros() as usize;
												t596 &= t596 - 1;
												let t597 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t598: u64 = t597 as usize as u64;
												t595[j] = t598 as u32;
												t595[8 + j] = (t598 >> 32) as u32;
											}
											t593 = core::mem::transmute::<[u32; 16], R<2>>(t595);
										} else {
											let t599 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t593 = splat64(t599 as usize as u64);
										}
										let t600: R<2>;
										let t601 = bits(&t592);
										if t601.count_ones() <= 2 {
											let mut t602 = [0u32; 16];
											let mut t603 = t601;
											while t603 != 0 {
												let j = t603.trailing_zeros() as usize;
												t603 &= t603 - 1;
												let t604 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
												let t605: u64 = t604 as usize as u64;
												t602[j] = t605 as u32;
												t602[8 + j] = (t605 >> 32) as u32;
											}
											t600 = core::mem::transmute::<[u32; 16], R<2>>(t602);
										} else {
											let t606 = i23fa898e87babca6(l, lid0, t592, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											t600 = splat64(t606 as usize as u64);
										}
										let t607 = t600 + splat64(360u64);
										let t608 = lda_u32(t607, t592);
										i48841945a05f40a5(l, lid0, t592, t593, t608, x21, x66, x23);
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9362513f1dc6773(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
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

/// `wv_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic942b5ce8c0200df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = id93b383fcb895123(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(608u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = ic9547b89660574b4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = ie5f5e6748fa9c4c4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i36459058a5d01fbd(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(608u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = if02e9744ff6b5877(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[8 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = i7c9c9e01591edecf(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = i486a797b39b7cce7(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 8];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9547b89660574b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `wv_xemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic987ace3c221391a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ne64(x4, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	if any(&t1) {
		let t2 = iota(x0i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 144);
		let t5 = ix_on(t1, t2);
		let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 144);
		let t7: R<1> = R([vaddq_u32(x5[0], x6[0])]);
		let t8 = ix_on(t1, t2);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 144);
		let t10: R<1>;
		let t11 = bits(&t1);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = t16;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = iad5df55d7c5124bd(l, lid0, t1, t9, x1);
		}
		let t17 = bits(&t1);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t4);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t25 = t17;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				i98747490a51aa722(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j] as i32, t23[j], t24[j]);
			}
		} else {
			i69f38b0511cbefe1(l, lid0, t1, t4, t6, x4, t7, x3, t10, x2);
		}
	}
	let t26 = splat(1u32);
	res = R([vaddq_u32(x6[0], t26[0])]);
	return res;
}

/// `wv_xdoc`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9a44f4d7a064662(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(136usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(40usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a7: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2ee4e9086b3243d5(l, lid0, live, a0, a1, a2, a3, a4);
	let t1 = ia972730bb9d6a055(l, lid0, live, a1, a2);
	let t2 = splat64(a5 as usize as u64);
	let t3 = iota(0u32);
	let t4: R<1> = R([vmulq_u32(t3[0], vdupq_n_u32(176))]);
	let t5: R<1> = R([vmulhiq_u32(t3[0], vdupq_n_u32(176))]);
	let t6 = cat_w(lo(t4), lo(t5));
	let t7 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t6;
	let t8 = cat_w(lo(t7), hi(t7));
	let t9 = splat64(t1 as u64);
	let t10 = splat64(a6 as usize as u64);
	let t11 = splat(a7);
	let t12 = splat(x1);
	res = i89e0db534143f1c2(l, lid0, live, t2, t8, t9, t10, t11, t12);
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37b461257cb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c97a18f7cd0212(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i30ce89e133ba0158(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[1]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = i8662c43f4e55a1aa(l, lid0, live, t16, x3, t17);
		}
		let t18: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t18[0])]);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[1]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t26);
		}
		x5 = R([t19[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			i468a533547b74c1d(l, lid0, t27, a2, 1u32);
			let t30: R<2>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[1]);
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = i8662c43f4e55a1aa(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<1> = R([t30[0]]);
			let t39: R<1> = R([vcltq_u32(t38[0], x2[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], t39[0])]);
			{
				let t41 = splat(1u32);
				let t42: R<1> = R([vaddq_u32(x8[0], t41[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
			let t43: R<1> = R([vbicq_u32(t27[0], t39[0])]);
			{
				x7 = R([vbslq_u32(t43[0], x8[0], x7[0])]);
			}
		}
		let t44: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t45: R<1> = R([vcltq_u32(x6[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = i8662c43f4e55a1aa(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<1> = R([t48[0]]);
			let t57: R<1> = R([vceqq_u32(t56[0], x2[0])]);
			t47 = R([vbslq_u32(t46[0], t57[0], t47[0])]);
		}
		res = R([vbslq_u32(live[0], t47[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `uglycl_gate_run_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9d4602055362e9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_head_window_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica44d562f8ff8d91(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id71d5ce0955b1662(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id71d5ce0955b1662(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6d3d3302685e2d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie455c9b78b38a967(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie455c9b78b38a967(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rl_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica9710b0a36b9977(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie66e47c31f67939d(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = ie66e47c31f67939d(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = iffd8c6d8b107631e(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t19 = i46ba30499d95dd4a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab140079632206c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i114086e47bc78d80(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68: R<1> = R([vcltq_u32(t67[0], x10[0])]);
			t66 = R([vandq_u32(t66[0], t68[0])]);
			if !any(&t66) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t66[0], t71[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t72[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109: R<1> = R([vandq_u32(t66[0], live[0])]);
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t111[0]))]);
	let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
	{
		x13 = 0u32;
		let t114: R<1>;
		let t115 = bits(&t113);
		if t115.count_ones() <= 2 {
			let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t117 = [0u32; 8];
			let mut t118 = t115;
			while t118 != 0 {
				let j = t118.trailing_zeros() as usize;
				t118 &= t118 - 1;
				let t119 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
				t117[j] = t119;
			}
			t114 = core::mem::transmute::<[u32; 8], R<1>>(t117);
		} else {
			t114 = i6cd760f636978dbc(l, lid0, t113, x0);
		}
		x14 = t114;
		let mut t120 = t113;
		loop {
			let t121 = splat(x13);
			let t122: R<1> = R([vcltq_u32(t121[0], x14[0])]);
			t120 = R([vandq_u32(t120[0], t122[0])]);
			if !any(&t120) { break; }
			let t123: R<2>;
			let t124 = bits(&t120);
			if t124.count_ones() <= 2 {
				let t125 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t126 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t127 = [0u32; 16];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], x13);
					let t130: u64 = t129 as u64;
					t127[j] = t130 as u32;
					t127[8 + j] = (t130 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 16], R<2>>(t127);
			} else {
				let t131 = splat(x13);
				t123 = ida10d64194e4ab8c(l, lid0, t120, x0, x1, t131);
			}
			x15 = t123;
			let t132 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t133 = lda_u8(t132, t120);
			let t134 = splat(1u32);
			x16 = R([vceqq_u32(t133[0], t134[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t135 = Z1;
			let t136: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t137: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t138: R<1> = R([x17[0]]);
				t135 = R([vbslq_u32(t136[0], t138[0], t135[0])]);
			}
			{
				let t139: R<1> = R([x15[0]]);
				let t140 = splat(2147483648u32);
				let t141: R<1> = R([veorq_u32(t139[0], t140[0])]);
				t135 = R([vbslq_u32(t137[0], t141[0], t135[0])]);
			}
			x18 = t135;
			let mut t142 = Z1;
			let t143: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t144: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t145 = shr64(x17, 32u64 as u32);
				let t146: R<1> = R([t145[0]]);
				t142 = R([vbslq_u32(t143[0], t146[0], t142[0])]);
			}
			{
				let t147 = Z1;
				t142 = R([vbslq_u32(t144[0], t147[0], t142[0])]);
			}
			x19 = t142;
			let t148 = x0 + splat64(776u64);
			x20 = t148 + splat64(16u32.wrapping_mul(x13) as u64);
			let t149 = addrs_w(x20, t120);
			let t150: R<1>;
			let t151 = bits(&t120);
			if t151.count_ones() <= 2 {
				let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t153 = [0u32; 8];
				let mut t154 = t151;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8);
					t153[j] = t155;
				}
				t150 = core::mem::transmute::<[u32; 8], R<1>>(t153);
			} else {
				t150 = i37864869d0862691(l, lid0, t120, x20);
			}
			let t156: R<1> = R([vcltq_u32(x18[0], t150[0])]);
			let t157: R<1> = R([vandq_u32(t120[0], t156[0])]);
			{
				let t158 = ief8cf77f0f135748(l, lid0, t157, x20, x18);
			}
			let t159 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t160: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t161: R<1>;
			let t162 = bits(&t120);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 16]>(t159);
				let mut t164 = [0u32; 8];
				let mut t165 = t162;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as u64 as usize as *const u8);
					t164[j] = t166;
				}
				t161 = core::mem::transmute::<[u32; 8], R<1>>(t164);
			} else {
				t161 = i37864869d0862691(l, lid0, t120, t159);
			}
			let t167: R<1> = R([vcgtq_u32(x18[0], t161[0])]);
			let t168: R<1> = R([vandq_u32(t120[0], t167[0])]);
			{
				let t169 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t170: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t171 = i44b6f6fa60418a4c(l, lid0, t168, t169, x18);
			}
			let t172 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t173: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t174: R<1>;
			let t175 = bits(&t120);
			if t175.count_ones() <= 2 {
				let t176 = core::mem::transmute::<R<2>, [u32; 16]>(t172);
				let mut t177 = [0u32; 8];
				let mut t178 = t175;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t176[8 + j] as u64) << 32 | t176[j] as u64) as u64 as usize as *const u8);
					t177[j] = t179;
				}
				t174 = core::mem::transmute::<[u32; 8], R<1>>(t177);
			} else {
				t174 = i37864869d0862691(l, lid0, t120, t172);
			}
			let t180: R<1> = R([vcltq_u32(x19[0], t174[0])]);
			let t181: R<1> = R([vandq_u32(t120[0], t180[0])]);
			{
				let t182 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t183: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t184 = ief8cf77f0f135748(l, lid0, t181, t182, x19);
			}
			let t185 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t186: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t187: R<1>;
			let t188 = bits(&t120);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<2>, [u32; 16]>(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t188;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t190);
			} else {
				t187 = i37864869d0862691(l, lid0, t120, t185);
			}
			let t193: R<1> = R([vcgtq_u32(x19[0], t187[0])]);
			let t194: R<1> = R([vandq_u32(t120[0], t193[0])]);
			{
				let t195 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t196: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t197 = i44b6f6fa60418a4c(l, lid0, t194, t195, x19);
			}
			let t198: R<1> = R([vandq_u32(t120[0], live[0])]);
			let t199 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t200 = if3dd915c981a8c52(l, lid0, live, x0);
	let t201: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t202: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t203 = cat_w(t201, t202);
	let t204 = t200 + t203;
	x21 = i71bb1b75f391f696(l, lid0, live, t204, x2);
	let t205: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t206: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t207: R<1> = R([vandq_u32(t205[0], t206[0])]);
	let mut t208 = Z1;
	let t209: R<1> = R([vandq_u32(live[0], t207[0])]);
	let t210: R<1> = R([vbicq_u32(live[0], t207[0])]);
	{
		let t211 = splat(1i32 as u32);
		t208 = R([vbslq_u32(t209[0], t211[0], t208[0])]);
	}
	{
		t208 = R([vbslq_u32(t210[0], t111[0], t208[0])]);
	}
	let t212: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t213: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t214: R<1> = R([vceqq_u32(t213[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(t212[0], t214[0])]);
	let mut t216 = Z1;
	let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
	let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
	{
		let t219 = splat(1i32 as u32);
		t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
	}
	{
		t216 = R([vbslq_u32(t218[0], t111[0], t216[0])]);
	}
	x22 = R([vsubq_u32(t208[0], t216[0])]);
	let t220: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t221: R<1> = R([vandq_u32(live[0], t220[0])]);
	{
		let t222 = x0 + splat64(644u64);
		let t223 = i71bb1b75f391f696(l, lid0, t221, t222, x22);
	}
	let t224 = sx64(x2);
	x23 = x3 * t224;
	let t225 = x0 + splat64(636u64);
	let t226: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t225, t226);
	let t227: R<1> = R([x23[0]]);
	let t228: R<1> = R([vaddq_u32(x24[0], t227[0])]);
	let t229: R<1> = R([vcltq_u32(t228[0], x24[0])]);
	let mut t230 = Z1;
	let t231: R<1> = R([vandq_u32(live[0], t229[0])]);
	let t232: R<1> = R([vbicq_u32(live[0], t229[0])]);
	{
		let t233 = splat(1u32);
		t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
	}
	{
		let t234 = Z1;
		t230 = R([vbslq_u32(t232[0], t234[0], t230[0])]);
	}
	x25 = t230;
	let t235 = x0 + splat64(640u64);
	let t236 = shr64(x23, 32u64 as u32);
	let t237: R<1> = R([t236[0]]);
	let t238: R<1> = R([vaddq_u32(t237[0], x25[0])]);
	let t239 = i71bb1b75f391f696(l, lid0, live, t235, t238);
}

/// `wv_windowed_chain`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icacbdad8549add57(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i6c26bb9a131a7cc4(l, lid0, live, x0, x1, 4294967295u32);
	res = ibd14fec1350702d3(l, lid0, live, x0, t0);
	return res;
}

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb1710e31fa870c1(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb38245571dbff2c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = ie9973d9df5f86198(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}

