//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_stats_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbfd6661ebd24436(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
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
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ie465fe82713dc185(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = idf15d465efeb3803(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t21 = ibb398414e703c345(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t22 = if0f919d1e21f7900(l, lid0, splat(u32::MAX), t19, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t20.as_ptr() as *const u32).read_unaligned().wrapping_mul(t21));
	let t23 = if564251c6af5ebfb(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t24 = i3d894787257a3a37(l, lid0, splat(u32::MAX), x39, t23);
	i48bc0f65e3759d0e(l, lid0, x39, t22.as_ptr(), t24.as_ptr(), x35, x30, x31, shared_x28);
}

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc311918ad8819c5(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, mut x2: u32) -> u32 {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_40: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	if a0 {
		res = x2;
		return res;
	}
	if ((x2) < ((a1).wrapping_sub(a2))) {
		res = a2.wrapping_add(x2);
		return res;
	}
	x2 = x2.wrapping_sub(a1.wrapping_sub(a2));
	x3 = a3;
	't0: loop {
		let mut t1: bool = x3 != a4;
		if t1 {
			t1 = x3 != 4294967295u32;
		}
		if !t1 { break; }
		let t2 = ia179ce5acfc5ed58(l, lid0, splat(u32::MAX), x0, x3);
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const *const u8).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x5 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), x4_16);
		let t3 = ie017ed5be37861dc(l, lid0, splat(u32::MAX), x4_16);
		x6 = t3.wrapping_sub(x5);
		if ((x2) < (x6)) {
			let t4 = ie7bfb73aaacde0d2(l, lid0, splat(u32::MAX), x4_16, x5.wrapping_add(x2), 1u32);
			x7 = t4 as u32;
			let t5: u32;
			if ((x7) < (a2)) {
				t5 = x7;
			} else {
				t5 = 4294967295u32;
			}
			res = t5;
			return res;
		}
		x2 = x2.wrapping_sub(x6);
		x3 = x4_40;
	}
	res = 4294967295u32;
	return res;
}

