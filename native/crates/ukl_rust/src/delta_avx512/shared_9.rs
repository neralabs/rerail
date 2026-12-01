//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7003451dab4f7830(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i8c2da9920807caa7(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i8c2da9920807caa7(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rr_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70165bf46e728780(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	x3 = i27b63692c10de0a1(l, lid0, live, t1, t2, t4, x2);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = x0 + splat64(32u64);
	let t8 = x0 + splat64(8u64);
	let t9 = lda_u64(t8, live);
	let t10 = i27b63692c10de0a1(l, lid0, live, t6, t7, t9, x1);
	let t11: R<1> = R([vcltq_u32(x3[0], t10[0])]);
	let mut t12 = Z1;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		t12 = R([vbslq_u32(t13[0], x3[0], t12[0])]);
	}
	{
		let t15 = splat(4294967295u32);
		t12 = R([vbslq_u32(t14[0], t15[0], t12[0])]);
	}
	res = t12;
	return res;
}

/// `ix_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i709a5a72207a261c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let mut t1x = [0u32; 16];
	let mut t1y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t1x.as_mut_ptr().add(16 * r), x1[r]); vst1q_u32(t1y.as_mut_ptr().add(16 * r), t0[r]); }
	for j in 0..16 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t1x.as_ptr().add(0))]);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), x2[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t0[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t3: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x1[0])]);
		let t8 = splat(a2);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(live, t9);
		let t11 = ld_u64(a1 as *const u8, t10, 1);
		let t12: R<1> = R([t11[0]]);
		let t13 = splat(a3);
		x5 = R([vandq_u32(t12[0], t13[0])]);
		let t14: R<1> = R([vmulq_u32(t6[0], x2[0])]);
		let t15: R<1> = R([vaddq_u32(t8[0], t14[0])]);
		let t16 = ix_on(live, t15);
		let t17 = ld_u64(a1 as *const u8, t16, 1);
		let t18: R<1> = R([t17[0]]);
		x6 = R([vandq_u32(t18[0], t13[0])]);
		let t19: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		{
			let t21: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		if any(&live) {
			let t22: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70ed6d6e74e7b468(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x41: [R<1>; 8] = [Z1; 8];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x42 = 0u32;
	x43 = 0u32;
	loop {
		if !(x43 < 8u32) { break; }
		let t16 = (x43 as u64).wrapping_mul(4u64) as usize / 4;
		let t17 = Z1;
		x41[t16] = t17;
		let t18 = x43;
		x43 = x43.wrapping_add(1u32);
	}
	x44 = i2f8ba3661375c634(l, lid0, x38);
	x45 = x30;
	loop {
		let t19 = iota(x45);
		let t20 = splat(x44);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		if !all(&t21) { break; }
		let t22 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x38, x45);
		let t23: R<1> = R([t22[0]]);
		let t24 = splat(u32::MAX);
		ia932ea93d56d8e5c(l, lid0, t24, x37, t23, &mut x41);
		x45 = x45.wrapping_add(x31);
	}
	let mut t25 = live;
	loop {
		let t26 = iota(x45);
		let t27 = splat(x44);
		let t28: R<1> = R([vcltq_u32(t26[0], t27[0])]);
		t25 = R([vandq_u32(t25[0], t28[0])]);
		if !any(&t25) { break; }
		let t29: R<2>;
		let t30 = bits(&t25);
		if t30.count_ones() <= 2 {
			let mut t31 = [0u32; 32];
			let mut t32 = t30;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic7474d6b40a5db1b(l, lid0, x38, x45.wrapping_add(j as u32));
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[16 + j] = (t34 >> 32) as u32;
			}
			t29 = core::mem::transmute::<[u32; 32], R<2>>(t31);
		} else {
			t29 = i76edd25a652fc16c(l, lid0, t25, x38, x45);
		}
		let t35: R<1> = R([t29[0]]);
		ia932ea93d56d8e5c(l, lid0, t25, x37, t35, &mut x41);
		let t36: R<1> = R([vandq_u32(t25[0], live[0])]);
		x45 = x45.wrapping_add(x31);
	}
	x42 = (x39.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x46 = 0u32;
	loop {
		if !(x46 < 8u32) { break; }
		let t37 = (x46 as u64).wrapping_mul(4u64) as usize / 4;
		x47 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), x41[t37], x30, x31, arg29);
		if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
		} else {
			let t38 = iota(x30);
			let t39 = Z1;
			let t40: R<1> = R([vceqq_u32(t38[0], t39[0])]);
			let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
			{
				if any(&t41) { (x40.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x46)) as u64) as usize) as *mut u64).write_unaligned((x47 as u64).wrapping_add(x42 as u64)); }
			}
		}
		let t42 = x46;
		x46 = x46.wrapping_add(1u32);
	}
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i711a510c93a69ad7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = iac6fdcdf2f8296d5(l, lid0, live, x0, x1, x2);
	if ((x3) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = i923e9125912f276d(l, lid0, live, x0, x3);
	x4 = i38ba6b1394624347(l, lid0, live, t0.as_ptr(), x2);
	x5 = x1;
	let mut t1 = live;
	loop {
		let t2 = splat(if x5 != x3 { u32::MAX } else { 0 });
		t1 = R([vandq_u32(t1[0], t2[0])]);
		if !any(&t1) { break; }
		let t3 = i923e9125912f276d(l, lid0, t1, x0, x5);
		let t4 = splat(x2);
		let t5 = iace4471af5b8708d(l, lid0, t1, t3.as_ptr(), x4, t4);
		let t6: R<1> = R([vandq_u32(t1[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t8: R<1> = R([vandq_u32(t1[0], live[0])]);
		if any(&t8) {
			x5 = (t3.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		}
		let t9: R<1> = R([vandq_u32(t1[0], live[0])]);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i720604735fbce147(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1>;
			let t15 = bits(&t12);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t17 = [0u32; 16];
				let mut t18 = t15;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					let t19 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t16[j], x2.wrapping_add(j as u32));
					t17[j] = if t19 { u32::MAX } else { 0 };
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
			} else {
				t14 = id6c3322b79c14b0c(l, lid0, t12, x0b, x0i, x6, t0);
			}
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t20 = Z1;
		let t21: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t22: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t23 = splat(1u32);
			t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
		}
		{
			let t24 = Z1;
			t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
		}
		let t25: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		x5 = R([vbslq_u32(t9[0], t25[0], x5[0])]);
		let t26: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t27 = splat(1u32);
		let t28: R<1> = R([vaddq_u32(x6[0], t27[0])]);
		let t29 = x6;
		x6 = t28;
	}
	res = x5;
	return res;
}

/// `kill_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722995c195125eb2(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
			t1 = i77a8abf871356497(l, lid0, splat(u32::MAX), x0, x6, x2);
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

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i725ecab5b6fcc449(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i05c981a15f51404a(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `ukl_sg_shuffle_up_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72b9daacfd9152c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `order_fences_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73024ecf36cf9821(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, x27: u32, x28: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x30 = ia633b00d1c38c00e(l, lid0, arg5, x3, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i862f2b8e72c398b1(l, lid0, live, t0.as_ptr(), arg1, arg2);
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13: R<1>;
		if (4u32.wrapping_mul(64u32)) == 4u32 && ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t14 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
			t13 = R(core::array::from_fn(|r| vld1q_u32((t14 as *const u32).add(16 * r))));
		} else {
			let mut t15 = Z1;
			if ((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32.wrapping_mul(64u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t16 = (x34 as *const u8).add((x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned()) as usize) * 1);
				let t17 = (4u32.wrapping_mul(64u32) as usize) * 1;
				t15 = ldj_u32(|j| t16.add(j * t17) as *const u8);
			} else {
				let t18: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(4u32).wrapping_mul(64u32).wrapping_add((t12.as_ptr().wrapping_add(104usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32.wrapping_mul(64u32)))]);
				let t19 = ix_on(live, t18);
				t15 = ld_u32(x34 as *const u8, t19, 1);
			}
			t13 = t15;
		}
		let t20: u32 = (t12.as_ptr().wrapping_add(64usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t21 = splat(t20);
		let t22 = i6d9e1a7d5fd23740(l, lid0, live, t12.as_ptr(), t13, t21);
		let t23: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add((t12.as_ptr().wrapping_add(108usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
		let t24 = words1(t23);
		stj_u64(live, t22, |j| (x34 as *mut u8).add(t24[j] as usize * 1));
	}
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i737227592e93b66b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ica487bd07717312f(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ica487bd07717312f(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `ukl_tg_agree`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i746938c2b4126d0b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, arg29: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x0)[j]);
		}
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x3 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i20df2760bcb5ce2d(l, lid0, live);
	res = x3;
	return res;
}

/// `chunk_rows`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b98f2d17020c08(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([vshlq_u32(x0[0], vdupq_n_s32(-2))]);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(2u32);
	let t3: R<1> = R([vsubq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([t3[0]]);
	res = shlv64(splat64(1u64), t4);
	return res;
}

/// `square_map_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7685d397ad049564(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76a13cc84f2dae8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `kept_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76acb1ffd9f75e7b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>, x5: R<1>, x6: *const u8, x7: R<1>, x8: *const u8, x9: R<1>, x10: u32) -> R<1> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i53b1da29d4c24abc(l, lid0, live, x0, a0, x2, x4);
	x12 = Z1;
	x13 = i083acbbb4d434b6f(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x13[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let mut t4 = Z1;
		let t5 = ifd2df0bf1b47caff(l, lid0, t1, x0, x1, x13);
		let t6: R<1> = R([vmvnq_u32(t5[0])]);
		let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
		if any(&t7) {
			t4 = R([vorrq_u32(t4[0], t7[0])]);
		}
		let t8: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t4[0])]);
		if any(&t8) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t9: R<1> = R([vaddq_u32(x7[0], x12[0])]);
					let t10 = splat(a0);
					let t11 = splat(x14);
					let t12 = i980ec928efbab087(l, lid0, t8, x0, t10, x13, t11);
					let t13 = bits(&t8);
					if t13.count_ones() <= 2 {
						let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t9);
						let t15 = core::mem::transmute::<R<2>, [u32; 32]>(t12);
						let mut t16 = t13;
						while t16 != 0 {
							let j = t16.trailing_zeros() as usize;
							t16 &= t16 - 1;
							ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t14[j], x14, ((t15[16 + j] as u64) << 32 | t15[j] as u64) as i64);
						}
					} else {
						let t17 = splat64(x6 as usize as u64);
						if2cccd7e64f25353(l, lid0, t8, t17, t9, x14, t12);
					}
					let t18 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t19: R<1> = R([vaddq_u32(x7[0], x12[0])]);
				let t20 = bits(&t8);
				if t20.count_ones() <= 2 {
					let t21 = core::mem::transmute::<R<1>, [u32; 16]>(t19);
					let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t23 = t20;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						ia01749e3fb8a189c(l, lid0, splat(u32::MAX), x6, t21[j], t22[j] as i32);
					}
				} else {
					let t24 = splat64(x6 as usize as u64);
					i32ca016f1705c17e(l, lid0, t8, t24, t19, x5);
				}
			}
			let t25 = splat(x10);
			let t26: R<1> = R([vceqq_u32(x5[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[0])]);
			let t28: R<1> = R([vandq_u32(t8[0], t27[0])]);
			{
				let t29: R<1> = R([vaddq_u32(x9[0], x12[0])]);
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t29);
					let t32 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i80ebbc824f838156(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[16 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					idd78f41517331159(l, lid0, t28, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = R([vsubq_u32(x12[0], t8[0])]);
		}
		let t35: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t36 = i083acbbb4d434b6f(l, lid0, t35, t0.as_ptr() as *const u8, 0u32);
		x13 = R([vbslq_u32(t35[0], t36[0], x13[0])]);
	}
	res = x12;
	return res;
}

/// `parts_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76edd25a652fc16c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (8u32) == 8u32 && ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t5 = (8u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `merge_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76fb03b849c6e2d3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i68b1b0592c76ad56(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = i10ec81a4ee76e698(l, lid0, splat(u32::MAX), t17, t19);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ie73a0dc68b48bce9(l, lid0, t16.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x39, x35, x30, x31, arg29);
}

/// `order_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77579a00a83dbecb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_92: u32 = 0;
	let mut x6_112: u32 = 0;
	let mut x6_120: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i862f2b8e72c398b1(l, lid0, live, x0, x1, x2);
	x6_92 = (t0.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	x6_112 = (t0.as_ptr().wrapping_add(112) as *const u32).read_unaligned();
	x6_120 = (t0.as_ptr().wrapping_add(120) as *const bool).read_unaligned();
	x7 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_120 {
		t1 = 0u32;
	} else {
		t1 = ia4a1ab86f8177c7b(l, lid0, live, x7, x6_112, x6_92);
	}
	res = t1;
	return res;
}

/// `sk_page_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777848ea7a34f962(l: &Launch, lid0: u32, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x3 = i59dd0bb06de017a5(l, lid0, splat(u32::MAX), x0, x1);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	x4 = (x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
	if ((x4) == (0u64)) {
		let t0 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
		(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(2384usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
	res = 1i32 != 0;
	return res;
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77a8abf871356497(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x4 = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x3) != (x4)) {
		res = x3 < x4;
		return res;
	}
	x5 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	x6 = (a0.wrapping_add((a2.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) != (x6)) {
		res = x5 < x6;
		return res;
	}
	res = x1 < x2;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7896c990be050c68(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 280);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let mut t5 = Z2;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8 = splat64(0i64 as u64);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t5[r])));
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 280);
		let t11 = i837d91e9cd817935(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d3567123ae05ac(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	let t4 = cat_w(lo(t3), hi(t3));
	let t5 = id4b06221d51aeabb(l, lid0, live, t4, x1);
}

/// `consolidate_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79199ceee322bfab(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			loop {
				if !(x29 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x30 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 16];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 16];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t21: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ie5efcbbcdb1812c0(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, x3, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = arg1.wrapping_add((x29.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = arg2.wrapping_add((x29.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t26: *const u8 = arg4.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = arg5.wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ie5efcbbcdb1812c0(l, lid0, t13, t0.as_ptr(), t24, t25, x3, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i64171258a33c2bed(l, lid0, x30, x3, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i6a5329ccc31de9e1(l, lid0, arg5, x3);
			}
		}
	}
}

/// `clif_f16_width`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7951f63b382b448e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i3fdfca3265b8e8ff(l, lid0, live, x0, x1, x2, 16u32);
	let t1: R<1> = R([vshlq_u32(t0[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x3) & 31) as i32)))]);
	let t2 = splat(15u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i798f0f1320337155(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i219b64a821183566(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i94c0de98f8bc2411(l, lid0, t18.as_ptr(), x30, x31, arg29);
	let t19 = iota(x30);
	let t20 = Z1;
	let t21: R<1> = R([vcneq_u32(t19[0], t20[0])]);
	let t22: R<1> = R([vmvnq_u32(t21[0])]);
	let mut t23: R<1> = t21;
	if any(&t22) {
		let t24: R<1>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 16];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t18.as_ptr());
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t26);
		} else {
			let t29 = if9cb0dc09e4ef856(l, lid0, t22, t18.as_ptr());
			t24 = splat(if t29 { u32::MAX } else { 0 });
		}
		t23 = R([vbslq_u32(t22[0], t24[0], t23[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t23[0])]);
	}
	if any(&live) {
		let t30 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = idf15d465efeb3803(l, lid0, live, t16.as_ptr());
		let t32 = ibb398414e703c345(l, lid0, live, t18.as_ptr());
		let t33 = if0f919d1e21f7900(l, lid0, live, t30, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t31.as_ptr() as *const u32).read_unaligned().wrapping_mul(t32));
		i0a7c37411e03f9db(l, lid0, live, t16.as_ptr(), t18.as_ptr(), x39, t33.as_ptr(), 3u32, arg5);
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = id0bc0e032c7d5e0c(l, lid0, live, t16.as_ptr(), x39);
			if5b7bda22fff92c3(l, lid0, live, x39, t35.as_ptr(), arg5);
		}
	}
}

