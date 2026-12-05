//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `named_blocks_named_blocks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9999e3497c349b3b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let [mut x19, mut x20, mut x25, mut x26, mut x27, mut x28, mut x32, mut x29_0, mut x30_0, mut x29_4, mut x30_4] = [Z1; 11];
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
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	x15_32 = (arg2.wrapping_add(32) as *const u32).read_unaligned();
	x15_36 = (arg2.wrapping_add(36) as *const u32).read_unaligned();
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z1;
	x19 = t15;
	x20 = t15;
	x21 = 0u32;
	x22 = iee0e3351c6cb8711(l, lid0, splat(u32::MAX), arg0, x18);
	loop {
		if !(x21 < x22) { break; }
		x23 = x9.wrapping_add(x21);
		for j in 0..8 { { core::ptr::write_bytes(((x24.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(12)) as *mut u8, 0, 12); } }
		let t16 = iota(0u32);
		let t17 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8) as *mut u8).add(t17[j] as usize * 12));
		let t18 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t18[j] as usize * 12));
		let t19 = words1(t16);
		stjf_u32(t15, |j| ((x24.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t19[j] as usize * 12));
		x25 = t15;
		let t20 = iota(x23);
		let t21 = splat(x22);
		let t22: R<1> = R([vcltq_u32(t20[0], t21[0])]);
		let mut t23: R<1> = t22;
		if any(&t22) {
			let t24 = splat64(arg0 as usize as u64);
			let t25 = splat(x18);
			let t26 = ieedd5193a72b7b26(l, lid0, t22, t24, t25, t20);
			t23 = R([vbslq_u32(t22[0], t26[0], t23[0])]);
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
			let t28 = iabab3648799affb6(l, lid0, x26, arg0, t27.as_ptr(), t20, x24.as_mut_ptr() as *const u8, 0u32);
			x25 = R([vbslq_u32(x26[0], t28[0], x25[0])]);
		}
		let t29 = splat(1u32);
		let t30: R<1> = R([vandq_u32(x25[0], t29[0])]);
		let t31: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))]);
		let t32: R<1> = R([vandq_u32(t31[0], t29[0])]);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((2u32 & 31) as i32)))]);
		let t35: R<1> = R([vandq_u32(t34[0], t29[0])]);
		x27 = R([vaddq_u32(t33[0], t35[0])]);
		let t36 = splat(3u32);
		let t37: R<1> = R([vandq_u32(x25[0], t36[0])]);
		let t38: R<1> = R([vcneq_u32(t37[0], t36[0])]);
		x28 = R([vandq_u32(x26[0], t38[0])]);
		let t39 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		x29_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t16, 8);
		x29_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		let mut t40 = Z1;
		let t41: R<1> = R([vmvnq_u32(x28[0])]);
		{
			t40 = R([vbslq_u32(x28[0], t29[0], t40[0])]);
		}
		{
			t40 = R([vbslq_u32(t41[0], t15[0], t40[0])]);
		}
		let t42 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		x30_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t16, 8);
		x30_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t16, 8);
		x31 = 0u32;
		x32 = t15;
		loop {
			if !(x31 < 3u32) { break; }
			let t43: R<1> = R([vshlq_u32(x25[0], vnegq_s32(vdupq_n_s32((x31 & 31) as i32)))]);
			let t44: R<1> = R([vandq_u32(t43[0], t29[0])]);
			let t45: R<1> = R([vcneq_u32(t44[0], t15[0])]);
			if any(&t45) {
				let t46: R<1> = R([vaddq_u32(x19[0], x29_0[0])]);
				let t47 = x32;
				x32 = R([vsubq_u32(x32[0], t45[0])]);
				let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
				let t49 = ix_on(t45, t16);
				let t50 = ld_u32((x24.as_mut_ptr() as *const u8).wrapping_add((x31 as u64).wrapping_mul(4u64) as usize) as *const u8, t49, 12);
				let t51 = bits(&t45);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x16, t52[j], ((t53[j] as usize).wrapping_mul(1) as u64) as i64);
					}
				} else {
					let t55 = cat_w(lo(t50), Z1);
					idd78f41517331159(l, lid0, t45, x16, t48, t55);
				}
			}
			let t56 = x31;
			x31 = x31.wrapping_add(1u32);
		}
		if any(&x28) {
			let t57: R<1> = R([vaddq_u32(x20[0], x30_0[0])]);
			let t58 = splat64(arg0 as usize as u64);
			let t59 = splat(x18);
			let t60 = splat(x15_20);
			let t61 = ie26c776c012e6ba3(l, lid0, x28, t58, t59, t20, t60);
			let t62 = bits(&x28);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t57);
				let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let mut t65 = t62;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					i80ebbc824f838156(l, lid0, splat(u32::MAX), x17, t63[j], ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
				}
			} else {
				idd78f41517331159(l, lid0, x28, x17, t57, t61);
			}
		}
		x19 = R([vaddq_u32(x19[0], x29_4[0])]);
		x20 = R([vaddq_u32(x20[0], x30_4[0])]);
		x21 = x21.wrapping_add(x10);
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t66 = if4f1923ae23a554f(l, lid0, x16, x19, x9, x10, arg8);
	let t67 = if4f1923ae23a554f(l, lid0, x17, x20, x9, x10, arg8);
}

/// `merge_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99a9b593118a673c(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_44);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_44);
	return res;
}

