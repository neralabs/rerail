//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fb7dcb080539139(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i401d7a93a3995089(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: *const u8 = core::ptr::null();
	let mut x3_16: *const u8 = core::ptr::null();
	let mut x3_24: *const u8 = core::ptr::null();
	let mut x3_32: u32 = 0;
	let mut x3_36: u32 = 0;
	let mut x3_40: u32 = 0;
	let mut x3_44: u32 = 0;
	let mut x3_48: u32 = 0;
	let mut x3_52: u32 = 0;
	let mut x3_56: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, x0, x1);
	x3_0 = x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x3_8 = x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize);
	x3_16 = x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize);
	x3_32 = ie713fe6cb41d6eb5(l, lid0, live, x3_0);
	x3_36 = i33913ec16f0e851f(l, lid0, live, x3_0);
	let t0: u32;
	if (((((x3_0.wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t0 = (x3_0.wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t0 = 4294967295u32;
	}
	x3_40 = t0;
	x3_44 = (x2.wrapping_add(432usize) as *const u32).read_unaligned();
	x3_48 = (x2.wrapping_add(436usize) as *const u32).read_unaligned();
	x3_24 = x2.wrapping_add(432usize).wrapping_add(48usize);
	x3_56 = i3190d2aeec91e013(l, lid0, live, x0);
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t1.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x3_8);
	(t1.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x3_16);
	(t1.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x3_24);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x3_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x3_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x3_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x3_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x3_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x3_52);
	(t1.as_mut_ptr().add(56) as *mut *const u8).write_unaligned(x3_56);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40f955b307b7a8d6(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i410d9ceae7187312(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41ddf852e0570cd4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if ((x0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i43c26d38fba320c6(l, lid0, live, x0, x1);
	}
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `house_probe_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i426cbc076f046865(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = i2c437b3f22295928(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = i2c437b3f22295928(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5867f467bf142651(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = i2c437b3f22295928(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 32];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[16 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 32], R<2>>(t58);
				} else {
					t56 = ibe660331f38e0100(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[16 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t66, x29, x30, t56);
				}
				let t67 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t68: R<2>;
				let t69 = bits(&t53);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 32];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t73: u64 = t72 as u64;
						t70[j] = t73 as u32;
						t70[16 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 32], R<2>>(t70);
				} else {
					let t74 = splat64(x16 as usize as u64);
					let t75 = splat(x31);
					t68 = ida10d64194e4ab8c(l, lid0, t53, t74, t41, t75);
				}
				let t76 = bits(&t53);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
					let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
					let mut t79 = t76;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t77[j], 4u32.wrapping_add(x31), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as i64);
					}
				} else {
					let t80 = splat64(x18 as usize as u64);
					iafb49baa218721ba(l, lid0, t53, t80, x29, 4u32.wrapping_add(x31), t68);
				}
				let t81 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t82 = bits(&t53);
			if t82.count_ones() <= 2 {
				let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
				let mut t84 = t82;
				while t84 != 0 {
					let j = t84.trailing_zeros() as usize;
					t84 &= t84 - 1;
					ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x18, t83[j], 1i32);
				}
			} else {
				let t85 = splat64(x18 as usize as u64);
				let t86 = splat(1i32 as u32);
				i32ca016f1705c17e(l, lid0, t53, t85, x29, t86);
			}
		}
		if (((x26) as u64 + 15) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 15) < ((x19) as u64) {
			let t87: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t88 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
			let mut t90 = Z1;
			let t91: R<1> = R([vmvnq_u32(t89[0])]);
			{
				let t92 = splat(1u32);
				t90 = R([vbslq_u32(t89[0], t92[0], t90[0])]);
			}
			{
				t90 = R([vbslq_u32(t91[0], t15[0], t90[0])]);
			}
			let t93: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t94 = words1(t93);
			stjf_u32(t90, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
		} else {
			let t95 = splat(x19);
			let t96: R<1> = R([vcltq_u32(t41[0], t95[0])]);
			let t97: R<1> = R([vandq_u32(live[0], t96[0])]);
			{
				let t98: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t99 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t100: R<1> = R([vandq_u32(t98[0], t99[0])]);
				let mut t101 = Z1;
				let t102: R<1> = R([vandq_u32(t97[0], t100[0])]);
				let t103: R<1> = R([vbicq_u32(t97[0], t100[0])]);
				{
					let t104 = splat(1u32);
					t101 = R([vbslq_u32(t102[0], t104[0], t101[0])]);
				}
				{
					t101 = R([vbslq_u32(t103[0], t15[0], t101[0])]);
				}
				let t105: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t106 = words1(t105);
				stj_u32(t97, t101, |j| (x17 as *mut u8).add(t106[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
}

/// `xctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i428855e37f1387ba(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 24]; 16] {
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12, mut x2_16] = [Z1; 3];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x2_0 = ld_u64(x0b as *const u8, t1, 40);
	let t2 = addrs_w(x2_0, live);
	let t3 = ix_on(live, t0);
	x2_8 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t3, 40);
	let t4 = iota(x1i);
	let t5 = ix_on(live, t4);
	x2_12 = ld_u32(x1b.wrapping_add(188u64 as usize) as *const u8, t5, 200);
	let t6 = ix_on(live, t4);
	let t7 = ld_u32(x1b.wrapping_add(196u64 as usize) as *const u8, t6, 200);
	let t8 = splat(1u32);
	x2_16 = R([vsubq_u32(t7[0], t8[0])]);
	let mut t9 = [[0u8; 24]; 16];
	let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x2_0);
	let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2_16);
	for j in 0..16 { (t9[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); (t9[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t9[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t9[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t9[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..16 { { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `cache_open_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i428947b4fed15781(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ie8b9bdb68e9147d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8b9bdb68e9147d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sk_end_few`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i42faac6b5af789e6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t28 = [0u32; 16];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i777848ea7a34f962(l, lid0, x0, ((t27[16 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 16], R<1>>(t28);
		} else {
			t25 = i9a973df47c4d60b2(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i35b2ba8b658743f1(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t45 = [0u32; 16];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ie7045dc41e6e605c(l, lid0, x0, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t42 = iad8f16fdb2e20327(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i7d180aa8a3427080(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `delta_stopped`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43961c6d73e6846f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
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

/// `ukl_atomic_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43c26d38fba320c6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(16 * r), live[r]); }
	let mut t1 = [0u32; 16];
	let mut t2 = 0u32;
	for j in 0..16 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<1> = R([vld1q_u32(t1.as_ptr().add(0))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R([vmlaq_u32(vdupq_n_u32(t4), t3[0], vdupq_n_u32(x1))]);
	return res;
}

/// `sk_add_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43dd4a92b1e4950f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = splat(u32::MAX);
	x6 = x4;
	loop {
		if !(x6 < x5) { break; }
		let t0 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), x1, x2, x6, x3);
		iced848830a253ee8(l, lid0, x0, t0, 1u64);
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i441ddada7021dfc0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i097996eee91be24d(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i444b424d6912b60a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i283942dd52ea3fda(l, lid0, live, x0, x1);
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
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[16 + j] = vgetq_lane_u32::<0>(t15[1]);
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = ifcc406ae282bdf4e(l, lid0, live, t16, x3, t17);
		}
		let t18: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t18[0])]);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t22 = [0u32; 32];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[16 + j] = vgetq_lane_u32::<0>(t24[1]);
			}
			t19 = core::mem::transmute::<[u32; 32], R<2>>(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t26);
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
			i64eda2be7e4e2e2d(l, lid0, t27, a2, 1u32);
			let t30: R<2>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t33 = [0u32; 32];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[16 + j] = vgetq_lane_u32::<0>(t35[1]);
				}
				t30 = core::mem::transmute::<[u32; 32], R<2>>(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = ifcc406ae282bdf4e(l, lid0, t27, t36, x8, t37);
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
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[16 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = ifcc406ae282bdf4e(l, lid0, t46, t54, x6, t55);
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

/// `house_hash_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i445fe583227e7ddc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ib969cad30dabc045(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib969cad30dabc045(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4476dd986654a3ed(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = ic236980a80dbd87b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic236980a80dbd87b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rr_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44cc0483fd77e7fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibfe5968a097745a0(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 16];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ic53750207a546cbd(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t4 = ic53750207a546cbd(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10: R<1> = R([vcltq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `work_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44d0312f3f0ca9ca(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i90a502af94061c4f(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = i90a502af94061c4f(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44ecaa5fe41c6be1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 56);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 56);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 56);
		let t15: R<1> = R([vceqzq_u32(t14[0])]);
		let t16 = splat(92u32);
		let t17: R<1> = R([vcneq_u32(x3[0], t16[0])]);
		let t18: R<1> = R([vorrq_u32(t15[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		if any(&t19) {
			let t20 = splat(128u32);
			let t21: R<1> = R([vcltq_u32(x3[0], t20[0])]);
			let mut t22 = Z1;
			let t23: R<1> = R([vandq_u32(t19[0], t21[0])]);
			let t24: R<1> = R([vbicq_u32(t19[0], t21[0])]);
			{
				t22 = R([vbslq_u32(t23[0], t9[0], t22[0])]);
			}
			{
				let t25 = splat(224u32);
				let t26: R<1> = R([vcltq_u32(x3[0], t25[0])]);
				let mut t27 = Z1;
				let t28: R<1> = R([vandq_u32(t24[0], t26[0])]);
				let t29: R<1> = R([vbicq_u32(t24[0], t26[0])]);
				{
					let t30 = splat(2u32);
					t27 = R([vbslq_u32(t28[0], t30[0], t27[0])]);
				}
				{
					let t31 = splat(240u32);
					let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
					let mut t33 = Z1;
					let t34: R<1> = R([vandq_u32(t29[0], t32[0])]);
					let t35: R<1> = R([vbicq_u32(t29[0], t32[0])]);
					{
						let t36 = splat(3u32);
						t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
					}
					{
						let t37 = splat(4u32);
						t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
					}
					t27 = R([vbslq_u32(t29[0], t33[0], t27[0])]);
				}
				t22 = R([vbslq_u32(t24[0], t27[0], t22[0])]);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40: R<1> = R([vcltq_u32(t39[0], x4[0])]);
				let t41 = ix_on(t38, t0);
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 56);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 56);
				let t47 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t48: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t48[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t49: R<1> = R([t47[0]]);
				let t50 = t46 + cat_w(t49, Z1);
				let t51 = lda_u8(t50, t38);
				let t52: R<1> = R([vshlq_u32(t51[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t53: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t52[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], t53[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t54: R<1> = R([vandq_u32(t38[0], live[0])]);
				let t55 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t19[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t56 = ix_on(live, t0);
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 56);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 56);
				let t63 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t64: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t64[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t65: R<1> = R([t63[0]]);
				let t66 = t62 + cat_w(t65, Z1);
				x6 = lda_u8(t66, live);
				let t67 = R([vdupq_n_u32(6)]);
				let t68: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t67[0])]);
				let t69: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t68[0])]);
				let t70: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t69[0])]);
				let t71: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t70[0])]);
				let t72: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t71[0])]);
				let t73: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t72[0])]);
				let t74 = t73;
				't75: {
					let t76: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], Z))]);
					if any(&t76) {
						let t77 = splat(34u32);
						let t78 = i7d881ea48724f194(l, lid0, t76, t77, &mut (*x2));
						res = R([vbslq_u32(t76[0], t78[0], res[0])]);
						live = R([vbicq_u32(live[0], t76[0])]);
					}
					let t79: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(1)))]);
					if any(&t79) {
						let t80 = i7d881ea48724f194(l, lid0, t79, t16, &mut (*x2));
						res = R([vbslq_u32(t79[0], t80[0], res[0])]);
						live = R([vbicq_u32(live[0], t79[0])]);
					}
					let t81: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(2)))]);
					if any(&t81) {
						let t82 = splat(10u32);
						let t83 = i7d881ea48724f194(l, lid0, t81, t82, &mut (*x2));
						res = R([vbslq_u32(t81[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t81[0])]);
					}
					let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(3)))]);
					if any(&t84) {
						let t85 = splat(9u32);
						let t86 = i7d881ea48724f194(l, lid0, t84, t85, &mut (*x2));
						res = R([vbslq_u32(t84[0], t86[0], res[0])]);
						live = R([vbicq_u32(live[0], t84[0])]);
					}
					let t87: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(4)))]);
					if any(&t87) {
						let t88 = splat(13u32);
						let t89 = i7d881ea48724f194(l, lid0, t87, t88, &mut (*x2));
						res = R([vbslq_u32(t87[0], t89[0], res[0])]);
						live = R([vbicq_u32(live[0], t87[0])]);
					}
					let t90: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(5)))]);
					if any(&t90) {
						let t91 = i5530767f3090da99(l, lid0, t90, x0b, x0i, &mut (*x1));
						x7 = R([vbslq_u32(t90[0], t91[0], x7[0])]);
						let t92 = splat(4294967295u32);
						let t93: R<1> = R([vceqq_u32(x7[0], t92[0])]);
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t90[0], t93[0])]);
						let t96: R<1> = R([vbicq_u32(t90[0], t93[0])]);
						{
							t94 = R([vbslq_u32(t95[0], t92[0], t94[0])]);
						}
						if any(&t96) {
							let t97 = i7d881ea48724f194(l, lid0, t96, x7, &mut (*x2));
							t94 = R([vbslq_u32(t96[0], t97[0], t94[0])]);
						}
						res = R([vbslq_u32(t90[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], t90[0])]);
					}
					let t98: R<1> = R([vandq_u32(live[0], vcleq_u32(t74[0], vdupq_n_u32(6)))]);
					if any(&t98) {
						let t99 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t100: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t98[0], t100[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t101 = i7d881ea48724f194(l, lid0, t98, t16, &mut (*x2));
						res = R([vbslq_u32(t98[0], t101[0], res[0])]);
						live = R([vbicq_u32(live[0], t98[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44f9aaa37e5201d4(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8fda428490c5036f(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i450a732a387dd703(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(56)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i64b748e93d5fad5a(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4558b46ca251e3f9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 40] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		x4_8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_16 = x4_8.wrapping_add(344usize);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = idb16c44b2d552bb4(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t0 = [0u8; 40];
		(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
		(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
		(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
		(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
		(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
		(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
		(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
		res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, x5_0);
	x4_16 = t1.wrapping_add(432usize);
	x4_36 = 0u32;
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t2 = i401d7a93a3995089(l, lid0, live, arg0, x6);
		let t3 = ia55efe13f274c1d4(l, lid0, live, t2.as_ptr());
		x4_36 = x4_36.wrapping_add((t2.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t2.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t3));
		x6 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t5 = [0u8; 40];
	(t5.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0);
	(t5.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8);
	(t5.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16);
	(t5.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
	(t5.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
	(t5.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
	(t5.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
	res = (t5.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45693f05a5128d5e(l: &Launch, lid0: u32, x0: *const u8) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ec392597444c18(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i3190d2aeec91e013(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1 as *mut u32).write_unaligned(0u32);
	}
}

/// `clif_f16_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i470fea5e6f80edb7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = i441ddada7021dfc0(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x3[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<1> = R([t6[0]]);
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t11 = [0u32; 16];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ic4e8f11043595ce3(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 16], R<1>>(t11);
		} else {
			t8 = i1ffe33dbef75b232(l, lid0, t5, t7, t0);
		}
		t3 = R([vbslq_u32(t5[0], t8[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a49903ab7b6a3f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		let t2 = splat(x1);
		let t3 = id4b06221d51aeabb(l, lid0, live, x0, t2);
	}
}

/// `rel_own_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47f4522cf494d385(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `replaced_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i484f1b37612a5231(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 136]; 16];
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x3);
	let t1 = i4fd22e2028110f7e(l, lid0, live, x2, t0);
	let t2 = splat(0i32 as u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t8[j] = t10 as u32;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t6 = i4fd22e2028110f7e(l, lid0, live, x2, t0);
		}
		let t11: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t6[0]), vreinterpretq_s32_u32(t2[0]))]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let mut t13: bool = x1 == 4294967295u32;
			if !t13 {
				t13 = x5 == 0u32;
			}
			if t13 {
				let t14 = Z1;
				res = R([vbslq_u32(t12[0], t14[0], res[0])]);
				live = R([vbicq_u32(live[0], t12[0])]);
			}
			let t15: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t15) {
				x8 = Z1;
				let t16 = i6fffa78e798bfc3f(l, lid0, t15, arg0, x1, x2, x3, x5);
				x10 = i8e5dc96b5ad76532(l, lid0, t15, t16.as_ptr() as *const u8, 0u32);
				let mut t17 = t15;
				loop {
					let t18 = splat(4294967295u32);
					let t19: R<1> = R([vcneq_u32(x10[0], t18[0])]);
					t17 = R([vandq_u32(t17[0], t19[0])]);
					if !any(&t17) { break; }
					let t20 = i7cd1f30fae459acc(l, lid0, t17, arg0, x1, x10, x2, t0, x5);
					let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
					if any(&t21) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t22: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t23 = splat(x1);
								let t24 = splat(x11);
								let t25 = icadb42a1a35f5159(l, lid0, t21, arg0, t23, x10, t24);
								let t26 = bits(&t21);
								if t26.count_ones() <= 2 {
									let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
									let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
									let mut t29 = t26;
									while t29 != 0 {
										let j = t29.trailing_zeros() as usize;
										t29 &= t29 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t27[j], x11, ((t28[16 + j] as u64) << 32 | t28[j] as u64) as i64);
									}
								} else {
									let t30 = splat64(x6 as usize as u64);
									iafb49baa218721ba(l, lid0, t21, t30, t22, x11, t25);
								}
								let t31 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t32: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t33 = bits(&t21);
							if t33.count_ones() <= 2 {
								let t34 = core::mem::transmute::<R<1>, [u32; 16]>(t32);
								let mut t35 = t33;
								while t35 != 0 {
									let j = t35.trailing_zeros() as usize;
									t35 &= t35 - 1;
									ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t34[j], -1i32);
								}
							} else {
								let t36 = splat64(x6 as usize as u64);
								let t37 = splat((-1i32) as u32);
								i32ca016f1705c17e(l, lid0, t21, t36, t32, t37);
							}
						}
						let t38 = x8;
						x8 = R([vsubq_u32(x8[0], t21[0])]);
					}
					let t39: R<1> = R([vandq_u32(t17[0], live[0])]);
					x10 = i8e5dc96b5ad76532(l, lid0, t39, t16.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t15[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t15[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t40: R<2>;
						let t41 = bits(&live);
						if t41.count_ones() <= 2 {
							let mut t42 = [0u32; 32];
							let mut t43 = t41;
							while t43 != 0 {
								let j = t43.trailing_zeros() as usize;
								t43 &= t43 - 1;
								let t44 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t45: u64 = t44 as u64;
								t42[j] = t45 as u32;
								t42[16 + j] = (t45 >> 32) as u32;
							}
							t40 = core::mem::transmute::<[u32; 32], R<2>>(t42);
						} else {
							let t46 = splat64(x2 as usize as u64);
							let t47 = splat(x12);
							t40 = ida10d64194e4ab8c(l, lid0, live, t46, t0, t47);
						}
						let t48 = bits(&live);
						if t48.count_ones() <= 2 {
							let t49 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let t50 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
							let mut t51 = t48;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t49[j], x12, ((t50[16 + j] as u64) << 32 | t50[j] as u64) as i64);
							}
						} else {
							let t52 = splat64(x6 as usize as u64);
							iafb49baa218721ba(l, lid0, live, t52, x7, x12, t40);
						}
						let t53 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t54 = bits(&live);
					if t54.count_ones() <= 2 {
						let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
						let mut t56 = t54;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t55[j], 1i32);
						}
					} else {
						let t57 = splat64(x6 as usize as u64);
						let t58 = splat(1i32 as u32);
						i32ca016f1705c17e(l, lid0, live, t57, x7, t58);
					}
				}
				let t59 = splat(1u32);
				res = R([vbslq_u32(live[0], t59[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t60 = i6fffa78e798bfc3f(l, lid0, live, arg0, x1, x2, x3, x5);
				let t61 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 136); } }
				x14 = i8e5dc96b5ad76532(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t62 = live;
				loop {
					let t63 = splat(4294967295u32);
					let t64: R<1> = R([vcneq_u32(x14[0], t63[0])]);
					t62 = R([vandq_u32(t62[0], t64[0])]);
					if !any(&t62) { break; }
					let t65 = i7cd1f30fae459acc(l, lid0, t62, arg0, x1, x14, x2, t0, x4);
					let t66: R<1> = R([vandq_u32(t62[0], t65[0])]);
					{
						let t67 = Z1;
						res = R([vbslq_u32(t66[0], t67[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t68: R<1> = R([vandq_u32(t62[0], live[0])]);
					x14 = i8e5dc96b5ad76532(l, lid0, t68, x13.as_mut_ptr() as *const u8, 0u32);
					t62 = R([vandq_u32(t62[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t69 = i6fffa78e798bfc3f(l, lid0, live, arg0, x1, x2, x3, x5);
						let t70 = core::mem::transmute::<R<1>, [u32; 16]>(live);
						for j in 0..16 { if t70[j] != 0 { core::ptr::copy(((t69.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 136); } }
						x16 = i8e5dc96b5ad76532(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t71 = live;
						loop {
							let t72 = splat(4294967295u32);
							let t73: R<1> = R([vcneq_u32(x16[0], t72[0])]);
							t71 = R([vandq_u32(t71[0], t73[0])]);
							if !any(&t71) { break; }
							let t74 = i7cd1f30fae459acc(l, lid0, t71, arg0, x1, x16, x2, t0, x5);
							let t75: R<1> = R([vandq_u32(t71[0], t74[0])]);
							if any(&t75) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t76: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t77 = splat(x1);
										let t78 = splat(x17);
										let t79 = icadb42a1a35f5159(l, lid0, t75, arg0, t77, x16, t78);
										let t80 = bits(&t75);
										if t80.count_ones() <= 2 {
											let t81 = core::mem::transmute::<R<1>, [u32; 16]>(t76);
											let t82 = core::mem::transmute::<R<2>, [u32; 32]>(t79);
											let mut t83 = t80;
											while t83 != 0 {
												let j = t83.trailing_zeros() as usize;
												t83 &= t83 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t81[j], x17, ((t82[16 + j] as u64) << 32 | t82[j] as u64) as i64);
											}
										} else {
											let t84 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t75, t84, t76, x17, t79);
										}
										let t85 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t86: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t87 = bits(&t75);
									if t87.count_ones() <= 2 {
										let t88 = core::mem::transmute::<R<1>, [u32; 16]>(t86);
										let mut t89 = t87;
										while t89 != 0 {
											let j = t89.trailing_zeros() as usize;
											t89 &= t89 - 1;
											ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t88[j], -1i32);
										}
									} else {
										let t90 = splat64(x6 as usize as u64);
										let t91 = splat((-1i32) as u32);
										i32ca016f1705c17e(l, lid0, t75, t90, t86, t91);
									}
								}
								let t92 = x15;
								x15 = R([vsubq_u32(x15[0], t75[0])]);
							}
							let t93: R<1> = R([vandq_u32(t71[0], live[0])]);
							x16 = i8e5dc96b5ad76532(l, lid0, t93, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t94: R<1>;
						let t95 = bits(&live);
						if t95.count_ones() <= 2 {
							let mut t96 = [0u32; 16];
							let mut t97 = t95;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i187086bdbcca729b(l, lid0, splat(u32::MAX), arg0, x1);
								t96[j] = t98;
							}
							t94 = core::mem::transmute::<[u32; 16], R<1>>(t96);
						} else {
							let t99 = i187086bdbcca729b(l, lid0, live, arg0, x1);
							t94 = splat(t99);
						}
						x19 = t94;
						loop {
							let t100 = splat(x18);
							let t101: R<1> = R([vcltq_u32(t100[0], x19[0])]);
							let t102: R<1> = R([vandq_u32(t101[0], live[0])]);
							if !any(&t102) { break; }
							let t103 = i9935d616f05cac3d(l, lid0, live, arg0, x1, x18);
							let t104: R<1> = R([vandq_u32(live[0], t103[0])]);
							{
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t105: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t106 = ia4bd108c7f1f81aa(l, lid0, t104, arg0, x1, x18, x20);
										let t107 = bits(&t104);
										if t107.count_ones() <= 2 {
											let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
											let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t106);
											let mut t110 = t107;
											while t110 != 0 {
												let j = t110.trailing_zeros() as usize;
												t110 &= t110 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t108[j], x20, ((t109[16 + j] as u64) << 32 | t109[j] as u64) as i64);
											}
										} else {
											let t111 = splat64(x6 as usize as u64);
											iafb49baa218721ba(l, lid0, t104, t111, t105, x20, t106);
										}
										let t112 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t113: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t114 = bits(&t104);
									if t114.count_ones() <= 2 {
										let t115 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
										let mut t116 = t114;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t115[j], -1i32);
										}
									} else {
										let t117 = splat64(x6 as usize as u64);
										let t118 = splat((-1i32) as u32);
										i32ca016f1705c17e(l, lid0, t104, t117, t113, t118);
									}
								}
								let t119 = x15;
								x15 = R([vsubq_u32(x15[0], t104[0])]);
							}
							let t120 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t121: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t122: R<2>;
							let t123 = bits(&live);
							if t123.count_ones() <= 2 {
								let mut t124 = [0u32; 32];
								let mut t125 = t123;
								while t125 != 0 {
									let j = t125.trailing_zeros() as usize;
									t125 &= t125 - 1;
									let t126 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t127: u64 = t126 as u64;
									t124[j] = t127 as u32;
									t124[16 + j] = (t127 >> 32) as u32;
								}
								t122 = core::mem::transmute::<[u32; 32], R<2>>(t124);
							} else {
								let t128 = splat64(x2 as usize as u64);
								let t129 = splat(x21);
								t122 = ida10d64194e4ab8c(l, lid0, live, t128, t0, t129);
							}
							let t130 = bits(&live);
							if t130.count_ones() <= 2 {
								let t131 = core::mem::transmute::<R<1>, [u32; 16]>(t121);
								let t132 = core::mem::transmute::<R<2>, [u32; 32]>(t122);
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t131[j], x21, ((t132[16 + j] as u64) << 32 | t132[j] as u64) as i64);
								}
							} else {
								let t134 = splat64(x6 as usize as u64);
								iafb49baa218721ba(l, lid0, live, t134, t121, x21, t122);
							}
							let t135 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t136: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t137 = bits(&live);
						if t137.count_ones() <= 2 {
							let t138 = core::mem::transmute::<R<1>, [u32; 16]>(t136);
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t138[j], 1i32);
							}
						} else {
							let t140 = splat64(x6 as usize as u64);
							let t141 = splat(1i32 as u32);
							i32ca016f1705c17e(l, lid0, live, t140, t136, t141);
						}
					}
					let t142 = splat(1u32);
					let t143: R<1> = R([vaddq_u32(x15[0], t142[0])]);
					res = R([vbslq_u32(live[0], t143[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `refs_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48579b6791f648f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48ac1d62708cd6e7(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ibdc4475d5a554697(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `k0_pass_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d5c26a252c4d66(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x24: [R<2>; 25] = [Z2; 25];
	let mut x28 = [[0u8; 136]; 16];
	let mut x29: [R<1>; 8] = [Z1; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let [mut x25, mut x26, mut x27, mut x34, mut x36, mut x38, mut x35_0, mut x35_4] = [Z1; 8];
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	x19 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x18);
	x20 = 4294967295u32;
	x21 = 0u32;
	loop {
		if !(x21 < x19) { break; }
		x22 = x9.wrapping_add(x21);
		let t15 = iota(x22);
		let t16 = splat(x19);
		let t17: R<1> = R([vcltq_u32(t15[0], t16[0])]);
		let mut t18: R<1> = t17;
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let mut t21 = [0u32; 16];
				let mut t22 = t20;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
					t21[j] = t23;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t21);
			} else {
				let t24 = ifaeaa7447b81b56f(l, lid0, t17, x18);
				t19 = splat(t24);
			}
			let t25: R<1> = R([vmlaq_u32(vdupq_n_u32(x22.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t26: R<1> = R([vaddq_u32(t19[0], t25[0])]);
			let t27 = ix_on(t17, t26);
			let t28 = ld_u32(x15 as *const u8, t27, 1);
			let t29 = splat(4294967295u32);
			let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
			t18 = R([vbslq_u32(t17[0], t30[0], t18[0])]);
		}
		let mut t31 = Z1;
		let t32: R<1> = R([vmvnq_u32(t18[0])]);
		{
			t31 = R([vbslq_u32(t18[0], t15[0], t31[0])]);
		}
		{
			let t33 = splat(4294967295u32);
			t31 = R([vbslq_u32(t32[0], t33[0], t31[0])]);
		}
		x23 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t34: u32;
		if ((x23) < (x20)) {
			t34 = x23;
		} else {
			t34 = x20;
		}
		x20 = t34;
		x21 = x21.wrapping_add(x10);
	}
	if ((x20) != (4294967295u32)) {
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			return;
		} else {
			let t35 = iota(x9);
			let t36 = Z1;
			let t37: R<1> = R([vcneq_u32(t35[0], t36[0])]);
			let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
			{
				live = R([vbicq_u32(live[0], t38[0])]);
			}
			if any(&live) {
				x26 = splat(4294967295u32);
				let t39 = splat(x20);
				x27 = i7c9ec9d5ae3688e5(l, lid0, live, arg0, arg1, arg2, t39, &mut x24, &mut x25);
				let t40 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t40[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t41[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t42 = iota(0u32);
				let t43 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8) as *mut u8).add(t43[j] as usize * 136));
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t44[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
				let t45 = words1(t42);
				stj_u32(live, t36, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t45[j] as usize * 136));
				let t46 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t46[j] != 0 { core::ptr::write_bytes(((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
				let t47 = splat64(0u64);
				let t48 = words1(t42);
				stj_u64(live, t47, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t48[j] as usize * 136));
				let t49 = splat(if 0i32 != 0 { 1 } else { 0 });
				let t50 = words1(t42);
				stj_u8(live, t49, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t50[j] as usize * 136));
				let t51 = splat(0i32 as u32);
				let t52 = words1(t42);
				stj_u32(live, t51, |j| ((x28.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t52[j] as usize * 136));
				let t53 = x28.as_mut_ptr() as *const u8;
				let t54 = i3224b2a9eb9547f3(l, lid0, live, &mut x24, t53, 0u32, x27, &mut x26);
				let t55 = bits(&live);
				if t55 != 0 {
				    let j = 31 - t55.leading_zeros() as usize;
				    (x15.wrapping_add(328usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t54)[j]);
				}
				let t56 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
				let t57 = bits(&live);
				if t57 != 0 { let j = 31 - t57.leading_zeros() as usize; (x15.wrapping_add(320usize) as *mut u64).write_unaligned((t56[j] as usize).wrapping_mul(1) as u64); }
				let t58 = bits(&live);
				if t58 != 0 {
				    let j = 31 - t58.leading_zeros() as usize;
				    (x15.wrapping_add(332usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x25)[j]);
				}
				let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x24[21]);
				let t60 = bits(&live);
				if t60 != 0 { let j = 31 - t60.leading_zeros() as usize; (x15.wrapping_add(344usize) as *mut i64).write_unaligned(((t59[16 + j] as u64) << 32 | t59[j] as u64) as i64); }
				(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32);
				return;
			}
		}
	}
	if any(&live) {
		x30 = 0u32;
		loop {
			if !(x30 < 8u32) { break; }
			let t61 = (x30 as u64).wrapping_mul(4u64) as usize / 4;
			let t62 = Z1;
			x29[t61] = R([vbslq_u32(live[0], t62[0], x29[t61][0])]);
			let t63 = x30;
			x30 = x30.wrapping_add(1u32);
		}
		x31 = 0u32;
		loop {
			if !(x31 < x19) { break; }
			x32 = x9.wrapping_add(x31);
			x33 = 0u32;
			loop {
				if !(x33 < 8u32) { break; }
				let t64 = iota(x32);
				let t65 = splat(x19);
				let t66: R<1> = R([vcltq_u32(t64[0], t65[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(live[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(live[0], t66[0])]);
				if any(&t68) {
					let t70: R<1>;
					let t71 = bits(&t68);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t72);
					} else {
						let t75 = ifaeaa7447b81b56f(l, lid0, t68, x18);
						t70 = splat(t75);
					}
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t77: R<1> = R([vaddq_u32(t70[0], t76[0])]);
					let t78 = ix_on(t68, t77);
					let t79 = ld_u32(x15 as *const u8, t78, 1);
					t67 = R([vbslq_u32(t68[0], t79[0], t67[0])]);
				}
				{
					let t80 = Z1;
					t67 = R([vbslq_u32(t69[0], t80[0], t67[0])]);
				}
				x34 = t67;
				let t81 = ic28e8299ae6df8b2(l, lid0, live, x34, x9, x10, arg8);
				let t82 = iota(0u32);
				let t83 = ix_on(live, t82);
				x35_0 = ld_u32((t81.as_ptr() as *const u8) as *const u8, t83, 8);
				let t84 = ix_on(live, t82);
				x35_4 = ld_u32((t81.as_ptr() as *const u8).wrapping_add(4) as *const u8, t84, 8);
				let t85 = splat(x19);
				let t86: R<1> = R([vcltq_u32(t64[0], t85[0])]);
				let t87: R<1> = R([vandq_u32(live[0], t86[0])]);
				{
					let t88 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
					let t89: R<1> = R([vaddq_u32(x29[t88][0], x35_0[0])]);
					let t90: R<1>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let mut t92 = [0u32; 16];
						let mut t93 = t91;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t92[j] = t94;
						}
						t90 = core::mem::transmute::<[u32; 16], R<1>>(t92);
					} else {
						let t95 = ifaeaa7447b81b56f(l, lid0, t87, x18);
						t90 = splat(t95);
					}
					let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x33).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t97: R<1> = R([vaddq_u32(t90[0], t96[0])]);
					let t98 = words1(t97);
					stj_u32(t87, t89, |j| (x15 as *mut u8).add(t98[j] as usize * 1));
				}
				let t99 = (x33 as u64).wrapping_mul(4u64) as usize / 4;
				let t100: R<1> = R([vaddq_u32(x29[t99][0], x35_4[0])]);
				x29[t99] = R([vbslq_u32(live[0], t100[0], x29[t99][0])]);
				let t101 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			x31 = x31.wrapping_add(x10);
		}
		let t102 = iota(x9);
		let t103 = Z1;
		let t104: R<1> = R([vceqq_u32(t102[0], t103[0])]);
		let t105: R<1> = R([vandq_u32(live[0], t104[0])]);
		{
			x36 = t103;
			x37 = 0u32;
			loop {
				if !(x37 < 8u32) { break; }
				let t106 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
				let t107: R<1> = R([vceqq_u32(x29[t106][0], t103[0])]);
				let mut t108 = Z1;
				let t109: R<1> = R([vandq_u32(t105[0], t107[0])]);
				let t110: R<1> = R([vbicq_u32(t105[0], t107[0])]);
				{
					t108 = R([vbslq_u32(t109[0], t103[0], t108[0])]);
				}
				if any(&t110) {
					let t111: R<2>;
					let t112 = bits(&t110);
					let mut t113 = [0u32; 32];
					let mut t114 = t112;
					while t114 != 0 {
						let j = t114.trailing_zeros() as usize;
						t114 &= t114 - 1;
						let t115: u32 = (arg1.wrapping_add((4u32.wrapping_add(x37) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t116 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t115);
						let t117: u64 = t116 as usize as u64;
						t113[j] = t117 as u32;
						t113[16 + j] = (t117 >> 32) as u32;
					}
					t111 = core::mem::transmute::<[u32; 32], R<2>>(t113);
					let t118 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t119 = i5867f467bf142651(l, lid0, t110, t111, x29[t118]);
					t108 = R([vbslq_u32(t110[0], t119[0], t108[0])]);
				}
				x38 = t108;
				let t120 = bits(&t105);
				if t120 != 0 {
				    let j = 31 - t120.leading_zeros() as usize;
				    (arg8_x7.wrapping_add((x37 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x38)[j]);
				}
				let t121 = splat(4294967295u32);
				let t122: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(t105[0], t122[0])]);
				let t125: R<1> = R([vbicq_u32(t105[0], t122[0])]);
				{
					t123 = R([vbslq_u32(t124[0], t121[0], t123[0])]);
				}
				{
					let t126 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					let t127: R<1> = R([vaddq_u32(x38[0], x29[t126][0])]);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128 = bits(&t105);
				if t128 != 0 {
				    let j = 31 - t128.leading_zeros() as usize;
				    (x15.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x37)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t123)[j]);
				}
				let t129: R<1> = R([vceqq_u32(x38[0], t121[0])]);
				let mut t130 = Z1;
				let t131: R<1> = R([vandq_u32(t105[0], t129[0])]);
				let t132: R<1> = R([vbicq_u32(t105[0], t129[0])]);
				{
					t130 = R([vbslq_u32(t131[0], t103[0], t130[0])]);
				}
				{
					let t133 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
					t130 = R([vbslq_u32(t132[0], x29[t133][0], t130[0])]);
				}
				x36 = R([vaddq_u32(x36[0], t130[0])]);
				let t134 = x37;
				x37 = x37.wrapping_add(1u32);
			}
			let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x36);
			let t136 = bits(&t105);
			if t136 != 0 { let j = 31 - t136.leading_zeros() as usize; (x15.wrapping_add(336usize) as *mut u64).write_unaligned((t135[j] as usize).wrapping_mul(1) as u64); }
		}
		i20df2760bcb5ce2d(l, lid0, live);
		x39 = x9;
		let mut t137 = live;
		loop {
			let t138 = iota(x39);
			let t139 = splat(x19);
			let t140: R<1> = R([vcltq_u32(t138[0], t139[0])]);
			t137 = R([vandq_u32(t137[0], t140[0])]);
			if !any(&t137) { break; }
			x40 = 0u32;
			loop {
				if !(x40 < 8u32) { break; }
				let t141: R<1>;
				if (((arg8_x7.wrapping_add((((x40) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					t141 = splat(4294967295u32);
				} else {
					let t142: R<1>;
					let t143 = bits(&t137);
					if t143.count_ones() <= 2 {
						let mut t144 = [0u32; 16];
						let mut t145 = t143;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
							t144[j] = t146;
						}
						t142 = core::mem::transmute::<[u32; 16], R<1>>(t144);
					} else {
						let t147 = ifaeaa7447b81b56f(l, lid0, t137, x18);
						t142 = splat(t147);
					}
					let t148: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t149: R<1> = R([vaddq_u32(t142[0], t148[0])]);
					let t150 = ix_on(t137, t149);
					let t151 = ld_u32(x15 as *const u8, t150, 1);
					let t152 = splat((arg8_x7.wrapping_add((x40 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t141 = R([vaddq_u32(t152[0], t151[0])]);
				}
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 16];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x18);
						t155[j] = t157;
					}
					t153 = core::mem::transmute::<[u32; 16], R<1>>(t155);
				} else {
					let t158 = ifaeaa7447b81b56f(l, lid0, t137, x18);
					t153 = splat(t158);
				}
				let t159: R<1> = R([vmlaq_u32(vdupq_n_u32(x39.wrapping_mul(8u32).wrapping_add(x40).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t160: R<1> = R([vaddq_u32(t153[0], t159[0])]);
				let t161 = words1(t160);
				stj_u32(t137, t141, |j| (x15 as *mut u8).add(t161[j] as usize * 1));
				let t162 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t163: R<1> = R([vandq_u32(t137[0], live[0])]);
			x39 = x39.wrapping_add(x10);
		}
	}
}

/// `killed_above`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48e7f1fb76831652(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = iace4471af5b8708d(l, lid0, t0, x0.wrapping_add((x4 as u64).wrapping_mul(64u64) as usize), x2, x3);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		{
			let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		let t6: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t7 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4906b48e238487e0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i4558b46ca251e3f9(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i44d0312f3f0ca9ca(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7c59c0dbdd9200f0(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t7.as_ptr() as *const u32).read_unaligned().wrapping_mul(t8));
		t4 = t6.wrapping_add(t9);
	}
	res = t4;
	return res;
}

/// `drop_parts_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i491890f208f34025(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					i45ec392597444c18(l, lid0, arg0);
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
							let t24 = i1258c1a83ec70fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1258c1a83ec70fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