/// `consolidate_pscan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccc6950350196175(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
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
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ie465fe82713dc185(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = idf15d465efeb3803(l, lid0, splat(u32::MAX), t16.as_ptr());
	let t21 = ibb398414e703c345(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t22 = if0f919d1e21f7900(l, lid0, splat(u32::MAX), t19, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned(), (t20.as_ptr() as *const u32).read_unaligned().wrapping_mul(t21));
	i9114776ecfc31c91(l, lid0, t18.as_ptr(), x39, x30, x31, shared, arg5);
	i47b06e8bdd5b59f3(l, lid0, t18.as_ptr(), t22.as_ptr(), x30, x31, shared_x28);
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8910f3ab096a4e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i0995cd39dd871bd6(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i6d53afe4c539851c(l, lid0, live, x0b, x0i, x3);
		x4 = idad458b78ad4e7df(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6: R<1> = R([vcneq_u32(x5[0], x3[0])]);
			t5 = R([vandq_u32(t5[0], t6[0])]);
			if !any(&t5) { break; }
			let t7 = i6d53afe4c539851c(l, lid0, t5, x0b, x0i, x5);
			let t8 = i2d14d2ed30c22c31(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9: R<1> = R([vandq_u32(t5[0], t8[0])]);
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t9[0], t10[0], res[0])]);
				live = R([vbicq_u32(live[0], t9[0])]);
			}
			let t11: R<1> = R([vandq_u32(t5[0], live[0])]);
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14: R<1> = R([vandq_u32(t5[0], live[0])]);
			t5 = R([vandq_u32(t5[0], live[0])]);
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `cache_slots`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdebbcf750390b4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `blk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice66b0c7e9b39d53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize).wrapping_add(160usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize).wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a5: *const u8 = (x0.wrapping_add(8usize).wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a6: *const u8 = (x0.wrapping_add(8usize).wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a7: *const u8 = (x0.wrapping_add(8usize).wrapping_add(40usize) as *const *const u8).read_unaligned();
    let a8: *const u8 = (x0.wrapping_add(8usize).wrapping_add(48usize) as *const *const u8).read_unaligned();
    let a9: *const u8 = (x0.wrapping_add(8usize).wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a10: *const u8 = (x0.wrapping_add(8usize).wrapping_add(64usize) as *const *const u8).read_unaligned();
    let a11: *const u8 = (x0.wrapping_add(8usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a12: *const u8 = (x0.wrapping_add(8usize).wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a13: *const u8 = (x0.wrapping_add(8usize).wrapping_add(88usize) as *const *const u8).read_unaligned();
    let a14: *const u8 = (x0.wrapping_add(8usize).wrapping_add(96usize) as *const *const u8).read_unaligned();
    let a15: *const u8 = (x0.wrapping_add(8usize).wrapping_add(104usize) as *const *const u8).read_unaligned();
    let a16: *const u8 = (x0.wrapping_add(8usize).wrapping_add(112usize) as *const *const u8).read_unaligned();
    let a17: *const u8 = (x0.wrapping_add(8usize).wrapping_add(120usize) as *const *const u8).read_unaligned();
    let a18: *const u8 = (x0.wrapping_add(8usize).wrapping_add(128usize) as *const *const u8).read_unaligned();
    let a19: *const u8 = (x0.wrapping_add(8usize).wrapping_add(136usize) as *const *const u8).read_unaligned();
    let a20: *const u8 = (x0.wrapping_add(8usize).wrapping_add(144usize) as *const *const u8).read_unaligned();
    let a21: *const u8 = (x0.wrapping_add(8usize).wrapping_add(152usize) as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = ie7baaccf3d7af67f(l, lid0, live, t0, x1);
	let t2 = t1 + splat64(16u64);
	x2 = lda_u64(t2, live);
	let t3 = shr64(x2, 32u64 as u32);
	let t4: R<1> = R([t3[0]]);
	let t5 = splat((a1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6: R<1> = R([vceqq_u32(t5[0], t4[0])]);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	{
		let t10 = splat64(((a2 as usize).wrapping_sub((((a1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t10[r], t7[r])));
	}
	{
		let t11: R<2>;
		if (((a1.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
			t11 = splat64(0u64);
		} else {
			let t12 = shr64(x2, 32u64 as u32);
			let t13: R<1> = R([t12[0]]);
			let t14 = splat((a1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15: R<1> = R([vceqq_u32(t14[0], t13[0])]);
			let mut t16 = Z2;
			let t17: R<1> = R([vandq_u32(t9[0], t15[0])]);
			let t18: R<1> = R([vbicq_u32(t9[0], t15[0])]);
			{
				let t19 = splat64(((a3 as usize).wrapping_sub((((a1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
				t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
			}
			{
				let t20: R<2>;
				if (((a1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					t20 = splat64(0u64);
				} else {
					let t21 = shr64(x2, 32u64 as u32);
					let t22: R<1> = R([t21[0]]);
					let t23 = splat((a1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t24: R<1> = R([vceqq_u32(t23[0], t22[0])]);
					let mut t25 = Z2;
					let t26: R<1> = R([vandq_u32(t18[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t18[0], t24[0])]);
					{
						let t28 = splat64(((a4 as usize).wrapping_sub((((a1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
						t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t28[r], t25[r])));
					}
					{
						let t29: R<2>;
						if (((a1.wrapping_add((4u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
							t29 = splat64(0u64);
						} else {
							let t30 = shr64(x2, 32u64 as u32);
							let t31: R<1> = R([t30[0]]);
							let t32 = splat((a1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t33: R<1> = R([vceqq_u32(t32[0], t31[0])]);
							let mut t34 = Z2;
							let t35: R<1> = R([vandq_u32(t27[0], t33[0])]);
							let t36: R<1> = R([vbicq_u32(t27[0], t33[0])]);
							{
								let t37 = splat64(((a5 as usize).wrapping_sub((((a1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
								t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
							}
							{
								let t38: R<2>;
								if (((a1.wrapping_add((6u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
									t38 = splat64(0u64);
								} else {
									let t39 = shr64(x2, 32u64 as u32);
									let t40: R<1> = R([t39[0]]);
									let t41 = splat((a1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t42: R<1> = R([vceqq_u32(t41[0], t40[0])]);
									let mut t43 = Z2;
									let t44: R<1> = R([vandq_u32(t36[0], t42[0])]);
									let t45: R<1> = R([vbicq_u32(t36[0], t42[0])]);
									{
										let t46 = splat64(((a6 as usize).wrapping_sub((((a1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
										t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t46[r], t43[r])));
									}
									{
										let t47: R<2>;
										if (((a1.wrapping_add((8u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
											t47 = splat64(0u64);
										} else {
											let t48 = shr64(x2, 32u64 as u32);
											let t49: R<1> = R([t48[0]]);
											let t50 = splat((a1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
											let t51: R<1> = R([vceqq_u32(t50[0], t49[0])]);
											let mut t52 = Z2;
											let t53: R<1> = R([vandq_u32(t45[0], t51[0])]);
											let t54: R<1> = R([vbicq_u32(t45[0], t51[0])]);
											{
												let t55 = splat64(((a7 as usize).wrapping_sub((((a1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
												t52 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t55[r], t52[r])));
											}
											{
												let t56: R<2>;
												if (((a1.wrapping_add((10u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
													t56 = splat64(0u64);
												} else {
													let t57 = shr64(x2, 32u64 as u32);
													let t58: R<1> = R([t57[0]]);
													let t59 = splat((a1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
													let t60: R<1> = R([vceqq_u32(t59[0], t58[0])]);
													let mut t61 = Z2;
													let t62: R<1> = R([vandq_u32(t54[0], t60[0])]);
													let t63: R<1> = R([vbicq_u32(t54[0], t60[0])]);
													{
														let t64 = splat64(((a8 as usize).wrapping_sub((((a1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
														t61 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t64[r], t61[r])));
													}
													{
														let t65: R<2>;
														if (((a1.wrapping_add((12u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
															t65 = splat64(0u64);
														} else {
															let t66 = shr64(x2, 32u64 as u32);
															let t67: R<1> = R([t66[0]]);
															let t68 = splat((a1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
															let t69: R<1> = R([vceqq_u32(t68[0], t67[0])]);
															let mut t70 = Z2;
															let t71: R<1> = R([vandq_u32(t63[0], t69[0])]);
															let t72: R<1> = R([vbicq_u32(t63[0], t69[0])]);
															{
																let t73 = splat64(((a9 as usize).wrapping_sub((((a1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																t70 = R(core::array::from_fn(|r| vbslq_u32(t71[0], t73[r], t70[r])));
															}
															{
																let t74: R<2>;
																if (((a1.wrapping_add((14u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																	t74 = splat64(0u64);
																} else {
																	let t75 = shr64(x2, 32u64 as u32);
																	let t76: R<1> = R([t75[0]]);
																	let t77 = splat((a1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																	let t78: R<1> = R([vceqq_u32(t77[0], t76[0])]);
																	let mut t79 = Z2;
																	let t80: R<1> = R([vandq_u32(t72[0], t78[0])]);
																	let t81: R<1> = R([vbicq_u32(t72[0], t78[0])]);
																	{
																		let t82 = splat64(((a10 as usize).wrapping_sub((((a1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t80[0], t82[r], t79[r])));
																	}
																	{
																		let t83: R<2>;
																		if (((a1.wrapping_add((16u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																			t83 = splat64(0u64);
																		} else {
																			let t84 = shr64(x2, 32u64 as u32);
																			let t85: R<1> = R([t84[0]]);
																			let t86 = splat((a1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																			let t87: R<1> = R([vceqq_u32(t86[0], t85[0])]);
																			let mut t88 = Z2;
																			let t89: R<1> = R([vandq_u32(t81[0], t87[0])]);
																			let t90: R<1> = R([vbicq_u32(t81[0], t87[0])]);
																			{
																				let t91 = splat64(((a11 as usize).wrapping_sub((((a1.wrapping_add(19u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t91[r], t88[r])));
																			}
																			{
																				let t92: R<2>;
																				if (((a1.wrapping_add((18u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																					t92 = splat64(0u64);
																				} else {
																					let t93 = shr64(x2, 32u64 as u32);
																					let t94: R<1> = R([t93[0]]);
																					let t95 = splat((a1.wrapping_add(20u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																					let t96: R<1> = R([vceqq_u32(t95[0], t94[0])]);
																					let mut t97 = Z2;
																					let t98: R<1> = R([vandq_u32(t90[0], t96[0])]);
																					let t99: R<1> = R([vbicq_u32(t90[0], t96[0])]);
																					{
																						let t100 = splat64(((a12 as usize).wrapping_sub((((a1.wrapping_add(21u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t98[0], t100[r], t97[r])));
																					}
																					{
																						let t101: R<2>;
																						if (((a1.wrapping_add((20u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																							t101 = splat64(0u64);
																						} else {
																							let t102 = shr64(x2, 32u64 as u32);
																							let t103: R<1> = R([t102[0]]);
																							let t104 = splat((a1.wrapping_add(22u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																							let t105: R<1> = R([vceqq_u32(t104[0], t103[0])]);
																							let mut t106 = Z2;
																							let t107: R<1> = R([vandq_u32(t99[0], t105[0])]);
																							let t108: R<1> = R([vbicq_u32(t99[0], t105[0])]);
																							{
																								let t109 = splat64(((a13 as usize).wrapping_sub((((a1.wrapping_add(23u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t107[0], t109[r], t106[r])));
																							}
																							{
																								let t110: R<2>;
																								if (((a1.wrapping_add((22u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																									t110 = splat64(0u64);
																								} else {
																									let t111 = shr64(x2, 32u64 as u32);
																									let t112: R<1> = R([t111[0]]);
																									let t113 = splat((a1.wrapping_add(24u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																									let t114: R<1> = R([vceqq_u32(t113[0], t112[0])]);
																									let mut t115 = Z2;
																									let t116: R<1> = R([vandq_u32(t108[0], t114[0])]);
																									let t117: R<1> = R([vbicq_u32(t108[0], t114[0])]);
																									{
																										let t118 = splat64(((a14 as usize).wrapping_sub((((a1.wrapping_add(25u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t116[0], t118[r], t115[r])));
																									}
																									{
																										let t119: R<2>;
																										if (((a1.wrapping_add((24u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																											t119 = splat64(0u64);
																										} else {
																											let t120 = shr64(x2, 32u64 as u32);
																											let t121: R<1> = R([t120[0]]);
																											let t122 = splat((a1.wrapping_add(26u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																											let t123: R<1> = R([vceqq_u32(t122[0], t121[0])]);
																											let mut t124 = Z2;
																											let t125: R<1> = R([vandq_u32(t117[0], t123[0])]);
																											let t126: R<1> = R([vbicq_u32(t117[0], t123[0])]);
																											{
																												let t127 = splat64(((a15 as usize).wrapping_sub((((a1.wrapping_add(27u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t125[0], t127[r], t124[r])));
																											}
																											{
																												let t128: R<2>;
																												if (((a1.wrapping_add((26u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																													t128 = splat64(0u64);
																												} else {
																													let t129 = shr64(x2, 32u64 as u32);
																													let t130: R<1> = R([t129[0]]);
																													let t131 = splat((a1.wrapping_add(28u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																													let t132: R<1> = R([vceqq_u32(t131[0], t130[0])]);
																													let mut t133 = Z2;
																													let t134: R<1> = R([vandq_u32(t126[0], t132[0])]);
																													let t135: R<1> = R([vbicq_u32(t126[0], t132[0])]);
																													{
																														let t136 = splat64(((a16 as usize).wrapping_sub((((a1.wrapping_add(29u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t136[r], t133[r])));
																													}
																													{
																														let t137: R<2>;
																														if (((a1.wrapping_add((28u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																															t137 = splat64(0u64);
																														} else {
																															let t138 = shr64(x2, 32u64 as u32);
																															let t139: R<1> = R([t138[0]]);
																															let t140 = splat((a1.wrapping_add(30u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																															let t141: R<1> = R([vceqq_u32(t140[0], t139[0])]);
																															let mut t142 = Z2;
																															let t143: R<1> = R([vandq_u32(t135[0], t141[0])]);
																															let t144: R<1> = R([vbicq_u32(t135[0], t141[0])]);
																															{
																																let t145 = splat64(((a17 as usize).wrapping_sub((((a1.wrapping_add(31u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], t145[r], t142[r])));
																															}
																															{
																																let t146: R<2>;
																																if (((a1.wrapping_add((30u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																	t146 = splat64(0u64);
																																} else {
																																	let t147 = shr64(x2, 32u64 as u32);
																																	let t148: R<1> = R([t147[0]]);
																																	let t149 = splat((a1.wrapping_add(32u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																	let t150: R<1> = R([vceqq_u32(t149[0], t148[0])]);
																																	let mut t151 = Z2;
																																	let t152: R<1> = R([vandq_u32(t144[0], t150[0])]);
																																	let t153: R<1> = R([vbicq_u32(t144[0], t150[0])]);
																																	{
																																		let t154 = splat64(((a18 as usize).wrapping_sub((((a1.wrapping_add(33u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t152[0], t154[r], t151[r])));
																																	}
																																	{
																																		let t155: R<2>;
																																		if (((a1.wrapping_add((32u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																			t155 = splat64(0u64);
																																		} else {
																																			let t156 = shr64(x2, 32u64 as u32);
																																			let t157: R<1> = R([t156[0]]);
																																			let t158 = splat((a1.wrapping_add(34u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																			let t159: R<1> = R([vceqq_u32(t158[0], t157[0])]);
																																			let mut t160 = Z2;
																																			let t161: R<1> = R([vandq_u32(t153[0], t159[0])]);
																																			let t162: R<1> = R([vbicq_u32(t153[0], t159[0])]);
																																			{
																																				let t163 = splat64(((a19 as usize).wrapping_sub((((a1.wrapping_add(35u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t161[0], t163[r], t160[r])));
																																			}
																																			{
																																				let t164: R<2>;
																																				if (((a1.wrapping_add((34u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																					t164 = splat64(0u64);
																																				} else {
																																					let t165 = shr64(x2, 32u64 as u32);
																																					let t166: R<1> = R([t165[0]]);
																																					let t167 = splat((a1.wrapping_add(36u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																					let t168: R<1> = R([vceqq_u32(t167[0], t166[0])]);
																																					let mut t169 = Z2;
																																					let t170: R<1> = R([vandq_u32(t162[0], t168[0])]);
																																					let t171: R<1> = R([vbicq_u32(t162[0], t168[0])]);
																																					{
																																						let t172 = splat64(((a20 as usize).wrapping_sub((((a1.wrapping_add(37u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t172[r], t169[r])));
																																					}
																																					{
																																						let t173: R<2>;
																																						if (((a1.wrapping_add((36u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																							t173 = splat64(0u64);
																																						} else {
																																							let t174 = shr64(x2, 32u64 as u32);
																																							let t175: R<1> = R([t174[0]]);
																																							let t176 = splat((a1.wrapping_add(38u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
																																							let t177: R<1> = R([vceqq_u32(t176[0], t175[0])]);
																																							let mut t178 = Z2;
																																							let t179: R<1> = R([vandq_u32(t171[0], t177[0])]);
																																							let t180: R<1> = R([vbicq_u32(t171[0], t177[0])]);
																																							{
																																								let t181 = splat64(((a21 as usize).wrapping_sub((((a1.wrapping_add(39u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64) as u64 as usize as *const u8) as usize) as *const u8) as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t179[0], t181[r], t178[r])));
																																							}
																																							{
																																								let t182: *const u8;
																																								if (((a1.wrapping_add((38u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								} else {
																																									t182 = 0u64 as u64 as usize as *const u8;
																																								}
																																								let t183 = splat64(t182 as usize as u64);
																																								t178 = R(core::array::from_fn(|r| vbslq_u32(t180[0], t183[r], t178[r])));
																																							}
																																							t173 = t178;
																																						}
																																						t169 = R(core::array::from_fn(|r| vbslq_u32(t171[0], t173[r], t169[r])));
																																					}
																																					t164 = t169;
																																				}
																																				t160 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t164[r], t160[r])));
																																			}
																																			t155 = t160;
																																		}
																																		t151 = R(core::array::from_fn(|r| vbslq_u32(t153[0], t155[r], t151[r])));
																																	}
																																	t146 = t151;
																																}
																																t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], t146[r], t142[r])));
																															}
																															t137 = t142;
																														}
																														t133 = R(core::array::from_fn(|r| vbslq_u32(t135[0], t137[r], t133[r])));
																													}
																													t128 = t133;
																												}
																												t124 = R(core::array::from_fn(|r| vbslq_u32(t126[0], t128[r], t124[r])));
																											}
																											t119 = t124;
																										}
																										t115 = R(core::array::from_fn(|r| vbslq_u32(t117[0], t119[r], t115[r])));
																									}
																									t110 = t115;
																								}
																								t106 = R(core::array::from_fn(|r| vbslq_u32(t108[0], t110[r], t106[r])));
																							}
																							t101 = t106;
																						}
																						t97 = R(core::array::from_fn(|r| vbslq_u32(t99[0], t101[r], t97[r])));
																					}
																					t92 = t97;
																				}
																				t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], t92[r], t88[r])));
																			}
																			t83 = t88;
																		}
																		t79 = R(core::array::from_fn(|r| vbslq_u32(t81[0], t83[r], t79[r])));
																	}
																	t74 = t79;
																}
																t70 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t74[r], t70[r])));
															}
															t65 = t70;
														}
														t61 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t65[r], t61[r])));
													}
													t56 = t61;
												}
												t52 = R(core::array::from_fn(|r| vbslq_u32(t54[0], t56[r], t52[r])));
											}
											t47 = t52;
										}
										t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t47[r], t43[r])));
									}
									t38 = t43;
								}
								t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
							}
							t29 = t34;
						}
						t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], t29[r], t25[r])));
					}
					t20 = t25;
				}
				t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t16[r])));
			}
			t11 = t16;
		}
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t7[r])));
	}
	let t184: R<1> = R([x2[0]]);
	let t185: R<1> = R([t184[0]]);
	res = t7 + cat_w(t185, Z1);
	return res;
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iced142d23ebc369a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie465fe82713dc185(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee1423f86bc5860(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(t0[0], live[0])]);
	if any(&t1) {
		let t2 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `ix_ordered`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icee69bb5ece9cecd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ib3d2cb72f158fd81(l, lid0, live, x0, x1, x2);
	res = (x0.wrapping_add((t0.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf62698554079511(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(63u32);
	let t1: R<1> = R([vaddq_u32(x0[0], t0[0])]);
	let t2 = splat(!63u32);
	res = R([vandq_u32(t1[0], t2[0])]);
	return res;
}

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb1799077a1c4ba(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: *const u8 = core::ptr::null();
	let mut x49: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x51: u64 = 0;
	let mut x58: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let [mut x42, mut x43, mut x52, mut x55, mut x56, mut x57, mut x59, mut x60, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x75, mut x76, mut x53_0, mut x61_0, mut x62_0, mut x53_4, mut x53_8, mut x53_12, mut x53_16, mut x53_20, mut x53_24, mut x53_25, mut x53_26, mut x53_28] = [Z1; 31];
	let mut x54 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = ica1e3f42a1079222(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i7784ea28afd5fd48(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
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
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i25c40bb3719e985a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t17);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = i45693f05a5128d5e(l, lid0, (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	let t19 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t16.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x40.wrapping_sub(1u32));
	let t20 = if2b7604ab45c9f41(l, lid0, splat(u32::MAX), t19.as_ptr());
	let t21 = i74700ff58cdf3b2c(l, lid0, splat(u32::MAX), t18.as_ptr(), t19.as_ptr(), t20);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
	let mut t24 = Z1;
	let t25: R<1> = R([vmvnq_u32(t23[0])]);
	{
		let t26 = splat(x40);
		t24 = R([vbslq_u32(t23[0], t26[0], t24[0])]);
	}
	{
		let t27 = Z1;
		t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
	}
	x42 = t24;
	let t28 = splat(2u32);
	let t29: R<1> = R([vaddq_u32(x42[0], t28[0])]);
	let t30 = ibcbfef696fbc0c02(l, lid0, splat(u32::MAX), x39);
	let t31 = splat(2u32.wrapping_mul(t30));
	x43 = R([vaddq_u32(t29[0], t31[0])]);
	x44 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 0u32);
	x45 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 16u32);
	x46 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 24u32);
	let t32 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 48u32);
	x47 = t32.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x48 = shared_x28.wrapping_add((2u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x49 = shared_x28.wrapping_add((3u32.wrapping_mul(x31) as u64).wrapping_mul(4u64) as usize);
	x50 = 0u32;
	let mut t33 = live;
	loop {
		let t34 = splat(x50);
		let t35: R<1> = R([vcltq_u32(t34[0], x43[0])]);
		t33 = R([vandq_u32(t33[0], t35[0])]);
		if !any(&t33) { break; }
		x51 = ie31235c55c18c40e(l, lid0, t33, t16.as_ptr(), x39, x42, x43, x50, x49, x30, x31, shared);
		x50 = x51.wrapping_shr(32u64 as u32) as u32;
		let t36 = iota(x30);
		let t37 = splat(x51 as u32);
		let t38: R<1> = R([vcltq_u32(t36[0], t37[0])]);
		let mut t39 = Z1;
		let t40: R<1> = R([vandq_u32(t33[0], t38[0])]);
		let t41: R<1> = R([vbicq_u32(t33[0], t38[0])]);
		if any(&t40) {
			let mut t42: R<1>;
			if all(&t40) {
				let t43 = (x49 as *const u32).add(x30 as usize);
				t42 = R([vld1q_u32(t43.add(0))]);
			} else {
				let t44 = ix_on(t40, t36);
				let t45 = x49 as *const u32;
				let mut t46 = Z1;
				let t47 = words1(t44);
				t46 = ldj_u32(|j| t45.add(t47[j] as usize) as *const u8);
				t42 = t46;
			}
			t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
		}
		{
			t39 = R([vbslq_u32(t41[0], t22[0], t39[0])]);
		}
		x52 = t39;
		x53_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x53_28 = t22;
		let t48: R<1> = R([vcneq_u32(x52[0], t22[0])]);
		let t49: R<1> = R([vandq_u32(t33[0], t48[0])]);
		if any(&t49) {
			let t50 = ia8b3678693f20d58(l, lid0, t49, t16.as_ptr(), x39, x42, x52);
			let t51 = iota(0u32);
			let t52 = ix_on(t49, t51);
			let t53 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t52, 32);
			x53_0 = R([vbslq_u32(t49[0], t53[0], x53_0[0])]);
			let t54 = ix_on(t49, t51);
			let t55 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 32);
			x53_4 = R([vbslq_u32(t49[0], t55[0], x53_4[0])]);
			let t56 = ix_on(t49, t51);
			let t57 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(8) as *const u8, t56, 32);
			x53_8 = R([vbslq_u32(t49[0], t57[0], x53_8[0])]);
			let t58 = ix_on(t49, t51);
			let t59 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(12) as *const u8, t58, 32);
			x53_12 = R([vbslq_u32(t49[0], t59[0], x53_12[0])]);
			let t60 = ix_on(t49, t51);
			let t61 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(16) as *const u8, t60, 32);
			x53_16 = R([vbslq_u32(t49[0], t61[0], x53_16[0])]);
			let t62 = ix_on(t49, t51);
			let t63 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(20) as *const u8, t62, 32);
			x53_20 = R([vbslq_u32(t49[0], t63[0], x53_20[0])]);
			let t64 = ix_on(t49, t51);
			let t65 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(24) as *const u8, t64, 32);
			let t66: R<1> = R([vtstq_u32(t65[0], t65[0])]);
			x53_24 = R([vbslq_u32(t49[0], t66[0], x53_24[0])]);
			let t67 = ix_on(t49, t51);
			let t68 = ld_u8((t50.as_ptr() as *const u8).wrapping_add(25) as *const u8, t67, 32);
			let t69: R<1> = R([vtstq_u32(t68[0], t68[0])]);
			x53_25 = R([vbslq_u32(t49[0], t69[0], x53_25[0])]);
			let t70 = ix_on(t49, t51);
			let t71 = ld_u16((t50.as_ptr() as *const u8).wrapping_add(26) as *const u8, t70, 32);
			x53_26 = R([vbslq_u32(t49[0], t71[0], x53_26[0])]);
			let t72 = ix_on(t49, t51);
			let t73 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(28) as *const u8, t72, 32);
			x53_28 = R([vbslq_u32(t49[0], t73[0], x53_28[0])]);
		}
		let mut t74 = Z2;
		let t75: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t76: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t75) {
			let mut t77 = [[0u8; 32]; 8];
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t86 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t77[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t78[j]); (t77[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t79[j]); (t77[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t80[j]); (t77[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t81[j]); (t77[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t82[j]); (t77[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t83[j]); (t77[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t84[j] != 0); (t77[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t85[j] != 0); (t77[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t86[j] as u16); (t77[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t87[j]); }
			let t88: R<2>;
			let t89 = bits(&t75);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 16];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92: *const u8 = ((t77.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t93 = if2b7604ab45c9f41(l, lid0, splat(u32::MAX), t92);
					t90[j] = vgetq_lane_u32::<0>(t93[0]);
					t90[8 + j] = vgetq_lane_u32::<0>(t93[1]);
				}
				t88 = core::mem::transmute::<[u32; 16], R<2>>(t90);
			} else {
				t88 = id6c184ecf4dd5c5a(l, lid0, t75, t77.as_ptr() as *const u8, 0u32);
			}
			t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t88[r], t74[r])));
		}
		{
			let t94 = splat64(0u64);
			t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t94[r], t74[r])));
		}
		x54 = t74;
		let mut t95 = Z1;
		let t96: R<1> = R([vandq_u32(t33[0], x53_24[0])]);
		let t97: R<1> = R([vbicq_u32(t33[0], x53_24[0])]);
		if any(&t96) {
			let mut t98 = [[0u8; 32]; 8];
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t107 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t98[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t99[j]); (t98[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t100[j]); (t98[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t101[j]); (t98[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t102[j]); (t98[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t103[j]); (t98[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t104[j]); (t98[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t105[j] != 0); (t98[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t106[j] != 0); (t98[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t107[j] as u16); (t98[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t108[j]); }
			let t109: R<1>;
			let t110 = bits(&t96);
			if t110.count_ones() <= 2 {
				let t111 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
				let mut t112 = [0u32; 8];
				let mut t113 = t110;
				while t113 != 0 {
					let j = t113.trailing_zeros() as usize;
					t113 &= t113 - 1;
					let t114: *const u8 = ((t98.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t115 = i01e7c9f7a0023064(l, lid0, splat(u32::MAX), t18.as_ptr(), t114, (t111[8 + j] as u64) << 32 | t111[j] as u64);
					t112[j] = vgetq_lane_u32::<0>(t115[0]);
				}
				t109 = core::mem::transmute::<[u32; 8], R<1>>(t112);
			} else {
				t109 = i8de8a287e8ab7f93(l, lid0, t96, t18.as_ptr(), t98.as_ptr() as *const u8, 0u32, x54);
			}
			t95 = R([vbslq_u32(t96[0], t109[0], t95[0])]);
		}
		{
			t95 = R([vbslq_u32(t97[0], t22[0], t95[0])]);
		}
		x55 = t95;
		let t116: R<1> = R([vandq_u32(x53_24[0], x53_25[0])]);
		let t117: R<1> = R([vceqq_u32(x55[0], t22[0])]);
		x56 = R([vandq_u32(t116[0], t117[0])]);
		let mut t118 = Z1;
		let t119: R<1> = R([vandq_u32(t33[0], x56[0])]);
		let t120: R<1> = R([vbicq_u32(t33[0], x56[0])]);
		{
			t118 = R([vbslq_u32(t119[0], x52[0], t118[0])]);
		}
		{
			t118 = R([vbslq_u32(t120[0], t22[0], t118[0])]);
		}
		if ((x30.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t121 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32) as usize);
			let t122 = 2u32 as usize;
			stj_u32(t33, t118, |j| t121.add(j * t122) as *mut u8);
		} else {
			let t123: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t124 = words1(t123);
			stj_u32(t33, t118, |j| (shared_x28 as *mut u32).add(t124[j] as usize) as *mut u8);
		}
		let t125: R<1> = R([x54[0]]);
		if ((x30.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t126 = (shared_x28 as *mut u32).add(x30.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t127 = 2u32 as usize;
			stj_u32(t33, t125, |j| t126.add(j * t127) as *mut u8);
		} else {
			let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x30.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t129 = words1(t128);
			stj_u32(t33, t125, |j| (shared_x28 as *mut u32).add(t129[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		x57 = t22;
		x58 = 0u32;
		let mut t130 = t33;
		loop {
			let t131 = splat(x58);
			let t132: R<1> = R([vcgtq_u32(t36[0], t131[0])]);
			let t133: R<1> = R([vandq_u32(x56[0], t132[0])]);
			let t134: R<1> = R([vceqq_u32(x57[0], t22[0])]);
			let t135: R<1> = R([vandq_u32(t133[0], t134[0])]);
			t130 = R([vandq_u32(t130[0], t135[0])]);
			if !any(&t130) { break; }
			let mut t136 = splat(if (shared_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((shared_x28.wrapping_add(((((2u32).wrapping_mul(x58)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t137: R<1> = R([x54[0]]);
				let t138 = splat((shared_x28.wrapping_add((2u32.wrapping_mul(x58).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t136 = R([vceqq_u32(t138[0], t137[0])]);
			}
			let t139: R<1> = R([vandq_u32(t130[0], t136[0])]);
			let mut t140: R<1> = t136;
			if any(&t139) {
				let t141: u32 = (shared_x28.wrapping_add((2u32.wrapping_mul(x58) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t142 = splat(t141);
				let t143 = ia8b3678693f20d58(l, lid0, t139, t16.as_ptr(), x39, x42, t142);
				let mut t144 = [[0u8; 32]; 8];
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t144[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t145[j]); (t144[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t146[j]); (t144[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t147[j]); (t144[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t148[j]); (t144[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t149[j]); (t144[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t150[j]); (t144[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t151[j] != 0); (t144[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t152[j] != 0); (t144[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t153[j] as u16); (t144[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t154[j]); }
				let t155: R<1>;
				let t156 = bits(&t139);
				if t156.count_ones() <= 2 {
					let mut t157 = [0u32; 8];
					let mut t158 = t156;
					while t158 != 0 {
						let j = t158.trailing_zeros() as usize;
						t158 &= t158 - 1;
						let t159: *const u8 = ((t143.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t160: *const u8 = ((t144.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t161 = i803fec7f8abd739e(l, lid0, splat(u32::MAX), t159, t160);
						t157[j] = if t161 { u32::MAX } else { 0 };
					}
					t155 = core::mem::transmute::<[u32; 8], R<1>>(t157);
				} else {
					t155 = i176dcaa28fb6376e(l, lid0, t139, t143.as_ptr() as *const u8, 0u32, t144.as_ptr() as *const u8, 0u32);
				}
				t140 = R([vbslq_u32(t139[0], t155[0], t140[0])]);
			}
			let t162: R<1> = R([vandq_u32(t130[0], t140[0])]);
			{
				let t163 = splat(x58);
				x57 = R([vbslq_u32(t162[0], t163[0], x57[0])]);
			}
			let t164: R<1> = R([vandq_u32(t130[0], live[0])]);
			let t165 = x58;
			x58 = x58.wrapping_add(1u32);
		}
		let t166: R<1> = R([vceqq_u32(x57[0], t22[0])]);
		x59 = R([vandq_u32(x56[0], t166[0])]);
		let mut t167 = Z1;
		let t168: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t169: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		if any(&t168) {
			let mut t170 = [[0u8; 32]; 8];
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
			let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
			let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
			for j in 0..8 { (t170[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t171[j]); (t170[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t172[j]); (t170[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t173[j]); (t170[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t174[j]); (t170[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t175[j]); (t170[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t176[j]); (t170[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t177[j] != 0); (t170[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t178[j] != 0); (t170[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t179[j] as u16); (t170[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t180[j]); }
			let t181: R<1>;
			let t182 = bits(&t168);
			if t182.count_ones() <= 2 {
				let mut t183 = [0u32; 8];
				let mut t184 = t182;
				while t184 != 0 {
					let j = t184.trailing_zeros() as usize;
					t184 &= t184 - 1;
					let t185: *const u8 = ((t170.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t186 = iee62d28e8c559abe(l, lid0, t185);
					t183[j] = vgetq_lane_u32::<0>(t186[0]);
				}
				t181 = core::mem::transmute::<[u32; 8], R<1>>(t183);
			} else {
				t181 = i899a1b092efcb21c(l, lid0, t168, t170.as_ptr() as *const u8, 0u32);
			}
			t167 = R([vbslq_u32(t168[0], t181[0], t167[0])]);
		}
		{
			let t187 = Z1;
			t167 = R([vbslq_u32(t169[0], t187[0], t167[0])]);
		}
		x60 = t167;
		let mut t188 = Z1;
		let t189: R<1> = R([vandq_u32(t33[0], x59[0])]);
		let t190: R<1> = R([vbicq_u32(t33[0], x59[0])]);
		{
			let t191 = splat(1u32);
			t188 = R([vbslq_u32(t189[0], t191[0], t188[0])]);
		}
		{
			let t192 = Z1;
			t188 = R([vbslq_u32(t190[0], t192[0], t188[0])]);
		}
		let t193 = i396f151a39512bc3(l, lid0, t33, t188, x30, x31, shared);
		let t194 = iota(0u32);
		let t195 = ix_on(t33, t194);
		x61_0 = ld_u32((t193.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196 = i396f151a39512bc3(l, lid0, t33, x60, x30, x31, shared);
		let t197 = ix_on(t33, t194);
		x62_0 = ld_u32((t196.as_ptr() as *const u8) as *const u8, t197, 8);
		let t198: R<1>;
		let t199 = bits(&t33);
		if t199.count_ones() <= 2 {
			let mut t200 = [0u32; 8];
			let mut t201 = t199;
			while t201 != 0 {
				let j = t201.trailing_zeros() as usize;
				t201 &= t201 - 1;
				let t202 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 32u32);
				t200[j] = t202;
			}
			t198 = core::mem::transmute::<[u32; 8], R<1>>(t200);
		} else {
			let t203 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 32u32);
			t198 = splat(t203);
		}
		x63 = t198;
		let t204: R<1>;
		let t205 = bits(&t33);
		if t205.count_ones() <= 2 {
			let mut t206 = [0u32; 8];
			let mut t207 = t205;
			while t207 != 0 {
				let j = t207.trailing_zeros() as usize;
				t207 &= t207 - 1;
				let t208 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 40u32);
				t206[j] = t208;
			}
			t204 = core::mem::transmute::<[u32; 8], R<1>>(t206);
		} else {
			let t209 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 40u32);
			t204 = splat(t209);
		}
		x64 = t204;
		let t210: R<1>;
		let t211 = bits(&t33);
		if t211.count_ones() <= 2 {
			let mut t212 = [0u32; 8];
			let mut t213 = t211;
			while t213 != 0 {
				let j = t213.trailing_zeros() as usize;
				t213 &= t213 - 1;
				let t214 = ib4824771414547f4(l, lid0, splat(u32::MAX), t18.as_ptr(), 56u32);
				t212[j] = t214;
			}
			t210 = core::mem::transmute::<[u32; 8], R<1>>(t212);
		} else {
			let t215 = ib4824771414547f4(l, lid0, t33, t18.as_ptr(), 56u32);
			t210 = splat(t215);
		}
		x65 = t210;
		let t216: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
		let t217 = splat(x45);
		let t218: R<1> = R([vcltq_u32(t216[0], t217[0])]);
		let t219: R<1> = R([vandq_u32(x59[0], t218[0])]);
		let t220: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
		let t221: R<1> = R([vaddq_u32(t220[0], x60[0])]);
		let t222 = splat(x46);
		let t223: R<1> = R([vcleq_u32(t221[0], t222[0])]);
		let t224: R<1> = R([vandq_u32(t219[0], t223[0])]);
		let t225: R<1> = R([vaddq_u32(x65[0], x61_0[0])]);
		let t226 = splat(x47);
		let t227: R<1> = R([vcltq_u32(t225[0], t226[0])]);
		x66 = R([vandq_u32(t224[0], t227[0])]);
		x67 = t22;
		let t228: R<1> = R([vandq_u32(t33[0], x66[0])]);
		if any(&t228) {
			let t229: R<1>;
			let t230 = bits(&t228);
			if t230.count_ones() <= 2 {
				let mut t231 = [0u32; 8];
				let mut t232 = t230;
				while t232 != 0 {
					let j = t232.trailing_zeros() as usize;
					t232 &= t232 - 1;
					let t233 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 88u32, 1u32);
					t231[j] = t233;
				}
				t229 = core::mem::transmute::<[u32; 8], R<1>>(t231);
			} else {
				let t234 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 88u32, 1u32);
				t229 = splat(t234);
			}
			let t235: R<1> = R([vaddq_u32(t229[0], x64[0])]);
			x68 = R([vaddq_u32(t235[0], x62_0[0])]);
			x69 = x53_8;
			let mut t236 = t228;
			loop {
				let mut t237 = [[0u8; 32]; 8];
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t246 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t247 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t237[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t238[j]); (t237[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t239[j]); (t237[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t240[j]); (t237[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t241[j]); (t237[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t242[j]); (t237[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t243[j]); (t237[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t244[j] != 0); (t237[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t245[j] != 0); (t237[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t246[j] as u16); (t237[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t247[j]); }
				let t248 = t237.as_ptr() as *const u8;
				let t249 = i01df431b6871a0df(l, lid0, t236, t248, 0u32, &mut x69, &mut x70);
				x71 = R([vbslq_u32(t236[0], t249[0], x71[0])]);
				let t250 = Z1;
				let t251: R<1> = R([vcneq_u32(t249[0], t250[0])]);
				let t252: R<1> = R([vcneq_u32(x71[0], t22[0])]);
				let t253: R<1> = R([vandq_u32(t251[0], t252[0])]);
				t236 = R([vandq_u32(t236[0], t253[0])]);
				if !any(&t236) { break; }
				x72 = 0u32;
				let mut t254 = t236;
				loop {
					let t255 = splat(x72);
					let t256: R<1> = R([vcltq_u32(t255[0], x71[0])]);
					t254 = R([vandq_u32(t254[0], t256[0])]);
					if !any(&t254) { break; }
					let t257: R<1> = R([vshlq_u32(x70[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x72) & 31) as i32)))]);
					let t258: R<1> = R([vandq_u32(t257[0], vdupq_n_u32(255))]);
					let t259 = x68;
					x68 = R([vsubq_u32(x68[0], t254[0])]);
					let t260 = words1(t259);
					stj_u8(t254, t258, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t260[j] as usize * 1));
					let t261: R<1> = R([vandq_u32(t254[0], live[0])]);
					let t262 = x72;
					x72 = x72.wrapping_add(1u32);
				}
			}
			let t263: R<1> = R([vaddq_u32(x64[0], x62_0[0])]);
			let t264: R<1> = R([vaddq_u32(t263[0], x60[0])]);
			let t265: R<1>;
			let t266 = bits(&t228);
			if t266.count_ones() <= 2 {
				let mut t267 = [0u32; 8];
				let mut t268 = t266;
				while t268 != 0 {
					let j = t268.trailing_zeros() as usize;
					t268 &= t268 - 1;
					let t269 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 64u32, 8u32);
					t267[j] = t269;
				}
				t265 = core::mem::transmute::<[u32; 8], R<1>>(t267);
			} else {
				let t270 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 64u32, 8u32);
				t265 = splat(t270);
			}
			let t271: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t272 = splat(8u32);
			let t273: R<1> = R([vmulq_u32(t272[0], t271[0])]);
			let t274: R<1> = R([vaddq_u32(t265[0], t273[0])]);
			let t275 = cat_w(lo(t264), Z1);
			let t276 = words1(t274);
			stj_u64(t228, t275, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t276[j] as usize * 1));
			let t277: R<1>;
			let t278 = bits(&t228);
			if t278.count_ones() <= 2 {
				let mut t279 = [0u32; 8];
				let mut t280 = t278;
				while t280 != 0 {
					let j = t280.trailing_zeros() as usize;
					t280 &= t280 - 1;
					let t281 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t18.as_ptr(), 72u32, 8u32);
					t279[j] = t281;
				}
				t277 = core::mem::transmute::<[u32; 8], R<1>>(t279);
			} else {
				let t282 = if4f8b1f886891105(l, lid0, t228, t18.as_ptr(), 72u32, 8u32);
				t277 = splat(t282);
			}
			let t283: R<1> = R([vaddq_u32(x63[0], x61_0[0])]);
			let t284: R<1> = R([vmulq_u32(t272[0], t283[0])]);
			let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
			let t286 = words1(t285);
			stj_u64(t228, x54, |j| ((t18.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t286[j] as usize * 1));
			let t287 = splat(x44);
			let t288: R<1> = R([vaddq_u32(t287[0], x63[0])]);
			let t289: R<1> = R([vaddq_u32(t288[0], x61_0[0])]);
			x67 = R([vbslq_u32(t228[0], t289[0], x67[0])]);
		}
		let t290 = (x48 as *mut u32).add(x30 as usize);
		if all(&t33) {
			vst1q_u32(t290.add(0), x67[0]);
		} else {
			stj_u32(t33, x67, |j| t290.add(j) as *mut u8);
		}
		let mut t291 = Z1;
		let t292: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t293: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			let t294 = splat(1u32);
			t291 = R([vbslq_u32(t292[0], t294[0], t291[0])]);
		}
		{
			let t295 = Z1;
			t291 = R([vbslq_u32(t293[0], t295[0], t291[0])]);
		}
		x73 = ie1c384c954fa64c6(l, lid0, t33, t291, x30, x31, shared);
		let mut t296 = Z1;
		let t297: R<1> = R([vandq_u32(t33[0], x66[0])]);
		let t298: R<1> = R([vbicq_u32(t33[0], x66[0])]);
		{
			t296 = R([vbslq_u32(t297[0], x60[0], t296[0])]);
		}
		{
			let t299 = Z1;
			t296 = R([vbslq_u32(t298[0], t299[0], t296[0])]);
		}
		x74 = ie1c384c954fa64c6(l, lid0, t33, t296, x30, x31, shared);
		i1524a186ede64168(l, lid0, t33);
		let t300 = Z1;
		let t301: R<1> = R([vceqq_u32(t36[0], t300[0])]);
		let t302: R<1> = R([vandq_u32(t33[0], t301[0])]);
		{
			let t303 = bits(&t302);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
			let t305 = core::mem::transmute::<R<1>, [u32; 8]>(x65);
			let t306 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
			let mut t307 = t303;
			while t307 != 0 {
				let j = t307.trailing_zeros() as usize;
				t307 &= t307 - 1;
				i3246a152ca54efa6(l, lid0, t18.as_ptr(), x44, t304[j], x73, t305[j], t306[j], x74);
			}
		}
		i1524a186ede64168(l, lid0, t33);
		let t308: R<1> = R([vcneq_u32(x53_28[0], t22[0])]);
		let t309: R<1> = R([vandq_u32(x53_24[0], t308[0])]);
		let t310: R<1> = R([vandq_u32(t33[0], t309[0])]);
		if any(&t310) {
			x75 = x55;
			let t311: R<1> = R([vmvnq_u32(x53_25[0])]);
			let t312: R<1> = R([vceqq_u32(x55[0], t22[0])]);
			let t313: R<1> = R([vandq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(t310[0], t313[0])]);
			if any(&t314) {
				let mut t315 = [[0u8; 32]; 8];
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x53_0);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x53_4);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x53_8);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x53_12);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x53_16);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x53_20);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x53_24);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x53_25);
				let t324 = core::mem::transmute::<R<1>, [u32; 8]>(x53_26);
				let t325 = core::mem::transmute::<R<1>, [u32; 8]>(x53_28);
				for j in 0..8 { (t315[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t316[j]); (t315[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t317[j]); (t315[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t318[j]); (t315[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t319[j]); (t315[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t320[j]); (t315[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t321[j]); (t315[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t322[j] != 0); (t315[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t323[j] != 0); (t315[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t324[j] as u16); (t315[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t325[j]); }
				let t326: R<1>;
				let t327 = bits(&t314);
				if t327.count_ones() <= 2 {
					let t328 = core::mem::transmute::<R<2>, [u32; 16]>(x54);
					let mut t329 = [0u32; 8];
					let mut t330 = t327;
					while t330 != 0 {
						let j = t330.trailing_zeros() as usize;
						t330 &= t330 - 1;
						let t331: *const u8 = ((t315.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t332 = i01e7c9f7a0023064(l, lid0, splat(u32::MAX), t18.as_ptr(), t331, (t328[8 + j] as u64) << 32 | t328[j] as u64);
						t329[j] = vgetq_lane_u32::<0>(t332[0]);
					}
					t326 = core::mem::transmute::<[u32; 8], R<1>>(t329);
				} else {
					t326 = i8de8a287e8ab7f93(l, lid0, t314, t18.as_ptr(), t315.as_ptr() as *const u8, 0u32, x54);
				}
				x76 = t326;
				let t333: R<1> = R([vcneq_u32(x76[0], t22[0])]);
				let t334 = splat(x44);
				let t335: R<1> = R([vaddq_u32(t334[0], x63[0])]);
				let t336: R<1> = R([vaddq_u32(t335[0], x61_0[0])]);
				let t337: R<1> = R([vcltq_u32(x76[0], t336[0])]);
				let t338: R<1> = R([vandq_u32(t333[0], t337[0])]);
				let mut t339 = Z1;
				let t340: R<1> = R([vandq_u32(t314[0], t338[0])]);
				let t341: R<1> = R([vbicq_u32(t314[0], t338[0])]);
				{
					t339 = R([vbslq_u32(t340[0], x76[0], t339[0])]);
				}
				{
					t339 = R([vbslq_u32(t341[0], t300[0], t339[0])]);
				}
				x75 = R([vbslq_u32(t314[0], t339[0], x75[0])]);
			}
			let t342: R<1> = R([vbicq_u32(t310[0], t313[0])]);
			if any(&t342) {
				let t343: R<1> = R([vandq_u32(t342[0], x59[0])]);
				{
					x75 = R([vbslq_u32(t343[0], x67[0], x75[0])]);
				}
				let t344: R<1> = R([vbicq_u32(t342[0], x59[0])]);
				if any(&t344) {
					let t345: R<1> = R([vandq_u32(t344[0], x56[0])]);
					if any(&t345) {
						let t346 = ix_on(t345, x57);
						let t347 = x48 as *const u32;
						let mut t348 = Z1;
						let t349 = words1(t346);
						t348 = ldj_u32(|j| t347.add(t349[j] as usize) as *const u8);
						x75 = R([vbslq_u32(t345[0], t348[0], x75[0])]);
					}
				}
			}
			let t350 = words1(x53_28);
			stj_u32(t310, x75, |j| (x39 as *mut u8).add(t350[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t33);
		let t351: R<1> = R([vandq_u32(t33[0], live[0])]);
	}
}

/// `cache_next`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbf9a2ce19e136f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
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

/// `text_unicode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icffb053b71b355c1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
	let t6: R<1> = R([x2[0]]);
	let t7 = t5 + cat_w(t6, Z1);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(t3[0], t10[0])]);
	let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vaddq_u32(x2[0], t13[0])]);
		x3 = R([vbslq_u32(t12[0], t14[0], x3[0])]);
		x4 = R([vbslq_u32(t12[0], x3[0], x4[0])]);
		let mut t15 = t12;
		loop {
			let t16 = ix_on(t15, t0);
			let t17 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t16, 32);
			let t18: R<1> = R([vcltq_u32(x4[0], t17[0])]);
			let t19 = ix_on(t15, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 32);
			let t21: R<1> = R([x4[0]]);
			let t22 = t20 + cat_w(t21, Z1);
			let t23 = lda_u8(t22, t15);
			let t24 = splat(125i32 as u32);
			let t25: R<1> = R([vcneq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t18[0], t25[0])]);
			t15 = R([vandq_u32(t15[0], t26[0])]);
			if !any(&t15) { break; }
			let t27 = bits(&t15);
			if t27.count_ones() <= 2 {
				let mut t28 = t27;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut x4_j: u32 = t29[j];
					loop {
						let mut t30: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t30 {
							t30 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t30 { break; }
						let t31 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t32 = words1(x4);
					t32[j] = x4_j as u32;
					x4 = regs1(t32);
				}
				break;
			}
			let t33: R<1> = R([vandq_u32(t15[0], live[0])]);
			let t34 = x4;
			x4 = R([vsubq_u32(x4[0], t33[0])]);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
		let t37: R<1> = R([vcltq_u32(x4[0], t36[0])]);
		let mut t38 = Z1;
		let t39: R<1> = R([vandq_u32(t12[0], t37[0])]);
		let t40: R<1> = R([vbicq_u32(t12[0], t37[0])]);
		{
			let t41: R<1> = R([vaddq_u32(x4[0], t13[0])]);
			t38 = R([vbslq_u32(t39[0], t41[0], t38[0])]);
		}
		{
			t38 = R([vbslq_u32(t40[0], x4[0], t38[0])]);
		}
		x5 = R([vbslq_u32(t12[0], t38[0], x5[0])]);
	}
	let t42: R<1> = R([vbicq_u32(live[0], t11[0])]);
	if any(&t42) {
		x3 = R([vbslq_u32(t42[0], x2[0], x3[0])]);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
		let t47: R<1>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = core::mem::transmute::<[u32; 8], R<1>>(t52);
		} else {
			t47 = i9ceaed5414d43d49(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = R([vbslq_u32(t42[0], t47[0], x5[0])]);
		x4 = R([vbslq_u32(t42[0], t47[0], x4[0])]);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x4[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(t42[0], t56[0])]);
		{
			res = R([vbslq_u32(t57[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t57[0])]);
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<1>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			t60 = i44b6451f94dd9343(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t68 = splat(4294967295u32);
		let t69: R<1> = R([vceqq_u32(x6[0], t68[0])]);
		let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
		{
			res = R([vbslq_u32(t70[0], t68[0], res[0])]);
			live = R([vbicq_u32(live[0], t70[0])]);
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72: R<1> = R([vcgeq_u32(x6[0], t71[0])]);
			let t73 = splat(56320u32);
			let t74: R<1> = R([vcltq_u32(x6[0], t73[0])]);
			let t75: R<1> = R([vandq_u32(t72[0], t74[0])]);
			let t76 = splat(1u32);
			let t77: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80: R<1> = R([vcltq_u32(t77[0], t79[0])]);
			let t81: R<1> = R([vandq_u32(t75[0], t80[0])]);
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<1> = R([x5[0]]);
			let t85 = t83 + cat_w(t84, Z1);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
			let t89: R<1> = R([vandq_u32(t81[0], t88[0])]);
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
			let t92: R<1> = R([vaddq_u32(x5[0], t76[0])]);
			let t93: R<1> = R([t92[0]]);
			let t94 = t91 + cat_w(t93, Z1);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97: R<1> = R([vceqq_u32(t95[0], t96[0])]);
			let t98: R<1> = R([vandq_u32(t89[0], t97[0])]);
			let t99: R<1> = R([vandq_u32(live[0], t98[0])]);
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103: R<1> = R([vaddq_u32(x5[0], t102[0])]);
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<1>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<2>, [u32; 16]>(t101);
					let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t103);
					let t110 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i46bc823a217b297b(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = core::mem::transmute::<[u32; 8], R<1>>(t111);
				} else {
					t106 = i9ceaed5414d43d49(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114: R<1> = R([vceqq_u32(x7[0], t68[0])]);
				let mut t115 = Z1;
				let t116: R<1> = R([vandq_u32(t99[0], t114[0])]);
				let t117: R<1> = R([vbicq_u32(t99[0], t114[0])]);
				{
					t115 = R([vbslq_u32(t116[0], t68[0], t115[0])]);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120: R<1> = R([vaddq_u32(x5[0], t102[0])]);
					let t121: R<1>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = core::mem::transmute::<R<2>, [u32; 16]>(t119);
						let t124 = core::mem::transmute::<R<1>, [u32; 8]>(t120);
						let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = ie82998d9b2da8f8a(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = core::mem::transmute::<[u32; 8], R<1>>(t126);
					} else {
						t121 = i44b6451f94dd9343(l, lid0, t117, t119, t120, x7);
					}
					t115 = R([vbslq_u32(t117[0], t121[0], t115[0])]);
				}
				x8 = t115;
				let t129: R<1> = R([vcgeq_u32(x8[0], t73[0])]);
				let t130 = splat(57344u32);
				let t131: R<1> = R([vcltq_u32(x8[0], t130[0])]);
				let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t99[0], t132[0])]);
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t133[0], x7[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
					let t134: R<1> = R([vsubq_u32(x6[0], t71[0])]);
					let t135: R<1> = R([vshlq_u32(t134[0], vdupq_n_s32((10u32 & 31) as i32))]);
					let t136 = splat(65536u32);
					let t137: R<1> = R([vaddq_u32(t136[0], t135[0])]);
					let t138: R<1> = R([vsubq_u32(x8[0], t73[0])]);
					let t139: R<1> = R([vaddq_u32(t137[0], t138[0])]);
					res = R([vbslq_u32(t133[0], t139[0], res[0])]);
					live = R([vbicq_u32(live[0], t133[0])]);
				}
			}
			if any(&live) {
				let t140: R<1>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i79dee5d0bcb56b80(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = core::mem::transmute::<[u32; 8], R<1>>(t143);
				} else {
					t140 = i917c19a67cad7346(l, lid0, live, x6);
				}
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], t140[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], t140[0])]);
				{
					t146 = R([vbslq_u32(t147[0], x6[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], t68[0], t146[0])]);
				}
				res = R([vbslq_u32(live[0], t146[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `merge_xpasses_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0244e9f93b267f2(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i573717cf111492d8(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i6b7a15d57c7a75c8(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i6b7a15d57c7a75c8(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0760d95519e7ff2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `ix_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0bc0e032c7d5e0c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 200] {
	let mut x2 = [0u8; 200];
	let mut live = k;
	let mut res: [u8; 200] = [0u8; 200];
	if !any(&live) { return res; }
	let t0 = idf15d465efeb3803(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 184); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	let t2 = iae1f517d99912b43(l, lid0, live, x1, ((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(188usize) as *mut u32).write_unaligned(t2);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(188usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(196usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 200]).read_unaligned();
	return res;
}

/// `clif_tape_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id157dbf29bc090ac(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = ic23930241de0e292(l, lid0, live, x0, x1, x2, x3);
		return res;
	}
	res = i3d2eea09c6c74b0a(l, lid0, live, x0, x1, x2, x3);
	return res;
}

/// `src_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id15b0c9df74ffda6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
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
			let t14 = if565e0b6b4ac2cdb(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3041aab4c670020(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t6: R<1>;
					let t7 = bits(&live);
					let mut t8 = [0u32; 8];
					let mut t9 = t7;
					while t9 != 0 {
						let j = t9.trailing_zeros() as usize;
						t9 &= t9 - 1;
						let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t8[j] = if t10 { u32::MAX } else { 0 };
					}
					t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
					t5 = R([vmvnq_u32(t6[0])]);
				}
				x32 = t5;
				let t11: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t11) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t12 = Z1;
				let t13: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t14: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t13) {
					let t15: R<1>;
					let t16 = bits(&t13);
					if t16.count_ones() <= 2 {
						let mut t17 = [0u32; 8];
						let mut t18 = t16;
						while t18 != 0 {
							let j = t18.trailing_zeros() as usize;
							t18 &= t18 - 1;
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = ied166af09aa6ee4c(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = ied166af09aa6ee4c(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
						t15 = splat(t28);
					}
					t12 = R([vbslq_u32(t13[0], t15[0], t12[0])]);
				}
				{
					t12 = R([vbslq_u32(t14[0], t2[0], t12[0])]);
				}
				let t29 = bits(&live);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
				let mut t31 = t29;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t30[j]);
				}
				let t32 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t33 = bits(&live);
			let mut t34 = t33;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

/// `clif_f17_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3cc235fcbcc17a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>, x4: R<1>, x5: u32, x6: u32, x7: R<1>) -> R<1> {
	let mut x8 = Z1;
	let mut live = k;
	let mut res = Z1;
	let t0 = i1ef9772dd28e060c(l, lid0, live, x0, &mut (*x1), x2, x5);
	let t1: R<1> = R([vaddq_u32(t0[0], x4[0])]);
	x8 = i5d166006612d13c3(l, lid0, live, x0, &mut (*x1), x2, x3, t1);
	let t2 = splat(255u32);
	let t3: R<1> = R([vcneq_u32(x8[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x8[0], t4[0])]);
	}
	if any(&t6) {
		let t7 = i2c7fe93312eff8a4(l, lid0, t6, x0, &mut (*x1), x2, x6, x7);
		t4 = R([vbslq_u32(t6[0], t7[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3f687ad0e2f3038(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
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

/// `k0_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4852f5a57736384(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x3) == (x2)) {
		t0 = (x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
	} else {
		let t1 = ifaeaa7447b81b56f(l, lid0, live, x1);
		t0 = (x0.wrapping_add((t1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(x4))) as u64) as usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e36aed394043d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id50ce1f66b6c4a6b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = i87d075a42465b7f9(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i3499e324ad069ce3(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i3499e324ad069ce3(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				i490d8598aff55b18(l, lid0, meter, ph);
			}
		}
	}
}