/// `enc_sizes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ba57168d0dc66d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 248] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: u64 = (x0.wrapping_add(40usize) as *const u64).read_unaligned();
    let a4: i64 = (x0.wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned();
    let a5: u32 = (x0.wrapping_add(80usize) as *const u32).read_unaligned();
    let a6: i64 = (x0.wrapping_add(16usize) as *const i64).read_unaligned();
    let a7: u64 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
	let mut x2 = [0u8; 248];
	let mut x3: u32 = 0;
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x4_0: u64 = 0;
	let mut x4_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 248] = [0u8; 248];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 88); }
	let mut t0: bool = a0 == 0u32;
	if !t0 {
		t0 = a1 == a2;
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut bool).write_unaligned(t0);
	let t1: i64;
	if ((a0) == (0u32)) {
		t1 = 0i64;
	} else {
		t1 = a1;
	}
	let t2 = id5b56aa1e377c4f9(l, lid0, live, a0, t1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u8, 64); }
	if ((x2.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const bool).read_unaligned() {
		res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
		return res;
	}
	x3 = a0;
	let t3 = i06f9887af9339b8b(l, lid0, live, x0.wrapping_add(56usize), x0.wrapping_add(40usize));
	x4_0 = (t3.as_ptr() as *const u64).read_unaligned();
	x4_8 = (t3.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = (a3 as i64).wrapping_shr(63i64 as u32) == a4;
	((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(!0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(64u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(0i64);
	let mut t4: bool = x4_8 == 0i64;
	if t4 {
		t4 = x5;
	}
	if t4 {
		let t5 = i8e8c8f05a0dfba13(l, lid0, live, x4_0);
		((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u32).write_unaligned(t5);
		let t6 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const u32).read_unaligned());
		((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u64).write_unaligned(t6);
		((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut i64).write_unaligned(a3 as i64);
	}
	let t7 = i8e8c8f05a0dfba13(l, lid0, live, (a2 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(t7);
	let t8 = i0923fb02808295b1(l, lid0, live, x3 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u64).write_unaligned(t8);
	let t9 = i8e8c8f05a0dfba13(l, lid0, live, x3 as u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(t9);
	let t10: u64;
	if ((a5) > (x1)) {
		t10 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t10 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u64).write_unaligned(t10);
	let t11: u64;
	if ((a5) > (x1)) {
		t11 = (!0u64).checked_div(4u64).unwrap_or(0);
	} else {
		t11 = i0923fb02808295b1(l, lid0, live, a5 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *const u32).read_unaligned());
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *mut u64).write_unaligned(t11);
	x6 = x3.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
	let t12 = i8e8c8f05a0dfba13(l, lid0, live, (a6 as u64).wrapping_sub(a1 as u64));
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(t12);
	let t13 = i8e8c8f05a0dfba13(l, lid0, live, a7);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(7u32.wrapping_add(t13));
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u64).write_unaligned(a7.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
	let t14 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *const u32).read_unaligned());
	let t15 = i0923fb02808295b1(l, lid0, live, x6 as u64, ((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u64).write_unaligned(t14.wrapping_add(t15));
	x7 = ((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *const u64).read_unaligned();
	let t16: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned())) < (x7)) {
		t16 = ((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(208usize) as *const u64).read_unaligned());
	} else {
		t16 = x7;
	}
	x7 = t16;
	let t17: u64;
	if ((((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned()) < (x7)) {
		t17 = ((x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *const u64).read_unaligned();
	} else {
		t17 = x7;
	}
	x7 = t17;
	let t18: u64;
	if (((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned()).wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned())) < (x7)) {
		t18 = ((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u64).read_unaligned().wrapping_add(((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *const u64).read_unaligned());
	} else {
		t18 = x7;
	}
	x7 = t18;
	((x2.as_mut_ptr() as *const u8).wrapping_add(240usize) as *mut u64).write_unaligned(x7);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 248]).read_unaligned();
	return res;
}

/// `tot_b`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99c9e386671eeeeb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(128u32));
	return res;
}

/// `wave_gate_gate_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99cd0a859286c39c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z1; 5];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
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
		let mut t11 = live;
		let mut t12 = Z1;
		loop {
			let mut t13 = Z1;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<2>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = core::mem::transmute::<[u32; 16], R<2>>(t17);
				} else {
					let t21 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<1>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = i95883d5f5c3defea(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
				} else {
					t22 = i48d9789a765007c4(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29: R<1> = R([vmulq_u32(t28[0], t22[0])]);
				let t30 = splat(384u32);
				let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
				let t32 = cat_w(lo(t31), Z1);
				let t33 = i74908a7f52f26a19(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t34) {
					let t35: R<2>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = core::mem::transmute::<[u32; 16], R<2>>(t37);
					} else {
						let t41 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z1;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
				}
			}
			let t44: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
			if any(&t44) {
				let t45: R<2>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = core::mem::transmute::<[u32; 16], R<2>>(t47);
				} else {
					let t51 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<2>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
				} else {
					let t59 = i23fa898e87babca6(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z1;
				let t65: R<1> = R([vceqq_u32(t63[0], t64[0])]);
				let t66: R<1> = R([vbicq_u32(t11[0], t65[0])]);
				let mut t67: R<1> = t65;
				if any(&t66) {
					let t68 = x14 + splat64(356u64);
					let t69: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
					let t70 = ldj_u32(|j| (t69[j] as *const u8) as *const u8);
					let t71: R<1> = R([vcneq_u32(t70[0], t64[0])]);
					t67 = R([vbslq_u32(t66[0], t71[0], t67[0])]);
				}
				let t72: R<1> = R([vandq_u32(t67[0], t11[0])]);
				if any(&t72) {
					t12 = R([vorrq_u32(t12[0], t11[0])]);
				}
				let t73: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
				if any(&t73) {
					let t74 = x14 + splat64(324u64);
					let t75: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t76 = ldj_u32(|j| (t75[j] as *const u8) as *const u8);
					let t77: R<1> = R([vcneq_u32(t76[0], t64[0])]);
					let t78: R<1> = R([vandq_u32(t77[0], t11[0])]);
					if any(&t78) {
						let t79 = x14 + splat64(356u64);
						let t80: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t81 = splat(1u32);
						sta_u32(t79, t11, t81);
						t12 = R([vorrq_u32(t12[0], t11[0])]);
					}
					let t82: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
					if any(&t82) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't83: loop {
							if !(x17 < 8u32) { break; }
							't84: {
								let t85: R<1>;
								let t86 = bits(&t11);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x13);
									let mut t88 = [0u32; 8];
									let mut t89 = t86;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t88[j] = if t90 { u32::MAX } else { 0 };
									}
									t85 = core::mem::transmute::<[u32; 8], R<1>>(t88);
								} else {
									let t91 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t85 = i34384edc517d1117(l, lid0, t11, x13, t91);
								}
								let t92: R<1> = R([vmvnq_u32(t85[0])]);
								let t93: R<1> = R([vandq_u32(t92[0], t11[0])]);
								if any(&t93) {
									break 't84;
								}
								let t94: R<2>;
								let t95 = bits(&t11);
								if t95.count_ones() <= 2 {
									let mut t96 = [0u32; 16];
									let mut t97 = t95;
									while t97 != 0 {
										let j = t97.trailing_zeros() as usize;
										t97 &= t97 - 1;
										let t98: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t99 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t98);
										let t100: u64 = t99 as usize as u64;
										t96[j] = t100 as u32;
										t96[8 + j] = (t100 >> 32) as u32;
									}
									t94 = core::mem::transmute::<[u32; 16], R<2>>(t96);
								} else {
									let t101: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t102 = i23fa898e87babca6(l, lid0, t11, arg0, t101);
									t94 = splat64(t102 as usize as u64);
								}
								x18 = t94;
								let t103 = addrs_w(x18, t11);
								let t104: R<1>;
								let t105 = bits(&t11);
								if t105.count_ones() <= 2 {
									let t106 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
									let mut t107 = [0u32; 8];
									let mut t108 = t105;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
										t107[j] = if t109 { u32::MAX } else { 0 };
									}
									t104 = core::mem::transmute::<[u32; 8], R<1>>(t107);
								} else {
									t104 = i4b7806d9e7fd4f05(l, lid0, t11, x18);
								}
								x19 = t104;
								let mut t110 = Z1;
								let t111: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t112: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								if any(&t111) {
									let t113: R<1>;
									let t114 = bits(&t111);
									if t114.count_ones() <= 2 {
										let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
										let mut t116 = [0u32; 8];
										let mut t117 = t114;
										while t117 != 0 {
											let j = t117.trailing_zeros() as usize;
											t117 &= t117 - 1;
											let t118 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
											t116[j] = t118;
										}
										t113 = core::mem::transmute::<[u32; 8], R<1>>(t116);
									} else {
										t113 = ifffd04008e69d207(l, lid0, t111, x18);
									}
									t110 = R([vbslq_u32(t111[0], t113[0], t110[0])]);
								}
								{
									t110 = R([vbslq_u32(t112[0], t64[0], t110[0])]);
								}
								x20 = t110;
								let mut t119 = Z1;
								let t120: R<1> = R([vandq_u32(t11[0], x19[0])]);
								let t121: R<1> = R([vbicq_u32(t11[0], x19[0])]);
								{
									let t122 = x18 + splat64(340u64);
									let t123: [usize; 8] = core::array::from_fn(|j| t103[j].wrapping_add(340u64 as u64 as usize));
									let t124 = ldj_u32(|j| (t123[j] as *const u8) as *const u8);
									t119 = R([vbslq_u32(t120[0], t124[0], t119[0])]);
								}
								{
									t119 = R([vbslq_u32(t121[0], t64[0], t119[0])]);
								}
								x21 = t119;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t125 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t126: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t126[j] as *const u8) as *const u8);
								let t127: R<1> = R([vcgtq_u32(x21[0], t64[0])]);
								let t128: R<1> = R([vandq_u32(t127[0], t11[0])]);
								if any(&t128) {
									x16 = 1i32 != 0;
								}
								let t129: R<1> = R([vcgtq_u32(x20[0], x23[0])]);
								let t130: R<1> = R([vandq_u32(t129[0], t11[0])]);
								if any(&t130) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t131 = x14 + splat64(x22 as u64);
									let t132: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t131, t11, x23);
									let t133 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t134: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t133, t11, x20);
								}
							}
							let t135 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = R([vorrq_u32(t12[0], t11[0])]);
						}
						let t136: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
						if any(&t136) {
							if x16 {
								let t137 = x14 + splat64(356u64);
								let t138: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t139 = splat(2u32);
								sta_u32(t137, t11, t139);
								t12 = R([vorrq_u32(t12[0], t11[0])]);
							}
							let t140: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
							if any(&t140) {
								let t141 = x14 + splat64(364u64);
								let t142: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t143 = ldj_u32(|j| (t142[j] as *const u8) as *const u8);
								let t144 = splat(1u32);
								let t145: R<1> = R([vceqq_u32(t143[0], t144[0])]);
								let t146: R<1> = R([vandq_u32(t145[0], t11[0])]);
								if any(&t146) {
									let t147 = x14 + splat64(372u64);
									let t148: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t148[j] as *const u8) as *const u8);
									let t149 = x14 + splat64(372u64);
									let t150: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t149, t11, t64);
									let t151: R<1> = R([vcneq_u32(x24[0], t64[0])]);
									let t152: R<1> = R([vandq_u32(t151[0], t11[0])]);
									if any(&t152) {
										let t153 = splat(4294967295u32);
										let t154: R<1> = R([vsubq_u32(t153[0], x24[0])]);
										let t155 = x14 + splat64(368u64);
										let t156: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t155, t11, t154);
									} else {
										let t157 = x14 + splat64(364u64);
										let t158: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t159 = splat(2u32);
										sta_u32(t157, t11, t159);
									}
								} else {
									let t160 = x14 + splat64(364u64);
									let t161: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t160, t11, t64);
									if !(x15) {
										let t162 = x14 + splat64(356u64);
										let t163: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t162, t11, t144);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
								}
								let t164: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
								if any(&t164) {
									let t165 = x14 + splat64(352u64);
									let t166: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t167 = ldj_u32(|j| (t166[j] as *const u8) as *const u8);
									let t168 = splat(1024u32);
									let t169: R<1> = R([vcgeq_u32(t167[0], t168[0])]);
									let t170: R<1> = R([vandq_u32(t169[0], t11[0])]);
									if any(&t170) {
										let t171 = x14 + splat64(356u64);
										let t172: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t171, t11, t144);
										ia4197ab82e416702(l, lid0, t11, x14, arg5, 6u32);
										t12 = R([vorrq_u32(t12[0], t11[0])]);
									}
									let t173: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t13[0])]);
									if any(&t173) {
										let t174 = x14 + splat64(352u64);
										let t175: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t176 = ldj_u32(|j| (t175[j] as *const u8) as *const u8);
										let t177: R<1> = R([vaddq_u32(t176[0], t144[0])]);
										let t178 = x14 + splat64(352u64);
										let t179: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t178, t11, t177);
									}
								}
							}
						}
					}
				}
			}
			t11 = R([vbicq_u32(t11[0], t12[0])]);
			if any(&t11) {
				let t180 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = R([vandq_u32(t11[0], t180[0])]);
			}
			if !any(&t11) { break; }
		}
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t181: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t181 {
				t181 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t182: u32;
			if t181 {
				t182 = 1u32;
			} else {
				t182 = 0u32;
			}
			let t183 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t183.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t182);
		}
	}
}