/// `merge_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799cd403a9f3cf0f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg6: *const u8, arg7: *const u8, arg8: *const u8, arg9: *const u8, arg10: *const u8, arg11: *const u8, arg12: *const u8, arg13: *const u8, arg14: *const u8, arg15: *const u8, arg16: *const u8, arg17: *const u8, arg18: *const u8, arg19: *const u8, arg20: *const u8, arg21: *const u8, arg22: *const u8, arg23: *const u8, arg24: *const u8, arg25: *const u8, arg26: *const u8, arg29: *const u8, arg29_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x38_0: *const u8 = core::ptr::null();
	let mut x38_24: u32 = 0;
	let mut x38_28: u32 = 0;
	let mut x38_32: u32 = 0;
	let mut x37_204: u32 = 0;
	let mut x44 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8c77112a7f5fe8d8(l, lid0, arg0, arg6, arg7, arg8, arg9, arg10, arg11, arg12, arg13, arg14, arg15, arg16, arg17, arg18, arg19, arg20, arg21, arg22, arg23, arg24, arg25, arg26);
	x33 = ia633b00d1c38c00e(l, lid0, arg5, x3, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i15ab0b271dd7a7a8(l, lid0, arg5, x3, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z1;
		let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<1>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
				t5 = t6;
			}
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t4[0], t5[0])]);
			let t13: R<1> = R([vbicq_u32(t4[0], t5[0])]);
			{
				let t14 = splat(1u32);
				t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t2[0], t11[0])]);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (arg29.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i219b64a821183566(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	x37_204 = (t16.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, x37_204);
	x38_0 = (t18.as_ptr() as *const *const u8).read_unaligned();
	x38_24 = (t18.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x38_28 = (t18.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x38_32 = (t18.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = 0u32;
	x41 = 0u32;
	x42 = 0u32;
	loop {
		if !(x42 < 64u32) { break; }
		x43 = x30.wrapping_add(x35.wrapping_mul(64u32).wrapping_add(x42));
		let t19 = iota(x30.wrapping_add(x42));
		let t20 = splat(64u32);
		let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
		let t22 = iota(x43);
		let t23 = splat(x37_204);
		let t24: R<1> = R([vcltq_u32(t22[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
		let mut t26 = Z1;
		let t27: R<1> = R([vmvnq_u32(t25[0])]);
		if any(&t25) {
			let t28: R<1>;
			if (4u32) == 4u32 && ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
				let t29 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
				t28 = R(core::array::from_fn(|r| vld1q_u32((t29 as *const u32).add(16 * r))));
			} else {
				let mut t30 = Z1;
				if ((x43.wrapping_mul(4u32).wrapping_add(x38_24)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t25) {
					let t31 = (x38_0 as *const u8).add((x43.wrapping_mul(4u32).wrapping_add(x38_24) as usize) * 1);
					let t32 = (4u32 as usize) * 1;
					t30 = ldj_u32(|j| t31.add(j * t32) as *const u8);
				} else {
					let t33: R<1> = R([vmlaq_u32(vdupq_n_u32(x43.wrapping_mul(4u32).wrapping_add(x38_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t34 = ix_on(t25, t33);
					t30 = ld_u32(x38_0 as *const u8, t34, 1);
				}
				t28 = t30;
			}
			t26 = R([vbslq_u32(t25[0], t28[0], t26[0])]);
		}
		{
			let t35 = splat(0i32 as u32);
			t26 = R([vbslq_u32(t27[0], t35[0], t26[0])]);
		}
		x44 = t26;
		let t36 = splat(0i32 as u32);
		let t37: R<1> = R([vcneq_u32(x44[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vmvnq_u32(t37[0])]);
		{
			let t40 = splat(1u32);
			t38 = R([vbslq_u32(t37[0], t40[0], t38[0])]);
		}
		{
			let t41 = Z1;
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		let t42 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), t38, x30, x31, arg29);
		x40 = x40.wrapping_add(t42);
		let t43: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x44[0]), vreinterpretq_s32_u32(t36[0]))]);
		let mut t44 = Z1;
		let t45: R<1> = R([vmvnq_u32(t43[0])]);
		{
			let t46 = splat(1u32);
			t44 = R([vbslq_u32(t43[0], t46[0], t44[0])]);
		}
		{
			let t47 = Z1;
			t44 = R([vbslq_u32(t45[0], t47[0], t44[0])]);
		}
		let t48 = ic3ce0412218a82a2(l, lid0, splat(u32::MAX), t44, x30, x31, arg29);
		x41 = x41.wrapping_add(t48);
		x42 = x42.wrapping_add(x31);
	}
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t49 = iota(x30);
		let t50 = Z1;
		let t51: R<1> = R([vceqq_u32(t49[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
		{
			if any(&t52) { (x38_0.wrapping_add((x38_28.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x40); }
			if any(&t52) { (x38_0.wrapping_add((x38_32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(x41); }
		}
	}
}

/// `sk_ranks_begin`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i799eab891560be4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 8192u32) { break; }
		(x0.wrapping_add(51536usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
}

/// `clif_f16_size`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79d3d6d50ca35e43(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = i2def1cbf4aebde38(l, lid0, live, x0, x1, x2, x3);
	let t0 = splat(1u32);
	let t1: R<1> = R([vandq_u32(x4[0], t0[0])]);
	let t2 = ne64(cat_w(t1, Z1), splat64(0u64));
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], t0[0], t3[0])]);
	}
	if any(&t5) {
		let t6 = shr64(x4, 1u64 as u32);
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

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79da8593d951f1f8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 64]; 16] {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z1; 16];
	let mut x4_16 = Z2;
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 208);
	let t3 = ifc20916d857b0a51(l, lid0, live, x0b, x0i, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	x4_0 = ld_u32((t3.as_ptr() as *const u8) as *const u8, t5, 64);
	let t6 = ix_on(live, t4);
	x4_4 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(4) as *const u8, t6, 64);
	let t7 = ix_on(live, t4);
	x4_8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(8) as *const u8, t7, 64);
	let t8 = ix_on(live, t4);
	x4_12 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(12) as *const u8, t8, 64);
	let t9 = ix_on(live, t4);
	x4_16 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(16) as *const u8, t9, 64);
	let t10 = addrs_w(x4_16, live);
	let t11 = ix_on(live, t4);
	x4_24 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(24) as *const u8, t11, 64);
	let t12 = ix_on(live, t4);
	x4_28 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(28) as *const u8, t12, 64);
	let t13 = ix_on(live, t4);
	x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t13, 64);
	let t14 = ix_on(live, t4);
	x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t14, 64);
	let t15 = ix_on(live, t4);
	x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t15, 64);
	let t16 = ix_on(live, t4);
	x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t16, 64);
	let t17 = ix_on(live, t4);
	x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t17, 64);
	let t18 = ix_on(live, t4);
	x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t18, 64);
	let t19 = ix_on(live, t4);
	x4_56 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56) as *const u8, t19, 64);
	let t20 = ix_on(live, t4);
	x4_60 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(60) as *const u8, t20, 64);
	x5 = 0u32;
	let mut t21 = live;
	loop {
		let t22 = splat(if true { u32::MAX } else { 0 });
		t21 = R([vandq_u32(t21[0], t22[0])]);
		if !any(&t21) { break; }
		x6 = R([vsubq_u32(x4_36[0], x4_32[0])]);
		let mut t23 = [[0u8; 64]; 16];
		let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
		let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
		let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
		let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
		let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
		let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
		let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
		let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x4_32);
		let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x4_36);
		let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x4_40);
		let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x4_44);
		let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x4_48);
		let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x4_52);
		let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x4_56);
		let t38 = core::mem::transmute::<R<1>, [u32; 16]>(x4_60);
		for j in 0..16 { (t23[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t24[j]); (t23[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t25[j]); (t23[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t26[j]); (t23[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t27[j]); (t23[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t23[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t29[j]); (t23[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t30[j]); (t23[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t31[j]); (t23[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t32[j]); (t23[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t33[j]); (t23[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t34[j]); (t23[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t35[j]); (t23[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t36[j]); (t23[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t37[j]); (t23[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t38[j]); }
		let t39: R<1>;
		let t40 = bits(&t21);
		if t40.count_ones() <= 2 {
			let mut t41 = [0u32; 16];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t23.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t44 = ia55efe13f274c1d4(l, lid0, splat(u32::MAX), t43);
				t41[j] = t44;
			}
			t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
		} else {
			t39 = ie1129b3e1e0f8cd4(l, lid0, t21, t23.as_ptr() as *const u8, 0u32);
		}
		x7 = t39;
		let t45: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t46: R<1> = R([vcltq_u32(x1[0], t45[0])]);
		let t47 = ix_on(t21, t0);
		let t48 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t47, 208);
		let t49 = splat(x5.wrapping_add(1u32));
		let t50: R<1> = R([vceqq_u32(t49[0], t48[0])]);
		let t51: R<1> = R([vorrq_u32(t46[0], t50[0])]);
		let t52: R<1> = R([vandq_u32(t21[0], t51[0])]);
		if any(&t52) {
			let t53: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t52[0], t53[0], (*x3)[0])]);
			let mut t54 = Z1;
			let t55: R<1> = R([vandq_u32(t52[0], (*x3)[0])]);
			let t56: R<1> = R([vbicq_u32(t52[0], (*x3)[0])]);
			if any(&t55) {
				let t57: R<1>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
						t60[j] = t62;
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					t57 = i802454d4e888592b(l, lid0, t55, x4_16);
				}
				let t63: R<1> = R([vaddq_u32(t57[0], x1[0])]);
				let t64: R<1> = R([vsubq_u32(t63[0], x6[0])]);
				let t65: R<2>;
				let t66 = bits(&t55);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
					let mut t69 = [0u32; 32];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t67[16 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j], 1u32);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[16 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t65 = core::mem::transmute::<[u32; 32], R<2>>(t69);
				} else {
					let t72 = splat(1u32);
					t65 = ifcc406ae282bdf4e(l, lid0, t55, x4_16, t64, t72);
				}
				let t73: R<1> = R([t65[0]]);
				t54 = R([vbslq_u32(t55[0], t73[0], t54[0])]);
			}
			{
				let t74: R<1> = R([vaddq_u32(x4_32[0], x1[0])]);
				t54 = R([vbslq_u32(t56[0], t74[0], t54[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t52[0], t54[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let mut t75 = [[0u8; 64]; 16];
			let t76 = core::mem::transmute::<R<1>, [u32; 16]>(x4_0);
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x4_4);
			let t78 = core::mem::transmute::<R<1>, [u32; 16]>(x4_8);
			let t79 = core::mem::transmute::<R<1>, [u32; 16]>(x4_12);
			let t80 = core::mem::transmute::<R<2>, [u32; 32]>(x4_16);
			let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x4_24);
			let t82 = core::mem::transmute::<R<1>, [u32; 16]>(x4_28);
			let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x4_32);
			let t84 = core::mem::transmute::<R<1>, [u32; 16]>(x4_36);
			let t85 = core::mem::transmute::<R<1>, [u32; 16]>(x4_40);
			let t86 = core::mem::transmute::<R<1>, [u32; 16]>(x4_44);
			let t87 = core::mem::transmute::<R<1>, [u32; 16]>(x4_48);
			let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x4_52);
			let t89 = core::mem::transmute::<R<1>, [u32; 16]>(x4_56);
			let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x4_60);
			for j in 0..16 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t80[16 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8); (t75[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t82[j]); (t75[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t83[j]); (t75[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t84[j]); (t75[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t85[j]); (t75[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t86[j]); (t75[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t87[j]); (t75[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t88[j]); (t75[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t89[j]); (t75[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t90[j]); }
			let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t52);
			for j in 0..16 { if t91[j] != 0 { res[j] = (((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t52[0])]);
		}
		let t92: R<1> = R([vandq_u32(t21[0], live[0])]);
		if any(&t92) {
			let t93: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t93[0])]);
			let t94 = ifc20916d857b0a51(l, lid0, t92, x0b, x0i, x4_40);
			let t95 = ix_on(t92, t4);
			x4_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t95, 64);
			let t96 = ix_on(t92, t4);
			x4_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t96, 64);
			let t97 = ix_on(t92, t4);
			x4_8 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(8) as *const u8, t97, 64);
			let t98 = ix_on(t92, t4);
			x4_12 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(12) as *const u8, t98, 64);
			let t99 = ix_on(t92, t4);
			x4_16 = ld_u64((t94.as_ptr() as *const u8).wrapping_add(16) as *const u8, t99, 64);
			let t100 = addrs_w(x4_16, t92);
			let t101 = ix_on(t92, t4);
			x4_24 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(24) as *const u8, t101, 64);
			let t102 = ix_on(t92, t4);
			x4_28 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(28) as *const u8, t102, 64);
			let t103 = ix_on(t92, t4);
			x4_32 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(32) as *const u8, t103, 64);
			let t104 = ix_on(t92, t4);
			x4_36 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(36) as *const u8, t104, 64);
			let t105 = ix_on(t92, t4);
			x4_40 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(40) as *const u8, t105, 64);
			let t106 = ix_on(t92, t4);
			x4_44 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(44) as *const u8, t106, 64);
			let t107 = ix_on(t92, t4);
			x4_48 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(48) as *const u8, t107, 64);
			let t108 = ix_on(t92, t4);
			x4_52 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(52) as *const u8, t108, 64);
			let t109 = ix_on(t92, t4);
			x4_56 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(56) as *const u8, t109, 64);
			let t110 = ix_on(t92, t4);
			x4_60 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(60) as *const u8, t110, 64);
		}
		let t111: R<1> = R([vandq_u32(t21[0], live[0])]);
		let t112 = x5;
		x5 = x5.wrapping_add(1u32);
		t21 = R([vandq_u32(t21[0], live[0])]);
	}
	res
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79dee5d0bcb56b80(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < 55296u32;
	if !t0 {
		let mut t1: bool = x0 >= 57344u32;
		if t1 {
			t1 = x0 <= 1114111u32;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `ix_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a1a64c0291f49c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t5[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(16 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t18 = splat(x6);
	let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
	let mut t20 = Z1;
	let t21: R<1> = R([vandq_u32(live[0], t19[0])]);
	let t22: R<1> = R([vbicq_u32(live[0], t19[0])]);
	{
		t20 = R([vbslq_u32(t21[0], x3[0], t20[0])]);
	}
	{
		let t23 = splat(x6);
		let t24: R<1> = R([vaddq_u32(x7[0], t23[0])]);
		t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
	}
	x11 = t20;
	x12 = x7;
	let mut t25 = live;
	loop {
		let t26: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t25 = R([vandq_u32(t25[0], t26[0])]);
		if !any(&t25) { break; }
		let mut t27 = Z1;
		let t28: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t29: R<1> = R([vandq_u32(t25[0], t28[0])]);
		if any(&t29) {
			t27 = R([vorrq_u32(t27[0], t29[0])]);
		}
		let t30: R<1> = R([vbicq_u32(vandq_u32(t25[0], live[0]), t27[0])]);
		if any(&t30) {
			x13 = x12;
			let t31: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t32 = splat(x4);
			let t33: R<1> = R([vcltq_u32(t31[0], t32[0])]);
			let mut t34 = Z1;
			let t35: R<1> = R([vandq_u32(t30[0], t33[0])]);
			let t36: R<1> = R([vbicq_u32(t30[0], t33[0])]);
			{
				t34 = R([vbslq_u32(t35[0], x11[0], t34[0])]);
			}
			{
				let t37 = splat(x4);
				let t38: R<1> = R([vaddq_u32(x12[0], t37[0])]);
				t34 = R([vbslq_u32(t36[0], t38[0], t34[0])]);
			}
			x14 = t34;
			let mut t39 = t30;
			loop {
				let t40: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t41[0], vdupq_n_s32(-1))]);
				let t42 = splat(4u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x15[0])]);
				let t44 = splat(x2);
				let t45: R<1> = R([vaddq_u32(t44[0], t43[0])]);
				let t46 = ix_on(t39, t45);
				let t47 = ld_u32(x1 as *const u8, t46, 1);
				let t48: R<1>;
				let t49 = bits(&t39);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
					let t51 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t52 = [0u32; 16];
					let mut t53 = t49;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, t50[j], t51[j]);
						t52[j] = if t54 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 16], R<1>>(t52);
				} else {
					t48 = i709a5a72207a261c(l, lid0, t39, x0, t47, x9);
				}
				let t55: R<1> = R([vandq_u32(t39[0], t48[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x15[0], t56[0])]);
					x13 = R([vbslq_u32(t55[0], t57[0], x13[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t39[0], t48[0])]);
				{
					x14 = R([vbslq_u32(t58[0], x15[0], x14[0])]);
				}
			}
			let t59: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t60: R<1> = R([vaddq_u32(x10[0], t59[0])]);
			x10 = R([vbslq_u32(t30[0], t60[0], x10[0])]);
		}
		let t61: R<1> = R([vandq_u32(t25[0], live[0])]);
		let t62 = splat(x4);
		let t63: R<1> = R([vaddq_u32(x12[0], t62[0])]);
		x12 = R([vbslq_u32(t61[0], t63[0], x12[0])]);
	}
	res = x10;
	return res;
}

