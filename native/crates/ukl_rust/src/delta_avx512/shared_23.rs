//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `text_unicode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e0c9f3bfe358cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = splat(a0);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2 = ix_on(live, x2);
	let t3 = ld_u8(a1 as *const u8, t2, 1);
	let t4 = splat(123i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		x3 = R([vaddq_u32(x2[0], t8[0])]);
		x4 = x3;
		loop {
			let t9: R<1> = R([vcltq_u32(x4[0], t0[0])]);
			let t10 = ix_on(live, x4);
			let t11 = ld_u8(a1 as *const u8, t10, 1);
			let t12 = splat(125i32 as u32);
			let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
			if !any(&t15) { break; }
			let t16: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			let t17 = x4;
			x4 = t16;
		}
		let t18: R<1> = R([vcltq_u32(x4[0], t0[0])]);
		let mut t19 = Z1;
		let t20: R<1> = R([vandq_u32(live[0], t18[0])]);
		let t21: R<1> = R([vbicq_u32(live[0], t18[0])]);
		{
			let t22: R<1> = R([vaddq_u32(x4[0], t8[0])]);
			t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
		}
		{
			t19 = R([vbslq_u32(t21[0], x4[0], t19[0])]);
		}
		x5 = t19;
	} else {
		x3 = x2;
		let t23 = splat64(a1 as usize as u64);
		let t24 = ia20f4848a2810d42(l, lid0, live, t23, x2, t0, 4u32);
		x5 = t24;
		x4 = t24;
		let t25 = splat(4294967295u32);
		let t26: R<1> = R([vceqq_u32(x4[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t26[0], live[0])]);
		if any(&t27) {
			res = t25;
			return res;
		}
	}
	let t28 = splat64(a1 as usize as u64);
	x6 = if26bc68000b767d6(l, lid0, live, t28, x3, x4);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(x6[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t30[0], live[0])]);
	if any(&t31) {
		res = t29;
		return res;
	}
	let t32 = splat(55296u32);
	let t33: R<1> = R([vcgeq_u32(x6[0], t32[0])]);
	let t34 = splat(56320u32);
	let t35: R<1> = R([vcltq_u32(x6[0], t34[0])]);
	let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
	let t37 = splat(1u32);
	let t38: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t39: R<1> = R([vcltq_u32(t38[0], t0[0])]);
	let t40: R<1> = R([vandq_u32(t36[0], t39[0])]);
	let t41 = ix_on(live, x5);
	let t42 = ld_u8(a1 as *const u8, t41, 1);
	let t43 = splat(92i32 as u32);
	let t44: R<1> = R([vceqq_u32(t42[0], t43[0])]);
	let t45: R<1> = R([vandq_u32(t40[0], t44[0])]);
	let t46: R<1> = R([vaddq_u32(x5[0], t37[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u8(a1 as *const u8, t47, 1);
	let t49 = splat(117i32 as u32);
	let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([vandq_u32(t45[0], t50[0])]);
	let t52: R<1> = R([vandq_u32(t51[0], live[0])]);
	if any(&t52) {
		let t53 = splat(2u32);
		let t54: R<1> = R([vaddq_u32(x5[0], t53[0])]);
		x7 = ia20f4848a2810d42(l, lid0, live, t28, t54, t0, 4u32);
		let t55: R<1> = R([vceqq_u32(x7[0], t29[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], t29[0], t56[0])]);
		}
		if any(&t58) {
			let t59: R<1> = R([vaddq_u32(x5[0], t53[0])]);
			let t60: R<1>;
			let t61 = bits(&t58);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), a1, t62[j], t63[j]);
					t64[j] = t66;
				}
				t60 = core::mem::transmute::<[u32; 16], R<1>>(t64);
			} else {
				t60 = if26bc68000b767d6(l, lid0, t58, t28, t59, x7);
			}
			t56 = R([vbslq_u32(t58[0], t60[0], t56[0])]);
		}
		x8 = t56;
		let t67: R<1> = R([vcgeq_u32(x8[0], t34[0])]);
		let t68 = splat(57344u32);
		let t69: R<1> = R([vcltq_u32(x8[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(t70[0], live[0])]);
		if any(&t71) {
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t72: R<1> = R([vsubq_u32(x6[0], t32[0])]);
			let t73: R<1> = R([vshlq_u32(t72[0], vdupq_n_s32((10u32 & 31) as i32))]);
			let t74 = splat(65536u32);
			let t75: R<1> = R([vaddq_u32(t74[0], t73[0])]);
			let t76: R<1> = R([vsubq_u32(x8[0], t34[0])]);
			res = R([vaddq_u32(t75[0], t76[0])]);
			return res;
		}
	}
	let t77 = i917c19a67cad7346(l, lid0, live, x6);
	let mut t78 = Z1;
	let t79: R<1> = R([vandq_u32(live[0], t77[0])]);
	let t80: R<1> = R([vbicq_u32(live[0], t77[0])]);
	{
		t78 = R([vbslq_u32(t79[0], x6[0], t78[0])]);
	}
	{
		t78 = R([vbslq_u32(t80[0], t29[0], t78[0])]);
	}
	res = t78;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64eda2be7e4e2e2d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ia2a383a3478511a8(l, lid0, live, x0, x1);
	}
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i651cdee9560b1fbb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 16] {
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = ibd10874c239b7478(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `square_map_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e121468f0c021(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z2;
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<2>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			t12 = R([t13.0, t13.1]);
		} else {
			let t14 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t14, 8);
		}
		x14 = t12;
		let t15 = x14 * x14;
		let t16 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t16 as *mut u32).add(0), Reg2(t15[0], t15[1]));
		} else {
			stj_u64(live, t15, |j| (t16 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6531413071c4047c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1 as u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x2[0], t3[0])]);
	}
	{
		let t6 = Z1;
		t3 = R([vbslq_u32(t5[0], t6[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `consolidate_encruns_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i655c724776d1b671(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_80: u32 = 0;
	let mut x9_88: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = ice8caa1ae42aa2e5(l, lid0, live, t3, t0.as_ptr(), t4);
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

/// `sk_sat_mul`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i656208bb0ca58c3e(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut x2: u64 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.wrapping_shr(32u64 as u32);
	x3 = x0 & 4294967295u64;
	x4 = x1.wrapping_shr(32u64 as u32);
	x5 = x1 & 4294967295u64;
	let mut t0: bool = x2 != 0u64;
	if t0 {
		t0 = x4 != 0u64;
	}
	if t0 {
		res = 18446744073709551615u64;
		return res;
	}
	x6 = x2.wrapping_mul(x5).wrapping_add(x3.wrapping_mul(x4));
	if ((x6) > (4294967295u64)) {
		res = 18446744073709551615u64;
		return res;
	}
	x7 = x3.wrapping_mul(x5);
	x8 = x7.wrapping_add(x6.wrapping_shl(32u64 as u32));
	let t1: u64;
	if ((x8) < (x7)) {
		t1 = 18446744073709551615u64;
	} else {
		t1 = x8;
	}
	res = t1;
	return res;
}

/// `i128_top`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i657546445d0f8f16(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65bfa0175d23efec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i86173b322fc9a2a3(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66030a5aa182462d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6: R<1> = R([vcgeq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = Z1;
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(t12[0], t14[0])]);
		let t16 = words1(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<1> = R([t13[0]]);
		let t18 = t10 + cat_w(t17, Z1);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<1> = R([vceqzq_u32(t20[0])]);
		let t22 = splat(92u32);
		let t23: R<1> = R([vcneq_u32(x3[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t21[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27: R<1> = R([vcltq_u32(x3[0], t26[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t14[0], t28[0])]);
			}
			{
				let t31 = splat(224u32);
				let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
				let mut t33 = Z1;
				let t34: R<1> = R([vandq_u32(t30[0], t32[0])]);
				let t35: R<1> = R([vbicq_u32(t30[0], t32[0])]);
				{
					let t36 = splat(2u32);
					t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
				}
				{
					let t37 = splat(240u32);
					let t38: R<1> = R([vcltq_u32(x3[0], t37[0])]);
					let mut t39 = Z1;
					let t40: R<1> = R([vandq_u32(t35[0], t38[0])]);
					let t41: R<1> = R([vbicq_u32(t35[0], t38[0])]);
					{
						let t42 = splat(3u32);
						t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
					}
					{
						let t43 = splat(4u32);
						t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
					}
					t33 = R([vbslq_u32(t35[0], t39[0], t33[0])]);
				}
				t28 = R([vbslq_u32(t30[0], t33[0], t28[0])]);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words1(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48: R<1> = R([vcltq_u32(t47[0], x4[0])]);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53: R<1> = R([vcltq_u32(t50[0], t52[0])]);
				let t54: R<1> = R([vandq_u32(t48[0], t53[0])]);
				t46 = R([vandq_u32(t46[0], t54[0])]);
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62: R<1> = R([vaddq_u32(t60[0], t14[0])]);
				let t63 = words1(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<1> = R([t61[0]]);
				let t65 = t58 + cat_w(t64, Z1);
				let t66 = lda_u8(t65, t46);
				let t67: R<1> = R([vshlq_u32(t66[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t68: R<1> = R([vorrq_u32(t56[0], t67[0])]);
				let t69 = words1(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t25[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76: R<1> = R([vcgeq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i9b105ead89b217ab(l, lid0, 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t78 = iffd6f69c934f0972(l, lid0, t77, t22, x2b, x2i);
				}
				res = R([vbslq_u32(t77[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88: R<1> = R([vaddq_u32(t86[0], t14[0])]);
				let t89 = words1(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<1> = R([t87[0]]);
				let t91 = t84 + cat_w(t90, Z1);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6)]);
				let t93: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[0])]);
				let t94: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[0])]);
				let t95: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[0])]);
				let t96: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[0])]);
				let t97: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[0])]);
				let t98: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t97[0])]);
				let t99 = t98;
				't100: {
					let t101: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], Z))]);
					if any(&t101) {
						let t102: R<1>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 16];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = i9b105ead89b217ab(l, lid0, 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = core::mem::transmute::<[u32; 16], R<1>>(t104);
						} else {
							let t107 = splat(34u32);
							t102 = iffd6f69c934f0972(l, lid0, t101, t107, x2b, x2i);
						}
						res = R([vbslq_u32(t101[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t101[0])]);
					}
					let t108: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(1)))]);
					if any(&t108) {
						let t109: R<1>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 16];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = i9b105ead89b217ab(l, lid0, 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
						} else {
							t109 = iffd6f69c934f0972(l, lid0, t108, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t108[0], t109[0], res[0])]);
						live = R([vbicq_u32(live[0], t108[0])]);
					}
					let t114: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(2)))]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 16];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i9b105ead89b217ab(l, lid0, 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = splat(10u32);
							t115 = iffd6f69c934f0972(l, lid0, t114, t120, x2b, x2i);
						}
						res = R([vbslq_u32(t114[0], t115[0], res[0])]);
						live = R([vbicq_u32(live[0], t114[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(3)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 16];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = i9b105ead89b217ab(l, lid0, 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t124);
						} else {
							let t127 = splat(9u32);
							t122 = iffd6f69c934f0972(l, lid0, t121, t127, x2b, x2i);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t128: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(4)))]);
					if any(&t128) {
						let t129: R<1>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 16];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = i9b105ead89b217ab(l, lid0, 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 16], R<1>>(t131);
						} else {
							let t134 = splat(13u32);
							t129 = iffd6f69c934f0972(l, lid0, t128, t134, x2b, x2i);
						}
						res = R([vbslq_u32(t128[0], t129[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
					let t135: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(5)))]);
					if any(&t135) {
						let t136: R<1>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 16];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i7e8ff1caf6def2b8(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t136 = i7c76c7b0229cf34c(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = R([vbslq_u32(t135[0], t136[0], x7[0])]);
						let t141 = splat(4294967295u32);
						let t142: R<1> = R([vceqq_u32(x7[0], t141[0])]);
						let mut t143 = Z1;
						let t144: R<1> = R([vandq_u32(t135[0], t142[0])]);
						let t145: R<1> = R([vbicq_u32(t135[0], t142[0])]);
						{
							t143 = R([vbslq_u32(t144[0], t141[0], t143[0])]);
						}
						if any(&t145) {
							let t146: R<1>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t149 = [0u32; 16];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = i9b105ead89b217ab(l, lid0, t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
							} else {
								t146 = iffd6f69c934f0972(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = R([vbslq_u32(t145[0], t146[0], t143[0])]);
						}
						res = R([vbslq_u32(t135[0], t143[0], res[0])]);
						live = R([vbicq_u32(live[0], t135[0])]);
					}
					let t152: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(6)))]);
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156: R<1> = R([vsubq_u32(t154[0], t14[0])]);
						let t157 = words1(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<1>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 16];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = i9b105ead89b217ab(l, lid0, 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
						} else {
							t158 = iffd6f69c934f0972(l, lid0, t152, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t152[0], t158[0], res[0])]);
						live = R([vbicq_u32(live[0], t152[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i662b0223043f9759(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ic75f83983a7ac625(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ic75f83983a7ac625(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `wave_head_claim_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6636af83f70bea1f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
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
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i71571d4eb1978dfc(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i71571d4eb1978dfc(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i663b60850fb70bed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = id47e4bae4f3c2c62(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		ie9fbaa3683968a17(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `k0_pass_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6669f8c4aadafebc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t11.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t12.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t13.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t14.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t20 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t22 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t34 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t38 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t40 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t44 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t43, (t44.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t47.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t48.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t49.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t50.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t51.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t52.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t53.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t54.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t55.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t56 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t56.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t57.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t58 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t58.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t59 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t59.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t60 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t60.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t61 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t61.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t62 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t62.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t63 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t63.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t64 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t64.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t65 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t65.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t66 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t66.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t67 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t67.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t68 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t68.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t69 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t69.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t70 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t70.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t71 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t71.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t72 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t72.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t73 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t73.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t74 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t74.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t75 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t75.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t76 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t76.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t77 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t78 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t77, (t78.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t79 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t79.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t80 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t80.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t81 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t81.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t82 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t82.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t83 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t83.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t84 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t84.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t85 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t85.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t86 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t86.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t87 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t87.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t88 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t88.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t89 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t89.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t90 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t90.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t91 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t91.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t92 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t92.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t93 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t93.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t94 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t94.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t95 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t95.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t96 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t96.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t97 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t97.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t98 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t98.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t99 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t99.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t100 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t100.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t101 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t101.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t102 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t102.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t103 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t103.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t104 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t104.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t105 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t105.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t106 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t106.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t107 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t107.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t108 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t108.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t109 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t109.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t110 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t110.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t111 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t112 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t111, (t112.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t113 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t113.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t114 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t114.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t115 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t115.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t116 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t116.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t117 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t117.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t118 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t118.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t119 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t119.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t120 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t120.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t121 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t121.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t122 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t122.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t123 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t123.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t124 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t124.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t125 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t125.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t126 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t126.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t127 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t127.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t128 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t128.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t129 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t129.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t130 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t130.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t131 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t131.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t132 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t132.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t133 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t133.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t134 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t134.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t135 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t135.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t136 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t136.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t137 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t137.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t138 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t138.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t139 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t139.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t140 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t140.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t141 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t141.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t142 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t142.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t143 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t143.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t144 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t144.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t145 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t146 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t145, (t146.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t147 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t147.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t148 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t148.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t149 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t149.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t150 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t150.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t151 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t151.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t152 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t152.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t153 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t153.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t154 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t154.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t155 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t155.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t156 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t156.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t157 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t157.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t158 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t158.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t159 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t159.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t160 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t160.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t161 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t161.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t162 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t162.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t163 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t163.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t164 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t164.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t165 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t165.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t166 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t166.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t167 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t167.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t168 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t168.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t169 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t169.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t170 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t170.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t171 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t171.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t172 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t172.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t173 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t173.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t174 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t174.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t175 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t175.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t176 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t176.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t177 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t177.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t178 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t178.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t179 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t180 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t179, (t180.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t181 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t181.wrapping_add(344usize) as *mut u32).write_unaligned(3u32);
			let t182 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t183 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t184 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t184.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t185 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t185.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t186 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t186.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t187 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t187.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t188 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t188.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t189 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t189.wrapping_add(376usize) as *mut u32).write_unaligned(65536u32);
			let t190 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t190.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t191 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t191.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t192 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t192.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t193 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t193.wrapping_add(392usize) as *mut u32).write_unaligned(131328u32);
			let t194 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t194.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t195 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t195.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t196 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t196.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t197 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t197.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t198 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t198.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t199 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t199.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t200 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t200.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t201 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t201.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t202 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t202.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t203 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t203.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t204 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t204.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t205 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t205.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t206 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t206.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t207 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t207.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t208 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t208.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t209 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t209.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t210 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t210.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t211 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t211.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t212 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t212.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t213 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t214 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t213, (t214.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t215 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t215.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t216 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t216.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t217 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t217.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t218 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t218.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t219 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t219.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t220 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t220.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t221 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t221.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t222 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t222.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t223 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t223.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t224 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t224.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t225 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t225.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t226 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t226.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t227 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t227.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t228 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t228.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t229 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t229.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t230 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t230.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t231 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t231.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t232 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t232.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t233 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t233.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t234 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t234.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t235 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t235.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t236 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t236.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t237 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t237.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t238 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t238.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t239 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t239.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t240 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t240.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t241 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t241.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t242 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t242.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t243 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t243.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t244 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t244.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t245 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t245.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t246 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t246.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t247 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t248 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t247, (t248.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t249 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t249.wrapping_add(344usize) as *mut u32).write_unaligned(2u32);
			let t250 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t250.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t251 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t251.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t252 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t252.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t253 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t253.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t254 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t254.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t255 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t255.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t256 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t256.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t257 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t257.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t258 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t258.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t259 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t259.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t260 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t260.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t261 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t261.wrapping_add(392usize) as *mut u32).write_unaligned(256u32);
			let t262 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t262.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t263 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t263.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t264 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t264.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t265 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t265.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t266 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t266.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t267 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t267.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t268 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t268.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t269 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t269.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t270 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t270.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t271 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t271.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t272 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t272.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t273 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t273.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t274 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t274.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t275 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t275.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t276 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t276.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t277 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t277.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t278 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t278.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t279 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t279.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t280 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t280.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t281 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t282 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t281, (t282.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((8u32) as u32)) & (1u32))) != 0) {
			let t283 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t283.wrapping_add(344usize) as *mut u32).write_unaligned(6u32);
			let t284 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t284.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t285 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t285.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t286 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t286.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t287 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t287.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t288 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t288.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t289 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t289.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t290 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t290.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t291 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t291.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t292 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t292.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t293 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t293.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t294 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t294.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t295 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t295.wrapping_add(392usize) as *mut u32).write_unaligned(50462976u32);
			let t296 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t296.wrapping_add(396usize) as *mut u32).write_unaligned(1284u32);
			let t297 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t297.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t298 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t298.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t299 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t299.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t300 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t300.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t301 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t301.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t302 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t302.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t303 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t303.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t304 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t304.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t305 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t305.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t306 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t306.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t307 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t307.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t308 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t308.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t309 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t309.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t310 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t310.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t311 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t311.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t312 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t312.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t313 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t313.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t314 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t314.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t315 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t316 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t315, (t316.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `probe_cmp_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i668ef271f2701756(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = x0 + splat64(16u64);
	let t1 = i6f93f05bd9060bb2(l, lid0, live, x0, x1);
	res = id34d0f5b86bfe8ee(l, lid0, live, x0, t0, t1, x2);
	return res;
}

/// `chains_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66b479a2b845a1a9(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [[0u8; 208]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let [mut x13, mut x17] = [Z1; 2];
	let [mut x14, mut x15] = [Z2; 2];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(24u32).wrapping_add(2560u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 11u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
			x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = Z1;
			x13 = t17;
			let t18 = i2808d25ae45363b9(l, lid0, live, t16.as_ptr(), t0);
			let t19 = splat(4294967295u32);
			let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			if any(&t21) {
				let t22 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t23 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				x14 = i35c2d45e0abb7129(l, lid0, t21, t22, t23, t0, t17);
				let t24 = splat64((t16.as_ptr() as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((t16.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned());
				let t26 = splat(1u32);
				x15 = i35c2d45e0abb7129(l, lid0, t21, t24, t25, t0, t26);
				let t27 = i9e732bb0c433a34c(l, lid0, t21, t16.as_ptr(), x14, x15);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
				for j in 0..16 { if t28[j] != 0 { core::ptr::copy(((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x17 = i73db4e1a9f328985(l, lid0, t21, x16.as_mut_ptr() as *const u8, 0u32);
				let mut t29 = t21;
				loop {
					let t30: R<1> = R([vcneq_u32(x17[0], t19[0])]);
					t29 = R([vandq_u32(t29[0], t30[0])]);
					if !any(&t29) { break; }
					let t31 = splat64(x12 as usize as u64);
					let t32 = ibb1f684c5def415d(l, lid0, t29, t16.as_ptr(), t31, x17);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						t33 = R([vbslq_u32(t34[0], t26[0], t33[0])]);
					}
					{
						t33 = R([vbslq_u32(t35[0], t17[0], t33[0])]);
					}
					let t36: R<1> = R([vaddq_u32(x13[0], t33[0])]);
					x13 = R([vbslq_u32(t29[0], t36[0], x13[0])]);
					let t37: R<1> = R([vandq_u32(t29[0], live[0])]);
					x17 = i73db4e1a9f328985(l, lid0, t37, x16.as_mut_ptr() as *const u8, 0u32);
				}
			}
			let t38: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(24u32).wrapping_add(2560u32).wrapping_add(16u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(24u32))]);
			let t39 = words1(t38);
			stj_u32(live, x13, |j| (x12 as *mut u8).add(t39[j] as usize * 1));
		}
	}
}

/// `ch_rules`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66cbcdea38c251b5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = i79a67b89af92e6ed(l, lid0, live, arg0, t2);
	}
	res = t1;
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6703dce0e501dc3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x5 = i096e30986a79374c(l, lid0, live, x0, t0, 4u32);
	x6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x5 == 4294967295u32;
	if !t1 {
		t1 = x5.checked_div(8u32).unwrap_or(0) != x3;
	}
	if t1 {
		res = 4294967295u32;
		return res;
	}
	let t2: i32;
	if ((x4) == (4u32)) {
		let mut t3: bool = x6 == 5u32;
		if !t3 {
			t3 = x6 == 6u32;
		}
		let mut t4: bool = t3;
		if !t4 {
			t4 = x6 == 7u32;
		}
		t2 = t4 as i32;
	} else {
		let mut t5: bool = x4 == 3u32;
		if t5 {
			t5 = x6 == 0u32;
		}
		let mut t6: bool = t5;
		if t6 {
			t6 = (x1.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
		}
		t2 = t6 as i32;
	}
	x7 = t2 != 0;
	let t7: u32;
	if x7 {
		t7 = x5.checked_rem(8u32).unwrap_or(0);
	} else {
		t7 = 4294967295u32;
	}
	res = t7;
	return res;
}

/// `delta_key_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