/// `wv_crows`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d65954ff583573(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: i64 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() as i64;
	x3 = x2.wrapping_add(((x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x1).wrapping_add(1u32))) as u64) as usize) as *const u32).read_unaligned() as i32) as i64);
	if ((x2) == (x3)) {
		res = 0u32;
		return res;
	}
	let t0: u32;
	if ((x2) > (0i64)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	let t1: u32;
	if ((x3) > (0i64)) {
		t1 = 1u32;
	} else {
		t1 = 0u32;
	}
	res = t0.wrapping_add(t1);
	return res;
}

/// `ch_negates_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a319e0cfdc7f1d1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = ie379a9c3103ba1c0(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = ia9c9c3aa8c1e0cc8(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a821bfbf336214e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 200);
	i7027bd2a5f43b330(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 200);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 200);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 200);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 200);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i8662c43f4e55a1aa(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 200);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 200);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 200);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t47 = i22e1dc45614ecf98(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 200);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 200);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t66);
				} else {
					t61 = i87ee83fcd475e0d9(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `docs_of_docs_of_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a9e9f2b2c80da33(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aa343a4bf4e737c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 8];
			let mut t14y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), t13[r]); }
			for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 8];
			let mut t17y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(8 * r), t16[r]); }
			for j in 0..8 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i59cd80ad08d379e9(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 8];
					let mut t21y = [0u32; 8];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(8 * r), t20[r]); }
					for j in 0..8 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 8];
						let mut t26y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(8 * r), t25[r]); }
						for j in 0..8 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 8];
						let mut t34y = [0u32; 8];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(8 * r), t33[r]); }
						for j in 0..8 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(480u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `enc_end_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9aadf7d144cc37b5(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = (x0 as u64).wrapping_mul(64u64).wrapping_add(63u64).checked_div(x1 as u64).unwrap_or(0).wrapping_add(1u64);
	let t0: u32;
	if ((x3) < (((x2) as u64))) {
		t0 = x3 as u32;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b105ead89b217ab(l: &Launch, lid0: u32, x0: u32, x1: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `span_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b1c3f4b861184ea(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(!x2.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([x1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = t5 * splat64((x2 as i64) as u64);
	let t7: R<1> = R([t1[0]]);
	let t8 = cat_w(t7, Z1) + t6;
	res = R([t8[0]]);
	return res;
}

/// `state_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b383bed230ac782(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u64, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x3) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = x1;
	't0: loop {
		if !(x4 != 4294967295u32) { break; }
		let t1 = iccf92246b536d40a(l, lid0, live, arg0, x4);
		let t2 = ib057a6b042aa3e15(l, lid0, live, t1.as_ptr(), x2, x3);
		if !(t2) {
			res = 0i32 != 0;
			return res;
		}
		x4 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	res = 1i32 != 0;
	return res;
}

/// `st_neg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b718872bf565273(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t6 = splat(1u32);
	let t7: R<1> = R([vandq_u32(t5[0], t6[0])]);
	let t8 = Z1;
	res = R([vcneq_u32(t7[0], t8[0])]);
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b9ba94d3f9c3003(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 200);
	x2 = icec95f702faee30a(l, lid0, live, t2, x1);
	let t3 = addrs_w(x2, live);
	let t4 = x2 + splat64(432u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(432u64 as u64 as usize));
	x3 = t4;
	let t6 = addrs_w(x3, live);
	x4 = 0u32;
	let t7 = x3 + splat64(24u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let mut t9 = live;
	loop {
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x5[0])]);
		t9 = R([vandq_u32(t9[0], t11[0])]);
		if !any(&t9) { break; }
		let mut t12 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t13 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t14: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t15 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x3 + splat64(x6 as u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6 as u64) as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = splat(16u32);
		let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
		let t22 = Z1;
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t9[0], t23[0])]);
		let mut t25: R<1> = t23;
		if any(&t24) {
			let t26 = ix_on(t24, t0);
			let t27 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t26, 200);
			let t28: R<1> = R([vceqq_u32(x7[0], t27[0])]);
			t25 = R([vbslq_u32(t24[0], t28[0], t25[0])]);
		}
		let t29 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t25[0], t29[0])]);
		x10 = 0u32;
		let mut t30 = t9;
		loop {
			let t31 = splat(x10);
			let t32: R<1> = R([vcltq_u32(t31[0], x7[0])]);
			let t33: R<1> = R([vandq_u32(t32[0], x9[0])]);
			t30 = R([vandq_u32(t30[0], t33[0])]);
			if !any(&t30) { break; }
			let t34 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t35: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t36 = ldj_u8(|j| (t35[j] as *const u8) as *const u8);
			let t37: R<1>;
			let t38 = bits(&t30);
			if t38.count_ones() <= 2 {
				let mut t39 = [0u32; 8];
				let mut t40 = t38;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x10);
					t39[j] = t41;
				}
				t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				let t42: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t43: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t44 = cat_w(lo(t42), lo(t43));
				let t45 = splat64(x0b as usize as u64) + t44;
				let t46 = cat_w(lo(t45), hi(t45));
				let t47 = splat(x10);
				t37 = i046cb95311d890c8(l, lid0, t30, t46, t47);
			}
			let t48: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			x9 = R([vbslq_u32(t30[0], t48[0], x9[0])]);
			let t49: R<1> = R([vandq_u32(t30[0], live[0])]);
			let t50 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t51: R<1> = R([vmvnq_u32(x9[0])]);
		let t52: R<1> = R([vandq_u32(t9[0], t51[0])]);
		if any(&t52) {
			t12 = R([vorrq_u32(t12[0], t52[0])]);
		}
		let t53: R<1> = R([vbicq_u32(vandq_u32(t9[0], live[0]), t12[0])]);
		if any(&t53) {
			let t54: R<2>;
			let t55 = bits(&t53);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 16];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
					let t59: u64 = t58 as u64;
					t56[j] = t59 as u32;
					t56[8 + j] = (t59 >> 32) as u32;
				}
				t54 = core::mem::transmute::<[u32; 16], R<2>>(t56);
			} else {
				let t60: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
				let t61: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
				let t62 = cat_w(lo(t60), lo(t61));
				let t63 = splat64(x0b as usize as u64) + t62;
				let t64 = cat_w(lo(t63), hi(t63));
				t54 = ib450a0b110bca58b(l, lid0, t53, t64, 0u32);
			}
			x11 = t54;
			let t65 = ix_on(t53, t0);
			let t66 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t65, 200);
			let t67 = splat(1u32);
			let t68: R<1> = R([vcgtq_u32(t66[0], t67[0])]);
			let t69: R<1> = R([vandq_u32(t53[0], t68[0])]);
			if any(&t69) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t70 = t69;
				loop {
					let t71 = ix_on(t70, t0);
					let t72 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t71, 200);
					let t73 = splat(x13);
					let t74: R<1> = R([vcltq_u32(t73[0], t72[0])]);
					t70 = R([vandq_u32(t70[0], t74[0])]);
					if !any(&t70) { break; }
					let t75: R<2>;
					let t76 = bits(&t70);
					if t76.count_ones() <= 2 {
						let mut t77 = [0u32; 16];
						let mut t78 = t76;
						while t78 != 0 {
							let j = t78.trailing_zeros() as usize;
							t78 &= t78 - 1;
							let t79 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x13);
							let t80: u64 = t79 as u64;
							t77[j] = t80 as u32;
							t77[8 + j] = (t80 >> 32) as u32;
						}
						t75 = core::mem::transmute::<[u32; 16], R<2>>(t77);
					} else {
						let t81: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
						let t82: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
						let t83 = cat_w(lo(t81), lo(t82));
						let t84 = splat64(x0b as usize as u64) + t83;
						let t85 = cat_w(lo(t84), hi(t84));
						t75 = ib450a0b110bca58b(l, lid0, t70, t85, x13);
					}
					let t86: R<2>;
					let t87 = bits(&t70);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
						let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t88[8 + j] as u64) << 32 | t88[j] as u64, (t89[8 + j] as u64) << 32 | t89[j] as u64);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 16], R<2>>(t90);
					} else {
						let t94 = splat64(0u64);
						t86 = i9746db4fcee249a6(l, lid0, t70, t94, 0u32, x12, t75);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t70[0], t86[r], x12[r])));
					let t95: R<1> = R([vandq_u32(t70[0], live[0])]);
					let t96 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t97: R<2>;
				let t98 = bits(&t69);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let mut t100 = [0u32; 16];
					let mut t101 = t98;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t99[8 + j] as u64) << 32 | t99[j] as u64, 24301u64);
						let t103: u64 = t102;
						t100[j] = t103 as u32;
						t100[8 + j] = (t103 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t100);
				} else {
					let t104 = splat64(0u64);
					let t105 = splat64(24301u64);
					t97 = i9746db4fcee249a6(l, lid0, t69, t104, 0u32, x12, t105);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t97[r], x11[r])));
			}
			let t106: R<1> = R([x8[0]]);
			let t107: R<2>;
			let t108 = bits(&t53);
			if t108.count_ones() <= 2 {
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t110 = [0u32; 16];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t107 = core::mem::transmute::<[u32; 16], R<2>>(t110);
			} else {
				t107 = i524dbc1ccc23b93c(l, lid0, t53, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t114: R<1>;
			let t115 = bits(&t53);
			if t115.count_ones() <= 2 {
				let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t106);
				let t118 = core::mem::transmute::<R<2>, [u32; 16]>(t107);
				let mut t119 = [0u32; 8];
				let mut t120 = t115;
				while t120 != 0 {
					let j = t120.trailing_zeros() as usize;
					t120 &= t120 - 1;
					let t121 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8, t117[j], (t118[8 + j] as u64) << 32 | t118[j] as u64);
					t119[j] = t121;
				}
				t114 = core::mem::transmute::<[u32; 8], R<1>>(t119);
			} else {
				t114 = i2254014b8aca3c04(l, lid0, t53, x2, t106, t107);
			}
			let t122: R<1> = R([vceqq_u32(t114[0], t22[0])]);
			let t123: R<1> = R([vandq_u32(t53[0], t122[0])]);
			{
				let t124 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t123[0], t124[0], res[0])]);
				live = R([vbicq_u32(live[0], t123[0])]);
			}
		}
		let t125: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t126 = x4;
		x4 = x4.wrapping_add(1u32);
		t9 = R([vandq_u32(t9[0], live[0])]);
	}
	if any(&live) {
		let t127 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t127[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_estimate`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bbaa6425ba6f401(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x3: u64 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = eq64(x2, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat64(0u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t1[0], t2[r], res[r])));
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		x3 = 256u64;
		let t3 = eq64(x0, splat64(0u64));
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			x4 = R(core::array::from_fn(|r| vbslq_u32(t4[0], x2[r], x4[r])));
		}
		let t5: R<1> = R([vbicq_u32(live[0], t3[0])]);
		{
			let t6 = Z1;
			let t7: R<1> = R([vcgtq_u32(x1[0], t6[0])]);
			let t8 = splat64(5u64.wrapping_mul(x3)) * x0;
			let t9 = ge64(t8, splat64(2u64.wrapping_mul(51756994932945512u64)));
			let t10: R<1> = R([vandq_u32(t7[0], t9[0])]);
			let t11: R<1> = R([vandq_u32(t5[0], t10[0])]);
			{
				let t12: R<1>;
				let t13 = bits(&t11);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), x3);
						t14[j] = t16;
					}
					t12 = core::mem::transmute::<[u32; 8], R<1>>(t14);
				} else {
					let t17 = i5cdd584c9bcaa26f(l, lid0, t11, x3);
					t12 = splat(t17);
				}
				let t18: R<1> = R([t12[0]]);
				x5 = shl64(cat_w(t18, Z1), 30u64 as u32);
				let t19: R<2>;
				let t20 = bits(&t11);
				if t20.count_ones() <= 2 {
					let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t22 = [0u32; 16];
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = ie602c99a527ef66b(l, lid0, splat(u32::MAX), (t21[j] as usize).wrapping_mul(1) as u64);
						let t25: u64 = t24;
						t22[j] = t25 as u32;
						t22[8 + j] = (t25 >> 32) as u32;
					}
					t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
				} else {
					t19 = i873b1ba40a39209f(l, lid0, t11, core::ptr::null::<u8>(), x1);
				}
				let t26 = x5 - t19;
				let t27 = t26 * splat64(11629080u64);
				let t28 = t27 + splat64(1u64.wrapping_shl(45u64 as u32));
				let t29 = shr64(t28, 46u64 as u32);
				x4 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t29[r], x4[r])));
			}
			let t30: R<1> = R([vbicq_u32(t5[0], t10[0])]);
			{
				let t31 = splat(2u32);
				let (mut t32xl, mut t32xh, mut t32yl, mut t32yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t32xl.as_mut_ptr().add(0), x0[0]); vst1q_u32(t32xh.as_mut_ptr().add(0), x0[1]); vst1q_u32(t32yl.as_mut_ptr().add(0), t31[0]); vst1q_u32(t32yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t32xh[j] as u64) << 32 | t32xl[j] as u64) as u64).checked_div(((t32yh[j] as u64) << 32 | t32yl[j] as u64) as u64).unwrap_or(0) as u64; t32xl[j] = q as u32; t32xh[j] = (q >> 32) as u32; }
				let t33: R<1> = R([vld1q_u32(t32xl.as_ptr().add(0))]);
				let t34: R<1> = R([vld1q_u32(t32xh.as_ptr().add(0))]);
				let t35 = cat_w(t33, t34);
				let t36 = splat64(51756994932945512u64) + t35;
				let (mut t37xl, mut t37xh, mut t37yl, mut t37yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t37xl.as_mut_ptr().add(0), t36[0]); vst1q_u32(t37xh.as_mut_ptr().add(0), t36[1]); vst1q_u32(t37yl.as_mut_ptr().add(0), x0[0]); vst1q_u32(t37yh.as_mut_ptr().add(0), x0[1]);
				for j in 0..8 { let q = (((t37xh[j] as u64) << 32 | t37xl[j] as u64) as u64).checked_div(((t37yh[j] as u64) << 32 | t37yl[j] as u64) as u64).unwrap_or(0) as u64; t37xl[j] = q as u32; t37xh[j] = (q >> 32) as u32; }
				let t38: R<1> = R([vld1q_u32(t37xl.as_ptr().add(0))]);
				let t39: R<1> = R([vld1q_u32(t37xh.as_ptr().add(0))]);
				let t40 = cat_w(t38, t39);
				x4 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t40[r], x4[r])));
			}
		}
		let t41 = lt64(x4, splat64(1u64));
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], t41[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], t41[0])]);
		{
			let t45 = splat64(1u64);
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			let t46 = lt64(x2, x4);
			let mut t47 = Z2;
			let t48: R<1> = R([vandq_u32(t44[0], t46[0])]);
			let t49: R<1> = R([vbicq_u32(t44[0], t46[0])]);
			{
				t47 = R(core::array::from_fn(|r| vbslq_u32(t48[0], x2[r], t47[r])));
			}
			{
				t47 = R(core::array::from_fn(|r| vbslq_u32(t49[0], x4[r], t47[r])));
			}
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t47[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bd4948000d8d850(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8a736af0189a1ff8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8a736af0189a1ff8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bd59c49467f5baf(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = lda_u32(x1, live);
	let t0 = x0 + splat64(12u64);
	let t1 = lda_u32(t0, live);
	let t2: R<1> = R([vcltq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5 = lda_u64(x0, t3);
		let t6: R<1> = R([x2[0]]);
		let t7 = t5 + cat_w(t6, Z1);
		let t8 = lda_u8(t7, t3);
		let t9 = splat(123i32 as u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		t4 = R([vbslq_u32(t3[0], t10[0], t4[0])]);
	}
	let t11: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t11) {
		let t12 = splat(1u32);
		let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
		x3 = R([vbslq_u32(t11[0], t13[0], x3[0])]);
		x4 = R([vbslq_u32(t11[0], x3[0], x4[0])]);
		let mut t14 = t11;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8).wrapping_add(12usize) as *const u32).read_unaligned();
						if t19 {
							t19 = ((((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words1(x4);
					t21[j] = x4_j as u32;
					x4 = regs1(t21);
				}
				break;
			}
			let t22 = x0 + splat64(12u64);
			let t23 = lda_u32(t22, t14);
			let t24: R<1> = R([vcltq_u32(x4[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t14[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = lda_u64(x0, t25);
				let t28: R<1> = R([x4[0]]);
				let t29 = t27 + cat_w(t28, Z1);
				let t30 = lda_u8(t29, t25);
				let t31 = splat(125i32 as u32);
				let t32: R<1> = R([vcneq_u32(t30[0], t31[0])]);
				t26 = R([vbslq_u32(t25[0], t32[0], t26[0])]);
			}
			t14 = R([vandq_u32(t14[0], t26[0])]);
			if !any(&t14) { break; }
			let t33: R<1> = R([vandq_u32(t14[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = x0 + splat64(12u64);
		let t36 = lda_u32(t35, t11);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t11[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t11[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t12[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t11[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = addrs_w(x0, t42);
		let t44 = ldj_u64(|j| (t43[j] as *const u8) as *const u8);
		let t45 = x0 + splat64(12u64);
		let t46: [usize; 8] = core::array::from_fn(|j| t43[j].wrapping_add(12u64 as u64 as usize));
		let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
		let t48: R<1>;
		let t49 = bits(&t42);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
			let mut t53 = [0u32; 8];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, t51[j], t52[j], 4u32);
				t53[j] = t55;
			}
			t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
		} else {
			t48 = i10dfb54ebaf6a1b2(l, lid0, t42, t44, x2, t47, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t48[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t48[0], x4[0])]);
		let t56 = splat(4294967295u32);
		let t57: R<1> = R([vceqq_u32(x4[0], t56[0])]);
		let t58: R<1> = R([vandq_u32(t42[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
	}
	if any(&live) {
		let t59 = addrs_w(x0, live);
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<1>;
		let t62 = bits(&live);
		if t62.count_ones() <= 2 {
			let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t66 = [0u32; 8];
			let mut t67 = t62;
			while t67 != 0 {
				let j = t67.trailing_zeros() as usize;
				t67 &= t67 - 1;
				let t68 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
				t66[j] = t68;
			}
			t61 = core::mem::transmute::<[u32; 8], R<1>>(t66);
		} else {
			t61 = ibf118471dbc77c47(l, lid0, live, t60, x3, x4);
		}
		x6 = t61;
		sta_u32(x1, live, x5);
		let t69 = splat(4294967295u32);
		let t70: R<1> = R([vceqq_u32(x6[0], t69[0])]);
		let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
		{
			res = R([vbslq_u32(t71[0], t69[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		if any(&live) {
			let t72 = splat(55296u32);
			let t73: R<1> = R([vcgeq_u32(x6[0], t72[0])]);
			let t74 = splat(56320u32);
			let t75: R<1> = R([vcltq_u32(x6[0], t74[0])]);
			let t76: R<1> = R([vandq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			let mut t78: R<1> = t76;
			if any(&t77) {
				let t79 = splat(1u32);
				let t80: R<1> = R([vaddq_u32(x5[0], t79[0])]);
				let t81 = x0 + splat64(12u64);
				let t82: [usize; 8] = core::array::from_fn(|j| t59[j].wrapping_add(12u64 as u64 as usize));
				let t83 = ldj_u32(|j| (t82[j] as *const u8) as *const u8);
				let t84: R<1> = R([vcltq_u32(t80[0], t83[0])]);
				t78 = R([vbslq_u32(t77[0], t84[0], t78[0])]);
			}
			let t85: R<1> = R([vandq_u32(live[0], t78[0])]);
			let mut t86: R<1> = t78;
			if any(&t85) {
				let t87 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t88: R<1> = R([x5[0]]);
				let t89 = t87 + cat_w(t88, Z1);
				let t90 = lda_u8(t89, t85);
				let t91 = splat(92i32 as u32);
				let t92: R<1> = R([vceqq_u32(t90[0], t91[0])]);
				t86 = R([vbslq_u32(t85[0], t92[0], t86[0])]);
			}
			let t93: R<1> = R([vandq_u32(live[0], t86[0])]);
			let mut t94: R<1> = t86;
			if any(&t93) {
				let t95 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t96 = splat(1u32);
				let t97: R<1> = R([vaddq_u32(x5[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = t95 + cat_w(t98, Z1);
				let t100 = lda_u8(t99, t93);
				let t101 = splat(117i32 as u32);
				let t102: R<1> = R([vceqq_u32(t100[0], t101[0])]);
				t94 = R([vbslq_u32(t93[0], t102[0], t94[0])]);
			}
			let t103: R<1> = R([vandq_u32(live[0], t94[0])]);
			if any(&t103) {
				let t104 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
				let t105 = splat(2u32);
				let t106: R<1> = R([vaddq_u32(x5[0], t105[0])]);
				let t107 = x0 + splat64(12u64);
				let t108: [usize; 8] = core::array::from_fn(|j| t59[j].wrapping_add(12u64 as u64 as usize));
				let t109 = ldj_u32(|j| (t108[j] as *const u8) as *const u8);
				let t110: R<1>;
				let t111 = bits(&t103);
				if t111.count_ones() <= 2 {
					let t112 = core::mem::transmute::<R<2>, [u32; 16]>(t104);
					let t113 = core::mem::transmute::<R<1>, [u32; 8]>(t106);
					let t114 = core::mem::transmute::<R<1>, [u32; 8]>(t109);
					let mut t115 = [0u32; 8];
					let mut t116 = t111;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i9ff7f83863c5fd9d(l, lid0, splat(u32::MAX), ((t112[8 + j] as u64) << 32 | t112[j] as u64) as usize as *const u8, t113[j], t114[j], 4u32);
						t115[j] = t117;
					}
					t110 = core::mem::transmute::<[u32; 8], R<1>>(t115);
				} else {
					t110 = i10dfb54ebaf6a1b2(l, lid0, t103, t104, t106, t109, 4u32);
				}
				x7 = t110;
				let t118: R<1> = R([vceqq_u32(x7[0], t69[0])]);
				let mut t119 = Z1;
				let t120: R<1> = R([vandq_u32(t103[0], t118[0])]);
				let t121: R<1> = R([vbicq_u32(t103[0], t118[0])]);
				{
					t119 = R([vbslq_u32(t120[0], t69[0], t119[0])]);
				}
				if any(&t121) {
					let t122 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
					let t123: R<1> = R([vaddq_u32(x5[0], t105[0])]);
					let t124: R<1>;
					let t125 = bits(&t121);
					if t125.count_ones() <= 2 {
						let t126 = core::mem::transmute::<R<2>, [u32; 16]>(t122);
						let t127 = core::mem::transmute::<R<1>, [u32; 8]>(t123);
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t129 = [0u32; 8];
						let mut t130 = t125;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], t128[j]);
							t129[j] = t131;
						}
						t124 = core::mem::transmute::<[u32; 8], R<1>>(t129);
					} else {
						t124 = ibf118471dbc77c47(l, lid0, t121, t122, t123, x7);
					}
					t119 = R([vbslq_u32(t121[0], t124[0], t119[0])]);
				}
				x8 = t119;
				let t132: R<1> = R([vcgeq_u32(x8[0], t74[0])]);
				let t133 = splat(57344u32);
				let t134: R<1> = R([vcltq_u32(x8[0], t133[0])]);
				let t135: R<1> = R([vandq_u32(t132[0], t134[0])]);
				let t136: R<1> = R([vandq_u32(t103[0], t135[0])]);
				if any(&t136) {
					sta_u32(x1, t136, x7);
					let t137: R<1> = R([vsubq_u32(x6[0], t72[0])]);
					let t138: R<1> = R([vshlq_u32(t137[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t139 = splat(65536u32);
					let t140: R<1> = R([vaddq_u32(t139[0], t138[0])]);
					let t141: R<1> = R([vsubq_u32(x8[0], t74[0])]);
					let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
					res = R([vbslq_u32(t136[0], t142[0], res[0])]);
					live = R([vbicq_u32(live[0], t136[0])]);
				}
			}
			if any(&live) {
				let t143: R<1>;
				let t144 = bits(&live);
				if t144.count_ones() <= 2 {
					let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t146 = [0u32; 8];
					let mut t147 = t144;
					while t147 != 0 {
						let j = t147.trailing_zeros() as usize;
						t147 &= t147 - 1;
						let t148 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t145[j]);
						t146[j] = if t148 { u32::MAX } else { 0 };
					}
					t143 = core::mem::transmute::<[u32; 8], R<1>>(t146);
				} else {
					t143 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t149 = Z1;
				let t150: R<1> = R([vandq_u32(live[0], t143[0])]);
				let t151: R<1> = R([vbicq_u32(live[0], t143[0])]);
				{
					t149 = R([vbslq_u32(t150[0], x6[0], t149[0])]);
				}
				{
					t149 = R([vbslq_u32(t151[0], t69[0], t149[0])]);
				}
				res = R([vbslq_u32(live[0], t149[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `rec_b`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9be79de6207788fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `wave_filter_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c30b9c51869e4de(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iddaebe3e2d5d900a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iddaebe3e2d5d900a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_item_flags`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9cdb626bc38c8070(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((2656u32.wrapping_add(16u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d05347126df038b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x5);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<1> = R([x6[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 120);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 120);
			let t32 = splat(x5);
			let t33 = i3bd8a1c2c134cf02(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 120);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 120);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 120);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x6[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i3bd8a1c2c134cf02(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53: R<1>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = iba64bcb0fbfef3e6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t55[j], x5);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
				}
				t53 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				t53 = i4ef99543966baa7e(l, lid0, t52, x0b, x0i, x1, x5);
			}
			let t59: R<1> = R([vandq_u32(t52[0], t53[0])]);
			let mut t60: R<1> = t53;
			if any(&t59) {
				let t61 = ix_on(t59, t1);
				let t62 = ld_u64(x0b as *const u8, t61, 120);
				let t63 = ix_on(t59, t1);
				let t64 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t63, 120);
				let t65 = splat(x5);
				let t66 = i3bd8a1c2c134cf02(l, lid0, t59, t62, t64, x2, x3, x4, t65);
				let t67 = if1e5ef6236f13470(l, lid0, t59, x0b, x0i, x1, x5);
				let t68 = ne64(t66, t67);
				t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
			}
			let t69: R<1> = R([vandq_u32(t52[0], t60[0])]);
			{
				let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t69[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], t69[0])]);
			}
		}
		let t71: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t72 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t73[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d93e60454a29e9a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i3689790c05109b74(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25: R<1> = R([vbicq_u32(t21[0], t24[0])]);
			let mut t26: R<1> = t24;
			if any(&t25) {
				let t27 = splat(x3);
				let t28: R<1> = R([vaddq_u32(t27[0], x4[0])]);
				let t29 = ix_on(t25, t28);
				let t30 = ld_u8(a0 as *const u8, t29, 1);
				let t31: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t32 = splat(255u32);
				let t33: R<1> = R([vandq_u32(t31[0], t32[0])]);
				let t34: R<1> = R([vcneq_u32(t30[0], t33[0])]);
				t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
			}
			let t35: R<1> = R([vandq_u32(t21[0], t26[0])]);
			{
				let t36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			let t37: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t38 = x9;
			x9 = x9.wrapping_add(1u32);
			let t39 = x4;
			x4 = R([vsubq_u32(x4[0], t37[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t40: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t41: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
		res = R([vbslq_u32(live[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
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

/// `wv_adder`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dffd2ab33210322(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	x3 = (x0.wrapping_add((t0.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't1: loop {
		if !(x4 <= x3) { break; }
		x5 = iefafc038501827ae(l, lid0, live, x0, x1, x4);
		let t2 = ic5dbd219deeb38f0(l, lid0, live, x0, x5);
		if ((t2) == (x2)) {
			res = x5;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `gone_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e31530a30b1d237(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1>;
	if ((x5) != (0u32)) {
		t0 = i231eeb9f0ebb1d08(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i556e4ea9b21978be(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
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

/// `src_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eef4f932a467fae(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
	let [mut x8, mut x9] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = i869658fcd4733343(l, lid0, live, x1, x2, x4, x5);
	x9 = ib1f0ea6a60d20ef6(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t1: R<1> = R([vaddq_u32(x8[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x3 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = id52d62d08625c7e6(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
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

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f6cbc2c496b6ffa(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i556e993bc294b943(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i10775900fcd9b6a1(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1> = R([x4[0]]);
			let t15 = x3_0 + cat_w(t14, Z1);
			let t16 = lda_u8(t15, t12);
			let t17 = splat(45i32 as u32);
			let t18: R<1> = R([vceqq_u32(t16[0], t17[0])]);
			t13 = R([vbslq_u32(t12[0], t18[0], t13[0])]);
		}
		x5 = t13;
		let t19: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		let mut t21: R<1> = t19;
		if any(&t20) {
			let t22: R<1> = R([x4[0]]);
			let t23 = x3_0 + cat_w(t22, Z1);
			let t24 = lda_u8(t23, t20);
			let t25 = splat(45i32 as u32);
			let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vbicq_u32(t20[0], t26[0])]);
			let mut t28: R<1> = t26;
			if any(&t27) {
				let t29: R<1> = R([x4[0]]);
				let t30 = x3_0 + cat_w(t29, Z1);
				let t31 = lda_u8(t30, t27);
				let t32 = splat(43i32 as u32);
				let t33: R<1> = R([vceqq_u32(t31[0], t32[0])]);
				t28 = R([vbslq_u32(t27[0], t33[0], t28[0])]);
			}
			t21 = R([vbslq_u32(t20[0], t28[0], t21[0])]);
		}
		let t34: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t35 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
		}
		let t36: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t37[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t37[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t42 = splat64(9223372036854775808u64);
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t42[r], t39[r])));
			}
			{
				let t43 = splat64(9223372036854775807u64);
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t43[r], t39[r])));
			}
			x7 = t39;
			let mut t44 = live;
			loop {
				let t45: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t44 = R([vandq_u32(t44[0], t45[0])]);
				if !any(&t44) { break; }
				let t46: R<1> = R([x4[0]]);
				let t47 = x3_0 + cat_w(t46, Z1);
				let t48 = lda_u8(t47, t44);
				let t49 = splat(48u32);
				x8 = R([vsubq_u32(t48[0], t49[0])]);
				let t50 = splat(9u32);
				let t51: R<1> = R([vcgtq_u32(x8[0], t50[0])]);
				let t52: R<1> = R([x8[0]]);
				let t53 = x7 - cat_w(t52, Z1);
				let t54 = splat(10u32);
				let (mut t55xl, mut t55xh, mut t55yl, mut t55yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t55xl.as_mut_ptr().add(0), t53[0]); vst1q_u32(t55xh.as_mut_ptr().add(0), t53[1]); vst1q_u32(t55yl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t55yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t55xh[j] as u64) << 32 | t55xl[j] as u64) as u64).checked_div(((t55yh[j] as u64) << 32 | t55yl[j] as u64) as u64).unwrap_or(0) as u64; t55xl[j] = q as u32; t55xh[j] = (q >> 32) as u32; }
				let t56: R<1> = R([vld1q_u32(t55xl.as_ptr().add(0))]);
				let t57: R<1> = R([vld1q_u32(t55xh.as_ptr().add(0))]);
				let t58 = cat_w(t56, t57);
				let t59 = lt64(t58, x6);
				let t60: R<1> = R([vorrq_u32(t51[0], t59[0])]);
				let t61: R<1> = R([vandq_u32(t44[0], t60[0])]);
				{
					let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t61[0], t62[0], res[0])]);
					live = R([vbicq_u32(live[0], t61[0])]);
				}
				let t63: R<1> = R([vandq_u32(t44[0], live[0])]);
				if any(&t63) {
					let t64 = x6 * splat64(10u64);
					let t65: R<1> = R([x8[0]]);
					let t66 = t64 + cat_w(t65, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t66[r], x6[r])));
				}
				let t67: R<1> = R([vandq_u32(t44[0], live[0])]);
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = x4;
				x4 = t69;
				t44 = R([vandq_u32(t44[0], live[0])]);
			}
			if any(&live) {
				let mut t71 = Z2;
				let t72: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t73: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t74 = splat64(0u64) - x6;
					t71 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t74[r], t71[r])));
				}
				{
					t71 = R(core::array::from_fn(|r| vbslq_u32(t73[0], x6[r], t71[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t71[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t75[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `made_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8491e4bfd2f016(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3b: *const u8, x3i: u32) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(384u32);
	x4 = R([vaddq_u32(t2[0], t1[0])]);
	let t3 = splat(8u32);
	let t4: R<1> = R([vaddq_u32(x4[0], t3[0])]);
	let t5 = ix_on(live, t4);
	x5 = ld_u32(x0 as *const u8, t5, 1);
	let t6 = splat(12u32);
	let t7: R<1> = R([vaddq_u32(x4[0], t6[0])]);
	let t8 = ix_on(live, t7);
	x6 = ld_u32(x0 as *const u8, t8, 1);
	let t9 = splat(4294967295u32);
	let t10: R<1> = R([vceqq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13 = splat(328u32);
		let t14: R<1> = R([vaddq_u32(t13[0], x5[0])]);
		let t15: R<1> = R([vaddq_u32(t13[0], x5[0])]);
		let t16: R<1> = R([vaddq_u32(t15[0], x6[0])]);
		let t17 = i2ff67a7144aecab2(l, lid0, live, x1, t14, t16);
		let t18 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::copy(((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

