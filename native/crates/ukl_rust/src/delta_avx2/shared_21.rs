//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_hash_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63700595637b8e59(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x37 = [[0u8; 32]; 8];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let [mut x35, mut x36, mut x38] = [Z1; 3];
	let mut x34 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		x33 = ib2a327c842ce48e3(l, lid0, live, arg1, t0.as_ptr(), arg2);
		let t12 = idb16c44b2d552bb4(l, lid0, live, x33);
		let t13 = splat(t12);
		let t14: R<1> = R([vcgeq_u32(t1[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = splat64(x33 as usize as u64);
			let t17 = Z1;
			let t18 = ida10d64194e4ab8c(l, lid0, live, t16, t1, t17);
			let t19: R<1> = R([t18[0]]);
			x34 = ice66b0c7e9b39d53(l, lid0, live, t0.as_ptr(), t19);
			let t20 = addrs_w(x34, live);
			let t21 = splat64(x33 as usize as u64);
			let t22 = splat(1u32);
			let t23 = ida10d64194e4ab8c(l, lid0, live, t21, t1, t22);
			x35 = R([t23[0]]);
			let t24 = splat64(x33 as usize as u64);
			let t25 = splat(2u32);
			let t26 = ida10d64194e4ab8c(l, lid0, live, t24, t1, t25);
			x36 = R([t26[0]]);
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t27[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
			let t28 = splat(1779033703u32);
			let t29 = iota(0u32);
			let t30 = words1(t29);
			stj_u32(live, t28, |j| ((x37.as_mut_ptr() as *const u8) as *mut u8).add(t30[j] as usize * 32));
			let t31 = splat(3144134277u32);
			let t32 = words1(t29);
			stj_u32(live, t31, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t32[j] as usize * 32));
			let t33 = splat(1013904242u32);
			let t34 = words1(t29);
			stj_u32(live, t33, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t34[j] as usize * 32));
			let t35 = splat(2773480762u32);
			let t36 = words1(t29);
			stj_u32(live, t35, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t36[j] as usize * 32));
			let t37 = splat(1359893119u32);
			let t38 = words1(t29);
			stj_u32(live, t37, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t38[j] as usize * 32));
			let t39 = splat(2600822924u32);
			let t40 = words1(t29);
			stj_u32(live, t39, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t40[j] as usize * 32));
			let t41 = splat(528734635u32);
			let t42 = words1(t29);
			stj_u32(live, t41, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t42[j] as usize * 32));
			let t43 = splat(1541459225u32);
			let t44 = words1(t29);
			stj_u32(live, t43, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t44[j] as usize * 32));
			let t45 = splat(9u32);
			let t46: R<1> = R([vaddq_u32(x36[0], t45[0])]);
			let t47 = splat(63u32);
			let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
			x38 = R([vshlq_u32(t48[0], vdupq_n_s32(-6))]);
			x39 = 0u32;
			let mut t49 = live;
			loop {
				let t50 = splat(x39);
				let t51: R<1> = R([vcltq_u32(t50[0], x38[0])]);
				t49 = R([vandq_u32(t49[0], t51[0])]);
				if !any(&t49) { break; }
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x35);
					let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
					let mut t56 = t52;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57: *const u8 = ((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						i59dc9adfdeb03ac8(l, lid0, t57, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j], x39);
					}
				} else {
					ieac529df256aa0ed(l, lid0, t49, x37.as_mut_ptr() as *const u8, 0u32, x34, x35, x36, x39);
				}
				let t58: R<1> = R([vandq_u32(t49[0], live[0])]);
				let t59 = x39;
				x39 = x39.wrapping_add(1u32);
			}
			x40 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x41 = 0u32;
			loop {
				if !(x41 < 8u32) { break; }
				x42 = 0u32;
				loop {
					if !(x42 < 4u32) { break; }
					let t60 = ix_on(live, t29);
					let t61 = ld_u32((x37.as_mut_ptr() as *const u8).wrapping_add((x41 as u64).wrapping_mul(4u64) as usize) as *const u8, t60, 32);
					let t62: R<1> = R([vshlq_u32(t61[0], vnegq_s32(vdupq_n_s32((24u32.wrapping_sub(8u32.wrapping_mul(x42)) & 31) as i32)))]);
					let t63: R<1> = R([vandq_u32(t62[0], vdupq_n_u32(255))]);
					let t64: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(4u32.wrapping_mul(x41)).wrapping_add(x42)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
					let t65 = words1(t64);
					stj_u8(live, t63, |j| (x40 as *mut u8).add(t65[j] as usize * 1));
					let t66 = x42;
					x42 = x42.wrapping_add(1u32);
				}
				let t67 = x41;
				x41 = x41.wrapping_add(1u32);
			}
		}
	}
}

/// `by_pos`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i637dd65f1a4ff2c3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vaddq_u32(t0[0], x1[0])]);
	let t2 = iota(x2.wrapping_add(a0));
	res = i832e4217725e220e(l, lid0, live, x0, t1, t2);
	return res;
}

/// `wave_join_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i638687f68fc82be6(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut x39 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i5eb6b67aede8ef98(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<1> = R([vshlq_u32(x35[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(2u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = idaeb36ce825586b0(l, lid0, live, x33, t20, x34, x32, x36, 2u32);
			let t21 = splat(4294967295u32);
			let t22: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
			{
				live = R([vbicq_u32(live[0], t23[0])]);
			}
			if any(&live) {
				let t24 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i556270d6317fc0ac(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ic0ad279904dc9dec(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				if any(&t29) {
					let t31: R<2>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = core::mem::transmute::<[u32; 16], R<2>>(t33);
					} else {
						let t37 = i3263a9b19f7c8ac8(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t31[r], t28[r])));
				}
				if any(&t30) {
					let t38: R<2>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = core::mem::transmute::<[u32; 16], R<2>>(t40);
					} else {
						let t44 = i3263a9b19f7c8ac8(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t38[r], t28[r])));
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51: R<1> = R([vandq_u32(x35[0], t50[0])]);
				let t52 = id324458d034641ef(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 2u32, x39, t51);
			}
		}
	}
}

/// `clif_f17_start_stated`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63be8aea3b979dfb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> R<1> {
	let mut x4: u64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	x4 = i766c683189b45e5c(l, lid0, live, x0, x1, x2, x3);
	x5 = x4.wrapping_shr(32u64 as u32) as u32;
	x6 = x4 as u32;
	let t0 = ::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x0 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x5), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32)).0;
	x7 = splat(t0 as u32);
	x8 = 1u32;
	loop {
		if !(x8 <= x6) { break; }
		let t1 = ib33c62801bdb0a78(l, lid0, live, x0, x1, x2, x5, x8, 1u32, 2u32, x3.wrapping_sub(x6).wrapping_add(x8));
		x7 = R([vaddq_u32(x7[0], t1[0])]);
		let t2 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = x7;
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63e2123fb9d50f0d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i851499a502989f16(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = id70b97d5375cfee0(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			t3 = i52a229a605005420(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11: R<1> = R([vceqq_u32(t3[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			res = R([vbslq_u32(t12[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t13: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t14: R<1>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i6cb25a3f2e983bcf(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t14 = i4b018fc862dce8d0(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t22[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f17_start_stated`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63ed8832dd160369(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = icb2a635dc5882451(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	x5 = R([t0[0]]);
	x6 = R([x4[0]]);
	let t1 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::clif_t_ld(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(4u32))));
	x7 = R([t1[0]]);
	x8 = 1u32;
	let mut t2 = live;
	loop {
		let t3 = splat(x8);
		let t4: R<1> = R([vcleq_u32(t3[0], x6[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5: R<1> = R([vsubq_u32(x3[0], x6[0])]);
		let t6 = splat(x8);
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8 = splat(x8);
		let t9 = id3cc235fcbcc17a6(l, lid0, t2, x0, &mut (*x1), x2, x5, t8, 1u32, 2u32, t7);
		let t10: R<1> = R([vaddq_u32(x7[0], t9[0])]);
		x7 = R([vbslq_u32(t2[0], t10[0], x7[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t12 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	res = x7;
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6439ac96e9f349cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = ia015ddc226c7acde(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i643a5289eeffed96(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i5d06dee2753a6eb7(l, lid0, t0, x0b, x0i, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_reaches`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64636761eb6ea6c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x5 = 0u32;
	loop {
		if !(x5 < x1) { break; }
		let t0 = i25f768ffde258994(l, lid0, live, x0, x5);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t0 & (!4u32));
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	x6 = 1i32 != 0;
	't2: loop {
		if !x6 { break; }
		x6 = 0i32 != 0;
		x7 = 0u32;
		't3: loop {
			if !(x7 < x1) { break; }
			't4: {
				let t5 = i7bf2f0baf37b246f(l, lid0, live, x0, x7);
				let mut t6: bool = !t5;
				if !t6 {
					let t7 = i25f768ffde258994(l, lid0, live, x0, x7);
					t6 = (t7 & 4u32) != 0u32;
				}
				if t6 {
					break 't4;
				}
				x8 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x7);
				x9 = 0u32;
				't8: loop {
					if !(x9 < x1) { break; }
					't9: {
						let t10 = i7bf2f0baf37b246f(l, lid0, live, x0, x9);
						let mut t11: bool = !t10;
						if !t11 {
							let t12 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x9);
							let mut t13: bool = t12 != x3;
							if t13 {
								let t14 = i25f768ffde258994(l, lid0, live, x0, x9);
								t13 = (t14 & 4u32) == 0u32;
							}
							t11 = t13;
						}
						let mut t15: bool = t11;
						if !t15 {
							let t16 = ibe35eb0c1eeabde3(l, lid0, live, x0, x2, x9, x8);
							t15 = !t16;
						}
						if t15 {
							break 't9;
						}
						let t17 = i25f768ffde258994(l, lid0, live, x0, x7);
						(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x7)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t17 | 4u32);
						x6 = 1i32 != 0;
						break 't8;
					}
					let t18 = x9;
					x9 = x9.wrapping_add(1u32);
				}
			}
			let t19 = x7;
			x7 = x7.wrapping_add(1u32);
		}
	}
	x10 = 0i32 != 0;
	x11 = 0u32;
	loop {
		if !(x11 < x1) { break; }
		let t20 = i25f768ffde258994(l, lid0, live, x0, x11);
		let mut t21: bool = (t20 & 4u32) != 0u32;
		if t21 {
			let t22 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x11);
			t21 = t22 == x4;
		}
		if t21 {
			x10 = 1i32 != 0;
		}
		let t23 = i25f768ffde258994(l, lid0, live, x0, x11);
		(x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x11)).wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t23 & (!4u32));
		let t24 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `k0_pass_stmts_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6466d2629b707ec4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	x10 = 0u32;
	x11 = 0u32;
	loop {
		if !(x11 < x9) { break; }
		x10 = x10.wrapping_add((x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x11)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	(x6.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(x10);
	res = x9;
	return res;
}

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64934b55b7b973d0(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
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
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i90b7b4e4cfcb64c5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i90b7b4e4cfcb64c5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `enc_min`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64966da535ac2d9c(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `consolidate_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bec85f128e4db9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t8 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ic_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64e9bf741cfb7e87(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x11, mut x15] = [Z1; 8];
	let [mut x5, mut x9, mut x10, mut x12, mut x13, mut x14, mut x16, mut x17] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(4u64);
	x3 = lda_u32(t1, live);
	let t2 = x0 + splat64(12u64);
	x4 = lda_u32(t2, live);
	let t3 = x0 + splat64(24u64);
	x5 = lda_u64(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = x5;
		return res;
	}
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t8[0], live[0])]);
	if any(&t9) {
		let t10 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t11: R<1> = R([x1[0]]);
		let t12: R<1> = R([x3[0]]);
		let t13 = cat_w(t11, Z1) * cat_w(t12, Z1);
		let t14 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t15 = i800022d4b7c7e079(l, lid0, live, t10, t13, t14);
		res = x5 + t15;
		return res;
	}
	let t16 = splat(2u32);
	let t17: R<1> = R([vceqq_u32(x2[0], t16[0])]);
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		x6 = t4;
		let t19 = x0 + splat64(16u64);
		x7 = lda_u32(t19, live);
		loop {
			let t20: R<1> = R([vsubq_u32(x7[0], x6[0])]);
			let t21: R<1> = R([vcgtq_u32(t20[0], t7[0])]);
			let t22: R<1> = R([vandq_u32(t21[0], live[0])]);
			if !any(&t22) { break; }
			let t23: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t23[0], vdupq_n_s32(-1))]);
			let t24 = i8975444dc3212fe9(l, lid0, live, x0, x8);
			let t25: R<1> = R([vcleq_u32(t24[0], x1[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], live[0])]);
			if any(&t26) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t27 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t28: R<1> = R([x6[0]]);
		let t29: R<1> = R([x3[0]]);
		let t30 = cat_w(t28, Z1) * cat_w(t29, Z1);
		let t31 = i5ea57dfc800e1234(l, lid0, live, x3);
		let t32 = i800022d4b7c7e079(l, lid0, live, t27, t30, t31);
		res = x5 + t32;
		return res;
	}
	let t33 = splat(3u32);
	let t34: R<1> = R([vceqq_u32(x2[0], t33[0])]);
	let t35: R<1> = R([vandq_u32(t34[0], live[0])]);
	if any(&t35) {
		let t36: R<1> = R([vceqq_u32(x3[0], t4[0])]);
		let mut t37 = Z2;
		let t38: R<1> = R([vandq_u32(live[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(live[0], t36[0])]);
		{
			let t40 = splat64(0u64);
			t37 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], t37[r])));
		}
		if any(&t39) {
			let t41: R<2>;
			let t42 = bits(&t39);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t44 = [0u32; 16];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9f64ced9b7cb9384(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8);
					let t47: u64 = t46 as usize as u64;
					t44[j] = t47 as u32;
					t44[8 + j] = (t47 >> 32) as u32;
				}
				t41 = core::mem::transmute::<[u32; 16], R<2>>(t44);
			} else {
				t41 = iebac7ddb61a85bb8(l, lid0, t39, x0);
			}
			let t48: R<1> = R([x1[0]]);
			let t49: R<1> = R([x3[0]]);
			let t50 = cat_w(t48, Z1) * cat_w(t49, Z1);
			let t51: R<2>;
			let t52 = bits(&t39);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t54 = [0u32; 16];
				let mut t55 = t52;
				while t55 != 0 {
					let j = t55.trailing_zeros() as usize;
					t55 &= t55 - 1;
					let t56 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t53[j]);
					let t57: u64 = t56;
					t54[j] = t57 as u32;
					t54[8 + j] = (t57 >> 32) as u32;
				}
				t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
			} else {
				t51 = i5ea57dfc800e1234(l, lid0, t39, x3);
			}
			let t58: R<2>;
			let t59 = bits(&t39);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t41);
				let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t50);
				let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
				let mut t63 = [0u32; 16];
				let mut t64 = t59;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8, (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
					let t66: u64 = t65;
					t63[j] = t66 as u32;
					t63[8 + j] = (t66 >> 32) as u32;
				}
				t58 = core::mem::transmute::<[u32; 16], R<2>>(t63);
			} else {
				t58 = i800022d4b7c7e079(l, lid0, t39, t41, t50, t51);
			}
			t37 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t58[r], t37[r])));
		}
		x9 = t37;
		let t67 = x0 + splat64(32u64);
		let t68 = lda_u64(t67, live);
		let t69 = ic6522407b9f492f1(l, lid0, live, x1, t68);
		let t70 = x5 + t69;
		let t71 = x0 + splat64(40u64);
		let t72 = lda_u64(t71, live);
		let t73 = t70 + t72;
		res = t73 + x9;
		return res;
	}
	let t74 = splat(4u32);
	let t75: R<1> = R([vceqq_u32(x2[0], t74[0])]);
	let t76: R<1> = R([vandq_u32(t75[0], live[0])]);
	if any(&t76) {
		x10 = ibb3056cac68f2731(l, lid0, live, x0);
		let t77 = addrs_w(x10, live);
		x11 = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
		let t78 = x0 + splat64(16u64);
		let t79 = lda_u32(t78, live);
		let t80 = cat_w(lo(t79), Z1);
		let t81 = if6dd6dcdac8c3b8a(l, lid0, live, t80, x3);
		x12 = t81 * splat64(64u64);
		let t82: R<1> = R([x11[0]]);
		let t83: R<1> = R([x3[0]]);
		let t84 = cat_w(t82, Z1) * cat_w(t83, Z1);
		let t85 = i5ea57dfc800e1234(l, lid0, live, x3);
		x13 = i800022d4b7c7e079(l, lid0, live, x10, t84, t85);
		let t86: R<1> = R([x11[0]]);
		let t87: R<1> = R([x4[0]]);
		let t88 = cat_w(t86, Z1) * cat_w(t87, Z1);
		let t89 = x12 + t88;
		let t90 = i5ea57dfc800e1234(l, lid0, live, x4);
		x14 = i800022d4b7c7e079(l, lid0, live, x10, t89, t90);
		let t91 = splat(127u32);
		x15 = R([vandq_u32(x14[0], t91[0])]);
		let t92 = iebac7ddb61a85bb8(l, lid0, live, x0);
		let t93 = shr64(x14, 7u64 as u32);
		let t94: R<1> = R([vandq_u32(x1[0], t91[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96: R<1> = R([x15[0]]);
		let t97 = cat_w(t95, Z1) * cat_w(t96, Z1);
		let t98 = t93 + t97;
		let t99 = i5ea57dfc800e1234(l, lid0, live, x15);
		x16 = i800022d4b7c7e079(l, lid0, live, t92, t98, t99);
		let t100 = x5 + x13;
		res = t100 + x16;
		return res;
	}
	let t101 = iebac7ddb61a85bb8(l, lid0, live, x0);
	let t102: R<1> = R([x1[0]]);
	let t103: R<1> = R([x4[0]]);
	let t104 = cat_w(t102, Z1) * cat_w(t103, Z1);
	let t105 = i5ea57dfc800e1234(l, lid0, live, x4);
	x17 = i800022d4b7c7e079(l, lid0, live, t101, t104, t105);
	let t106 = ibb3056cac68f2731(l, lid0, live, x0);
	let t107: R<1> = R([x3[0]]);
	let t108 = x17 * cat_w(t107, Z1);
	let t109 = i5ea57dfc800e1234(l, lid0, live, x3);
	let t110 = i800022d4b7c7e079(l, lid0, live, t106, t108, t109);
	res = x5 + t110;
	return res;
}

/// `fx_lo`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i652e6620f433241a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((384u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_items`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `merge_encplan_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i653598590a143744(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = if9ee2fac816f33cf(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `wv_px_first`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6557885f8ded1b3a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2: R<1>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x0, 520u32, x6);
				t4[j] = t6;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t4);
		} else {
			let t7 = if0fc942ef121545b(l, lid0, t0, x0, 520u32, x6);
			t2 = splat(t7);
		}
		let t8: R<1>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i8b008846a4031683(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16: R<1> = R([vaddq_u32(t8[0], t15[0])]);
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20: R<1> = R([vcltq_u32(t19[0], x7[0])]);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23: R<1> = R([vandq_u32(t20[0], t22[0])]);
			t18 = R([vandq_u32(t18[0], t23[0])]);
			if !any(&t18) { break; }
			let t24: R<1>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i325f0b5007266986(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t26);
			} else {
				t24 = i325f0b5007266986(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29: R<1> = R([vceqq_u32(t24[0], x5[0])]);
			let t30: R<1> = R([vandq_u32(t18[0], t29[0])]);
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = R([vandq_u32(t18[0], live[0])]);
		}
		let t34: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_commit_commit_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i655ca84db405c67d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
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
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia10c79aade917d4a(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia10c79aade917d4a(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i656c3864ab04c6d7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i80818f70e8109915(l, lid0, live, x0, x1, x2);
	let t1 = iefa20c4423c68bef(l, lid0, live, x0, t0);
	res = i883bff4aeaa58933(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `i128_top`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `fx_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c44fa4aefaaf28(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = splat(a0);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t1[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		t6 = R([vbslq_u32(t8[0], t0[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65e2aae51284ba5f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
		let t1 = i87a33710bb645d5c(l, lid0, live, x0, x3);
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

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i660aa66a608a6118(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i6bc558cfddcd9b46(l, lid0, live, x0b, x0i, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(184u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 80); } }
	let t2 = iota(x0i);
	let t3 = words1(t2);
	stj_u32(live, x1, |j| (x0b.wrapping_add(308u64 as usize) as *mut u8).add(t3[j] as usize * 352));
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t5, 80);
	let t7 = words1(t2);
	stj_u32(live, t6, |j| (x0b.wrapping_add(312u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	let t8 = ix_on(live, t4);
	let t9 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t8, 80);
	let t10 = words1(t2);
	stj_u32(live, t9, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t10[j] as usize * 352));
	let t11 = ix_on(live, t4);
	let t12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
	let t13 = words1(t2);
	stj_u32(live, t12, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t13[j] as usize * 352));
	let t14 = splat(2u32);
	let t15 = words1(t2);
	stj_u32(live, t14, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t15[j] as usize * 352));
	let t16 = ix_on(live, t4);
	let t17 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t16, 80);
	let t18 = ix_on(live, t4);
	let t19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
	let t20: R<1> = R([vceqq_u32(t17[0], t19[0])]);
	let t21 = ix_on(live, t2);
	let t22 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t21, 352);
	let t23 = Z1;
	let t24: R<1> = R([vceqq_u32(t22[0], t23[0])]);
	let t25: R<1> = R([vorrq_u32(t20[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		let t27 = ix_on(live, t4);
		let t28 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t27, 80);
		let t29: R<1> = R([vtstq_u32(t28[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		if any(&t30) {
			let t31: R<1>;
			let t32 = bits(&t30);
			if t32.count_ones() <= 2 {
				let mut t33 = [0u32; 8];
				let mut t34 = t32;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
					t33[j] = t35;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t33);
			} else {
				let t36: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
				let t37: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
				let t38 = cat_w(lo(t36), lo(t37));
				let t39 = splat64(x0b as usize as u64) + t38;
				let t40 = cat_w(lo(t39), hi(t39));
				t31 = i365feb83d7ee1fe2(l, lid0, t30, t40, t23);
			}
			let t41 = splat(16u32);
			let t42: R<1> = R([vcltq_u32(t31[0], t41[0])]);
			let mut t43 = Z2;
			let t44: R<1> = R([vandq_u32(t30[0], t42[0])]);
			let t45: R<1> = R([vbicq_u32(t30[0], t42[0])]);
			if any(&t44) {
				let t46 = ix_on(t44, t4);
				let t47 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t46, 80);
				let t48: R<1>;
				let t49 = bits(&t44);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						t50[j] = t52;
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					let t53: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
					let t54: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
					let t55 = cat_w(lo(t53), lo(t54));
					let t56 = splat64(x0b as usize as u64) + t55;
					let t57 = cat_w(lo(t56), hi(t56));
					t48 = i365feb83d7ee1fe2(l, lid0, t44, t57, t23);
				}
				let t58 = splat(8u32);
				let t59: R<1> = R([vmulq_u32(t58[0], t48[0])]);
				let t60 = splat(648u32);
				let t61: R<1> = R([vaddq_u32(t60[0], t59[0])]);
				let t62: R<1> = R([t61[0]]);
				let t63 = t47 + cat_w(t62, Z1);
				let t64 = lda_u64(t63, t44);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t44[0], t64[r], t43[r])));
			}
			{
				let t65 = splat64(0u64);
				t43 = R(core::array::from_fn(|r| vbslq_u32(t45[0], t65[r], t43[r])));
			}
			x3 = t43;
			let t66 = eq64(x3, splat64(0u64));
			let t67: R<1> = R([vandq_u32(t30[0], t66[0])]);
			{
				live = R([vbicq_u32(live[0], t67[0])]);
			}
			let t68: R<1> = R([vandq_u32(t30[0], live[0])]);
			if any(&t68) {
				let t69 = ix_on(t68, t4);
				let t70 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t69, 80);
				let t71 = t70 + splat64(632u64);
				x4 = lda_u32(t71, t68);
				let t72 = splat(3u32);
				let t73 = words1(t2);
				stj_u32(t68, t72, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t73[j] as usize * 352));
				let t74: R<2>;
				let t75 = bits(&t68);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
					let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t76[8 + j] as u64) << 32 | t76[j] as u64, t77[j]);
						let t81: u64 = t80;
						t78[j] = t81 as u32;
						t78[8 + j] = (t81 >> 32) as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<2>>(t78);
				} else {
					t74 = i37f75ddbc29308b4(l, lid0, t68, x3, x4);
				}
				let t82 = words1(t2);
				stj_u64(t68, t74, |j| (x0b.wrapping_add(344u64 as usize) as *mut u8).add(t82[j] as usize * 352));
				let t83 = ix_on(t68, t4);
				let t84 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t83, 80);
				let t85: R<2>;
				let t86 = bits(&t68);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
						let t90: u64 = t89 as u64;
						t87[j] = t90 as u32;
						t87[8 + j] = (t90 >> 32) as u32;
					}
					t85 = core::mem::transmute::<[u32; 16], R<2>>(t87);
				} else {
					let t91: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
					let t92: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
					let t93 = cat_w(lo(t91), lo(t92));
					let t94 = splat64(x0b as usize as u64) + t93;
					let t95 = cat_w(lo(t94), hi(t94));
					t85 = i01d0765df0b07b90(l, lid0, t68, t95, 0u32);
				}
				let t96: R<1>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
					let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t100 = [0u32; 8];
					let mut t101 = t97;
					while t101 != 0 {
						let j = t101.trailing_zeros() as usize;
						t101 &= t101 - 1;
						let t102 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64, t99[j]);
						t100[j] = t102;
					}
					t96 = core::mem::transmute::<[u32; 8], R<1>>(t100);
				} else {
					t96 = i3e5aa0d5c66006d2(l, lid0, t68, t85, x4);
				}
				let t103 = splat(4u32);
				let t104: R<1> = R([vmulq_u32(t103[0], t96[0])]);
				let t105: R<1> = R([t104[0]]);
				let t106 = x3 + cat_w(t105, Z1);
				let t107 = t84 + t106;
				let t108 = lda_u32(t107, t68);
				let t109 = words1(t2);
				stj_u32(t68, t108, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t109[j] as usize * 352));
				let t110 = words1(t2);
				stj_u32(t68, t23, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t110[j] as usize * 352));
				live = R([vbicq_u32(live[0], t68[0])]);
			}
		}
		if any(&live) {
			let t111 = ie6653046072ea362(l, lid0, live, x0b, x0i, x1);
			let t112: R<1> = R([vmvnq_u32(t111[0])]);
			let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
			if any(&t113) {
				let t114 = ix_on(t113, t2);
				let t115 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t114, 352);
				let t116 = words1(t2);
				stj_u32(t113, t115, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t116[j] as usize * 352));
				live = R([vbicq_u32(live[0], t113[0])]);
			}
			if any(&live) {
				x5 = t23;
				let mut t117 = live;
				loop {
					let t118 = ix_on(t117, t2);
					let t119 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t118, 352);
					let t120: R<1> = R([vcltq_u32(x5[0], t119[0])]);
					let t121 = ix_on(t117, t4);
					let t122 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t121, 80);
					let t123: R<1> = R([vcltq_u32(x5[0], t122[0])]);
					let t124: R<1> = R([vandq_u32(t120[0], t123[0])]);
					let t125: R<1> = R([vandq_u32(t117[0], t124[0])]);
					let mut t126: R<1> = t124;
					if any(&t125) {
						let t127 = ix_on(t125, t4);
						let t128 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t127, 80);
						let t129: R<1> = R([x5[0]]);
						let t130 = t128 + cat_w(t129, Z1);
						let t131 = lda_u8(t130, t125);
						let t132: R<1>;
						let t133 = bits(&t125);
						if t133.count_ones() <= 2 {
							let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
							let mut t135 = [0u32; 8];
							let mut t136 = t133;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), t134[j]);
								t135[j] = t137;
							}
							t132 = core::mem::transmute::<[u32; 8], R<1>>(t135);
						} else {
							let t138: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t139: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t140 = cat_w(lo(t138), lo(t139));
							let t141 = splat64(x0b as usize as u64) + t140;
							let t142 = cat_w(lo(t141), hi(t141));
							t132 = i365feb83d7ee1fe2(l, lid0, t125, t142, x5);
						}
						let t143: R<1> = R([vceqq_u32(t131[0], t132[0])]);
						t126 = R([vbslq_u32(t125[0], t143[0], t126[0])]);
					}
					t117 = R([vandq_u32(t117[0], t126[0])]);
					if !any(&t117) { break; }
					let t144 = x5;
					x5 = R([vsubq_u32(x5[0], t117[0])]);
				}
				x6 = 0u32;
				let mut t145 = live;
				loop {
					let mut t146 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
					if (((x6) < (2u32))) {
						let t147 = ix_on(t145, t2);
						let t148 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t147, 352);
						t146 = R([vcltq_u32(x5[0], t148[0])]);
					}
					t145 = R([vandq_u32(t145[0], t146[0])]);
					if !any(&t145) { break; }
					let mut t149 = Z1;
					let mut t150 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
					if (((x6) == (1u32))) {
						let t151 = ix_on(t145, t2);
						let t152 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t151, 352);
						let t153 = splat(1u32);
						t150 = R([vceqq_u32(t152[0], t153[0])]);
					}
					let t154 = ix_on(t145, t4);
					let t155 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t154, 80);
					let t156 = ne64(t155, splat64(0u64));
					let t157: R<1> = R([vandq_u32(t150[0], t156[0])]);
					let t158 = ix_on(t145, t4);
					let t159 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t158, 80);
					let t160: R<1> = R([vcneq_u32(t159[0], t14[0])]);
					let t161: R<1> = R([vandq_u32(t157[0], t160[0])]);
					let t162: R<1> = R([vandq_u32(t145[0], t161[0])]);
					if any(&t162) {
						let t163 = ix_on(t162, t4);
						let t164 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t163, 80);
						let t165: R<1>;
						let t166 = bits(&t162);
						if t166.count_ones() <= 2 {
							let mut t167 = [0u32; 8];
							let mut t168 = t166;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
								t167[j] = t169;
							}
							t165 = core::mem::transmute::<[u32; 8], R<1>>(t167);
						} else {
							let t170: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t171: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t172 = cat_w(lo(t170), lo(t171));
							let t173 = splat64(x0b as usize as u64) + t172;
							let t174 = cat_w(lo(t173), hi(t173));
							t165 = i365feb83d7ee1fe2(l, lid0, t162, t174, t23);
						}
						let t175: R<2>;
						let t176 = bits(&t162);
						if t176.count_ones() <= 2 {
							let t177 = core::mem::transmute::<R<2>, [u32; 16]>(t164);
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(t165);
							let mut t179 = [0u32; 16];
							let mut t180 = t176;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t177[8 + j] as u64) << 32 | t177[j] as u64) as usize as *const u8, t178[j]);
								let t182: u64 = t181 as usize as u64;
								t179[j] = t182 as u32;
								t179[8 + j] = (t182 >> 32) as u32;
							}
							t175 = core::mem::transmute::<[u32; 16], R<2>>(t179);
						} else {
							t175 = i041a820f3f3153ad(l, lid0, t162, t164, t165);
						}
						x7 = t175;
						let t183 = addrs_w(x7, t162);
						let t184 = ne64(x7, splat64(0u64));
						let t185: R<1> = R([vandq_u32(t162[0], t184[0])]);
						if any(&t185) {
							let t186: R<2>;
							let t187 = bits(&t185);
							if t187.count_ones() <= 2 {
								let mut t188 = [0u32; 16];
								let mut t189 = t187;
								while t189 != 0 {
									let j = t189.trailing_zeros() as usize;
									t189 &= t189 - 1;
									let t190 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), 0u32);
									let t191: u64 = t190 as u64;
									t188[j] = t191 as u32;
									t188[8 + j] = (t191 >> 32) as u32;
								}
								t186 = core::mem::transmute::<[u32; 16], R<2>>(t188);
							} else {
								let t192: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
								let t193: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
								let t194 = cat_w(lo(t192), lo(t193));
								let t195 = splat64(x0b as usize as u64) + t194;
								let t196 = cat_w(lo(t195), hi(t195));
								t186 = i01d0765df0b07b90(l, lid0, t185, t196, 0u32);
							}
							let t197 = i76916c19f6a6947e(l, lid0, t185, x7, t186);
							let t198 = ix_on(t185, t4);
							let t199 = ld_u32((t197.as_ptr() as *const u8) as *const u8, t198, 8);
							x8_0 = R([vbslq_u32(t185[0], t199[0], x8_0[0])]);
							let t200 = ix_on(t185, t4);
							let t201 = ld_u32((t197.as_ptr() as *const u8).wrapping_add(4) as *const u8, t200, 8);
							x8_4 = R([vbslq_u32(t185[0], t201[0], x8_4[0])]);
							let t202 = splat(5u32);
							let t203 = words1(t2);
							stj_u32(t185, t202, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t203[j] as usize * 352));
							let t204 = x7 + splat64(136u64);
							let t205: [usize; 8] = core::array::from_fn(|j| t183[j].wrapping_add(136u64 as u64 as usize));
							let t206 = ix_on(t185, t4);
							let t207 = ld_u64((t0.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t206, 80);
							let t208 = t204 - t207;
							let t209: u64 = 1i64 as u64;
							let t210 = splat(t209 as u32);
							let t211 = splat((t209 >> 32) as u32);
							let (mut t212xl, mut t212xh, mut t212yl, mut t212yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t212xl.as_mut_ptr().add(0), t208[0]); vst1q_u32(t212xh.as_mut_ptr().add(0), t208[1]); vst1q_u32(t212yl.as_mut_ptr().add(0), t210[0]); vst1q_u32(t212yh.as_mut_ptr().add(0), t211[0]);
							for j in 0..8 { let q = (((t212xh[j] as u64) << 32 | t212xl[j] as u64) as i64).checked_div(((t212yh[j] as u64) << 32 | t212yl[j] as u64) as i64).unwrap_or(0) as u64; t212xl[j] = q as u32; t212xh[j] = (q >> 32) as u32; }
							let t213: R<1> = R([vld1q_u32(t212xl.as_ptr().add(0))]);
							let t214: R<1> = R([vld1q_u32(t212xh.as_ptr().add(0))]);
							let t215 = cat_w(t213, t214);
							let t216: R<1> = R([t215[0]]);
							let t217 = words1(t2);
							stj_u32(t185, t216, |j| (x0b.wrapping_add(336u64 as usize) as *mut u8).add(t217[j] as usize * 352));
							let t218 = words1(t2);
							stj_u32(t185, x8_0, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t218[j] as usize * 352));
							let t219 = words1(t2);
							stj_u32(t185, x8_4, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t219[j] as usize * 352));
							live = R([vbicq_u32(live[0], t185[0])]);
						}
					}
					let t220: R<1> = R([vbicq_u32(vandq_u32(t145[0], live[0]), t149[0])]);
					if any(&t220) {
						x9 = 0u32;
						let t221: R<1>;
						let t222 = bits(&t220);
						if t222.count_ones() <= 2 {
							let mut t223 = [0u32; 8];
							let mut t224 = t222;
							while t224 != 0 {
								let j = t224.trailing_zeros() as usize;
								t224 &= t224 - 1;
								let t225: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
								let t226 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t225);
								t223[j] = t226;
							}
							t221 = core::mem::transmute::<[u32; 8], R<1>>(t223);
						} else {
							t221 = i1d154bedb7f4de09(l, lid0, t220, t0.as_ptr() as *const u8, 0u32);
						}
						x10 = t221;
						let mut t227 = t220;
						loop {
							let t228 = splat(x9);
							let t229: R<1> = R([vcltq_u32(t228[0], x10[0])]);
							t227 = R([vandq_u32(t227[0], t229[0])]);
							if !any(&t227) { break; }
							let mut t230 = Z1;
							let t231: R<2>;
							let t232 = bits(&t227);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 16];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t236 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t235, x9);
									let t237: u64 = t236 as usize as u64;
									t233[j] = t237 as u32;
									t233[8 + j] = (t237 >> 32) as u32;
								}
								t231 = core::mem::transmute::<[u32; 16], R<2>>(t233);
							} else {
								t231 = i8c672693af5a6bcf(l, lid0, t227, t0.as_ptr() as *const u8, 0u32, x9);
							}
							x11 = t231;
							let t238 = addrs_w(x11, t227);
							let t239 = x11 + splat64(0u64);
							let t240: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(0u64 as u64 as usize));
							x12 = ldj_u32(|j| (t240[j] as *const u8) as *const u8);
							let t241 = x11 + splat64(4u64);
							let t242: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(4u64 as u64 as usize));
							x13 = ldj_u32(|j| (t242[j] as *const u8) as *const u8);
							let t243: R<1>;
							if ((x6) == (0u32)) {
								let t244: R<1> = R([vceqq_u32(x13[0], t14[0])]);
								let t245 = ix_on(t227, t2);
								let t246 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t245, 352);
								let t247: R<1> = R([vcgeq_u32(x12[0], t246[0])]);
								let t248: R<1> = R([vandq_u32(t244[0], t247[0])]);
								t243 = R([vshrq_n_u32::<31>(t248[0])]);
							} else {
								let t249: R<1> = R([vceqq_u32(x13[0], t23[0])]);
								let t250 = ix_on(t227, t2);
								let t251 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t250, 352);
								let t252: R<1> = R([vceqq_u32(x12[0], t251[0])]);
								let t253: R<1> = R([vandq_u32(t249[0], t252[0])]);
								t243 = R([vshrq_n_u32::<31>(t253[0])]);
							}
							x14 = R([vtstq_u32(t243[0], t243[0])]);
							x15 = 0u32;
							let mut t254 = t227;
							loop {
								let t255 = ix_on(t254, t2);
								let t256 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t255, 352);
								let t257 = splat(x15);
								let t258: R<1> = R([vcltq_u32(t257[0], t256[0])]);
								let t259: R<1> = R([vandq_u32(t258[0], x14[0])]);
								t254 = R([vandq_u32(t254[0], t259[0])]);
								if !any(&t254) { break; }
								let t260: R<1>;
								let t261 = bits(&t254);
								if t261.count_ones() <= 2 {
									let t262 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
									let mut t263 = [0u32; 8];
									let mut t264 = t261;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t262[8 + j] as u64) << 32 | t262[j] as u64) as usize as *const u8, x15);
										t263[j] = t265;
									}
									t260 = core::mem::transmute::<[u32; 8], R<1>>(t263);
								} else {
									t260 = i9004e70e911332b5(l, lid0, t254, x11, x15);
								}
								let t266: R<1>;
								let t267 = bits(&t254);
								if t267.count_ones() <= 2 {
									let mut t268 = [0u32; 8];
									let mut t269 = t267;
									while t269 != 0 {
										let j = t269.trailing_zeros() as usize;
										t269 &= t269 - 1;
										let t270 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x15);
										t268[j] = t270;
									}
									t266 = core::mem::transmute::<[u32; 8], R<1>>(t268);
								} else {
									let t271: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
									let t272: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
									let t273 = cat_w(lo(t271), lo(t272));
									let t274 = splat64(x0b as usize as u64) + t273;
									let t275 = cat_w(lo(t274), hi(t274));
									let t276 = splat(x15);
									t266 = i365feb83d7ee1fe2(l, lid0, t254, t275, t276);
								}
								let t277: R<1> = R([vceqq_u32(t260[0], t266[0])]);
								x14 = R([vbslq_u32(t254[0], t277[0], x14[0])]);
								let t278: R<1> = R([vandq_u32(t254[0], live[0])]);
								let t279 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t280: R<1> = R([vmvnq_u32(x14[0])]);
							let t281: R<1> = R([vandq_u32(t227[0], t280[0])]);
							if any(&t281) {
								t230 = R([vorrq_u32(t230[0], t281[0])]);
							}
							let t282: R<1> = R([vbicq_u32(vandq_u32(t227[0], live[0]), t230[0])]);
							if any(&t282) {
								if ((x6) == (0u32)) {
									let t283 = splat(4u32);
									let t284 = words1(t2);
									stj_u32(t282, t283, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t284[j] as usize * 352));
									let t285: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
									let t286: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
									let t287 = cat_w(lo(t285), lo(t286));
									let t288 = splat64(x0b as usize as u64) + t287;
									let t289 = cat_w(lo(t288), hi(t288));
									i3ff80eddefcc5dca(l, lid0, t282, t289, x11);
									live = R([vbicq_u32(live[0], t282[0])]);
								}
								let t290: R<1> = R([vbicq_u32(vandq_u32(t282[0], live[0]), t230[0])]);
								if any(&t290) {
									x16 = splat64(2611923443488327891u64);
									x17 = 0u32;
									let mut t291 = t290;
									loop {
										let t292 = ix_on(t291, t2);
										let t293 = ld_u32(x0b.wrapping_add(300u64 as usize) as *const u8, t292, 352);
										let t294 = splat(x17);
										let t295: R<1> = R([vcltq_u32(t294[0], t293[0])]);
										t291 = R([vandq_u32(t291[0], t295[0])]);
										if !any(&t291) { break; }
										let t296 = ix_on(t291, t4);
										let t297 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t296, 80);
										let t298: R<2>;
										let t299 = bits(&t291);
										if t299.count_ones() <= 2 {
											let mut t300 = [0u32; 16];
											let mut t301 = t299;
											while t301 != 0 {
												let j = t301.trailing_zeros() as usize;
												t301 &= t301 - 1;
												let t302 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(352)), x17);
												let t303: u64 = t302 as u64;
												t300[j] = t303 as u32;
												t300[8 + j] = (t303 >> 32) as u32;
											}
											t298 = core::mem::transmute::<[u32; 16], R<2>>(t300);
										} else {
											let t304: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
											let t305: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
											let t306 = cat_w(lo(t304), lo(t305));
											let t307 = splat64(x0b as usize as u64) + t306;
											let t308 = cat_w(lo(t307), hi(t307));
											t298 = i01d0765df0b07b90(l, lid0, t291, t308, x17);
										}
										let t309 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t291)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t297)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x16)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t298)))));
										x16 = R(core::array::from_fn(|r| vbslq_u32(t291[0], t309[r], x16[r])));
										let t310: R<1> = R([vandq_u32(t291[0], live[0])]);
										let t311 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t312 = ix_on(t290, t4);
									let t313 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t312, 80);
									x18 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_group(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t290)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t313)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x9), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x16)))));
									let t314 = splat(1u32);
									let t315 = words1(t2);
									stj_u32(t290, t314, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t315[j] as usize * 352));
									let t316 = splat(x9);
									let t317 = words1(t2);
									stj_u32(t290, t316, |j| (x0b.wrapping_add(320u64 as usize) as *mut u8).add(t317[j] as usize * 352));
									let t318 = shr64(x18, 32u64 as u32);
									let t319: R<1> = R([t318[0]]);
									let t320 = words1(t2);
									stj_u32(t290, t319, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t320[j] as usize * 352));
									let t321 = ix_on(t290, t2);
									let t322 = ld_u32(x0b.wrapping_add(324u64 as usize) as *const u8, t321, 352);
									let t323: R<1> = R([x18[0]]);
									let t324: R<1> = R([vaddq_u32(t322[0], t323[0])]);
									let t325 = words1(t2);
									stj_u32(t290, t324, |j| (x0b.wrapping_add(328u64 as usize) as *mut u8).add(t325[j] as usize * 352));
									live = R([vbicq_u32(live[0], t290[0])]);
								}
							}
							let t326: R<1> = R([vandq_u32(t227[0], live[0])]);
							let t327 = x9;
							x9 = x9.wrapping_add(1u32);
							t227 = R([vandq_u32(t227[0], live[0])]);
						}
					}
					let t328: R<1> = R([vandq_u32(t145[0], live[0])]);
					let t329 = x6;
					x6 = x6.wrapping_add(1u32);
					t145 = R([vandq_u32(t145[0], live[0])]);
				}
				if any(&live) {
					let t330: R<1> = R([vceqq_u32(x5[0], t23[0])]);
					let t331: R<1> = R([vandq_u32(live[0], t330[0])]);
					{
						live = R([vbicq_u32(live[0], t331[0])]);
					}
					if any(&live) {
						let t332 = ix_on(live, t4);
						x19 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t332, 80);
						let t333 = ix_on(live, t4);
						x20 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t333, 80);
						let mut t334 = live;
						loop {
							let t335: R<1> = R([vcltq_u32(x19[0], x20[0])]);
							t334 = R([vandq_u32(t334[0], t335[0])]);
							if !any(&t334) { break; }
							let t336: R<1> = R([vaddq_u32(x19[0], x20[0])]);
							x21 = R([vshlq_u32(t336[0], vdupq_n_s32(-1))]);
							let t337: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(352))]);
							let t338: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(352))]);
							let t339 = cat_w(lo(t337), lo(t338));
							let t340 = splat64(x0b as usize as u64) + t339;
							let t341 = cat_w(lo(t340), hi(t340));
							let t342 = i45db2bd166de86ee(l, lid0, t334, t341, t0.as_ptr() as *const u8, 0u32, x21, x5);
							let t343 = splat(0i32 as u32);
							let t344: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t342[0]), vreinterpretq_s32_u32(t343[0]))]);
							let t345: R<1> = R([vandq_u32(t334[0], t344[0])]);
							{
								let t346 = splat(1u32);
								let t347: R<1> = R([vaddq_u32(x21[0], t346[0])]);
								x19 = R([vbslq_u32(t345[0], t347[0], x19[0])]);
							}
							let t348: R<1> = R([vbicq_u32(t334[0], t344[0])]);
							{
								x20 = R([vbslq_u32(t348[0], x21[0], x20[0])]);
							}
						}
						let t349 = words1(t2);
						stj_u32(live, t23, |j| (x0b.wrapping_add(316u64 as usize) as *mut u8).add(t349[j] as usize * 352));
						let t350 = words1(t2);
						stj_u32(live, x5, |j| (x0b.wrapping_add(332u64 as usize) as *mut u8).add(t350[j] as usize * 352));
						let t351 = words1(t2);
						stj_u32(live, x19, |j| (x0b.wrapping_add(324u64 as usize) as *mut u8).add(t351[j] as usize * 352));
					}
				}
			}
		}
	}
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66463c1f418d7d72(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32, x4: R<1>) -> R<2> {
	let [mut x5, mut x6] = [Z1; 2];
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	x5 = i2768344955b9b038(l, lid0, live, x0, &mut (*x1), x2, x3);
	let t0: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = 1u32.wrapping_add(x3);
	x6 = i6a3b185cb4f89f60(l, lid0, live, x0, &mut (*x1), x2, t1, t0);
	x7 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)))));
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x4[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t3[0], x5[0])]);
	let t5 = i0dfe37f9850f1cc0(l, lid0, live, x0, &mut (*x1), x2, x6, t4, 8u32);
	x8 = t5 & x7;
	let t6 = eq64(x8, x7);
	let mut t7 = Z2;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	if any(&t8) {
		let t10 = x3.wrapping_add(1u32);
		let t11 = ia033c228e032c932(l, lid0, t8, x0, &mut (*x1), x2, t10, x4);
		t7 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t11[r], t7[r])));
	}
	{
		t7 = R(core::array::from_fn(|r| vbslq_u32(t9[0], x8[r], t7[r])));
	}
	res = t7;
	return res;
}

/// `wave_head_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66703fb1aa557e6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i668d16a14ac304b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i802454d4e888592b(l, lid0, live, x0);
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_rel_len(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32))));
	res = R([vaddq_u32(t0[0], t1[0])]);
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66c1762ce5b7e5fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	let t0 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words1(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words1(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words1(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words1(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = i62d8bbccd25488cd(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words1(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = i51ecf05e70658470(l, lid0, live, x0, t17);
		let t19 = words1(t2);
		stj_u32(live, t18, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t19[j] as usize * 80));
		let t20 = ix_on(live, t2);
		let t21 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
		let t22 = idb16c44b2d552bb4(l, lid0, live, x2);
		let t23 = splat(t22);
		let t24: R<1> = R([vaddq_u32(t21[0], t23[0])]);
		let t25 = words1(t2);
		stj_u32(live, t24, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t25[j] as usize * 80));
		let t26 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t27 = words1(t2);
		stj_u32(live, t26, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t29 = words1(t2);
		stj_u32(live, t28, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t29[j] as usize * 80));
		let t30 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t31 = words1(t2);
		stj_u64(live, t30, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t31[j] as usize * 80));
		let t32 = splat64(0u64);
		let t33 = words1(t2);
		stj_u64(live, t32, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t33[j] as usize * 80));
		let t34 = Z1;
		let t35 = words1(t2);
		stj_u32(live, t34, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t35[j] as usize * 80));
		for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t36 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t37 = words1(t2);
	stj_u8(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t37[j] as usize * 80));
	let t38 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t39 = words1(t2);
	stj_u64(live, t38, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t39[j] as usize * 80));
	let t40 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t41 = words1(t2);
	stj_u64(live, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t41[j] as usize * 80));
	let t42 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t43 = words1(t2);
	stj_u64(live, t42, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t43[j] as usize * 80));
	let t44 = ix_on(live, t2);
	let t45 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t44, 80);
	let t46 = i802454d4e888592b(l, lid0, live, t45);
	let t47 = words1(t2);
	stj_u32(live, t46, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t47[j] as usize * 80));
	let t48 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t49 = words1(t2);
	stj_u32(live, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t49[j] as usize * 80));
	let t50 = ix_on(live, t2);
	let t51 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t50, 80);
	let t52 = Z1;
	let t53: R<1> = R([vcneq_u32(t51[0], t52[0])]);
	let t54 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t55: R<1> = R([vandq_u32(t53[0], t54[0])]);
	let mut t56 = Z2;
	let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
	let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
	{
		let t59 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t56 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t59[r], t56[r])));
	}
	{
		let t60 = splat64(0u64);
		t56 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], t56[r])));
	}
	let t61 = words1(t2);
	stj_u64(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t61[j] as usize * 80));
	let t62 = i49d7f23fe7ab4cee(l, lid0, live, x2);
	let t63 = splat(t62);
	let t64 = words1(t2);
	stj_u32(live, t63, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t64[j] as usize * 80));
	let t65 = ix_on(live, t2);
	let t66 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t65, 80);
	let t67 = t66 + splat64(4u64);
	let t68 = lda_u32(t67, live);
	let t69 = splat(64u32);
	let t70: R<1> = R([vandq_u32(t68[0], t69[0])]);
	let t71: R<1> = R([vcneq_u32(t70[0], t52[0])]);
	let mut t72 = Z1;
	let t73: R<1> = R([vandq_u32(live[0], t71[0])]);
	let t74: R<1> = R([vbicq_u32(live[0], t71[0])]);
	if any(&t73) {
		let t75 = ix_on(t73, t2);
		let t76 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t75, 80);
		let t77 = t76 + splat64(208u64);
		let t78 = lda_u32(t77, t73);
		t72 = R([vbslq_u32(t73[0], t78[0], t72[0])]);
	}
	{
		let t79 = splat(4294967295u32);
		t72 = R([vbslq_u32(t74[0], t79[0], t72[0])]);
	}
	let t80 = words1(t2);
	stj_u32(live, t72, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t80[j] as usize * 80));
	let t81 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t82 = words1(t2);
	stj_u32(live, t81, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t82[j] as usize * 80));
	let t83 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t84 = words1(t2);
	stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t84[j] as usize * 80));
	let t85 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t86 = words1(t2);
	stj_u64(live, t85, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t86[j] as usize * 80));
	for j in 0..8 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d1ef6bc7c61d74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `enc_choice`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66d36f7423c9d266(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 64] {
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	let t0 = i6ce02311172e468e(l, lid0, live, x0, x1);
	let t1 = ib943de0809a1d79b(l, lid0, live, t0.as_ptr(), 4294967295u32);
	let t2 = i6a3b36628f030456(l, lid0, live, t1.as_ptr());
	res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wave_semi_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i670df9727c36ce2f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6c8e98bfafafbb28(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = ibdb7485fa58ac7c8(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = ida1ddee9d697f8f3(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't13;
				}
				let t15 = i72c8acca3779576b(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = i6c8e98bfafafbb28(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = i6c8e98bfafafbb28(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = ia690b10a7c1dba0c(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = ia690b10a7c1dba0c(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x47.wrapping_add(336usize) as *mut u64).write_unaligned((x47.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x38 as u64));
	}
}

/// `delta_key_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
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

/// `wave_head_settle_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67323f86a9e66439(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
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
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i4fc616742c837b37(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i4fc616742c837b37(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i674ef1a4b1b30596(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let [mut x44, mut x46] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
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
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x38);
	let t16 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x40);
	let t17 = ia690b10a7c1dba0c(l, lid0, splat(u32::MAX), arg5, 2u32, t16 as u64);
	if !(t17) {
		return;
	}
	let t18 = iota(x30);
	let t19 = Z1;
	let t20: R<1> = R([vceqq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t20[0])]);
	if any(&t21) {
		let t22: R<2>;
		let t23 = bits(&t21);
		let mut t24 = [0u32; 16];
		let mut t25 = t23;
		while t25 != 0 {
			let j = t25.trailing_zeros() as usize;
			t25 &= t25 - 1;
			let t26 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27: u64 = t26 as usize as u64;
			t24[j] = t27 as u32;
			t24[8 + j] = (t27 >> 32) as u32;
		}
		t22 = core::mem::transmute::<[u32; 16], R<2>>(t24);
		let t28 = i29dfa8ef7b602867(l, lid0, t21, t22);
		x42 = 0u32;
		loop {
			if !(x42 < 3u32) { break; }
			let t29: R<1>;
			let t30 = bits(&t21);
			let mut t31 = [0u32; 8];
			let mut t32 = t30;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x39);
				t31[j] = t33;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t31);
			let t34 = splat(3u32);
			let t35: R<1> = R([vsubq_u32(t29[0], t34[0])]);
			let t36 = splat(x42);
			let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
			let t38 = ia6b5768d1d484c62(l, lid0, t21, x39, t37);
			let t39: R<2>;
			let t40 = bits(&t21);
			let mut t41 = [0u32; 16];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t44 = if2b7604ab45c9f41(l, lid0, splat(u32::MAX), t43);
				t41[j] = vgetq_lane_u32::<0>(t44[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t44[1]);
			}
			t39 = core::mem::transmute::<[u32; 16], R<2>>(t41);
			let t45: R<1>;
			let t46 = bits(&t21);
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let mut t48 = [0u32; 8];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t28.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t51: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t52 = i01e7c9f7a0023064(l, lid0, splat(u32::MAX), t50, t51, (t47[8 + j] as u64) << 32 | t47[j] as u64);
				t48[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t45 = core::mem::transmute::<[u32; 8], R<1>>(t48);
			x44 = t45;
			let t53 = splat(4294967295u32);
			let t54: R<1> = R([vceqq_u32(x44[0], t53[0])]);
			let mut t55 = Z1;
			let t56: R<1> = R([vandq_u32(t21[0], t54[0])]);
			let t57: R<1> = R([vbicq_u32(t21[0], t54[0])]);
			{
				t55 = R([vbslq_u32(t56[0], t19[0], t55[0])]);
			}
			{
				t55 = R([vbslq_u32(t57[0], x44[0], t55[0])]);
			}
			let t58 = bits(&t21);
			if t58 != 0 {
			    let j = 31 - t58.leading_zeros() as usize;
			    (x37.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x42)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t55)[j]);
			}
			let t59 = x42;
			x42 = x42.wrapping_add(1u32);
		}
	}
	let t60 = i6cedbc39518f6ed9(l, lid0, t0.as_ptr(), x38, x39, x35);
	x46 = t19;
	x47 = i3abd31a354dff97b(l, lid0, t0.as_ptr(), x38, x35);
	x48 = x30;
	loop {
		let t61 = iota(x48);
		let t62 = splat(x47);
		let t63: R<1> = R([vcltq_u32(t61[0], t62[0])]);
		if !all(&t63) { break; }
		let t64 = ia05bf52029c98ed7(l, lid0, splat(u32::MAX), t60.as_ptr(), x48);
		let mut t65 = Z1;
		let t66: R<1> = R([vmvnq_u32(t64[0])]);
		{
			let t67 = splat(1u32);
			t65 = R([vbslq_u32(t64[0], t67[0], t65[0])]);
		}
		{
			t65 = R([vbslq_u32(t66[0], t19[0], t65[0])]);
		}
		x46 = R([vaddq_u32(x46[0], t65[0])]);
		x48 = x48.wrapping_add(x31);
	}
	let mut t68 = live;
	loop {
		let t69 = iota(x48);
		let t70 = splat(x47);
		let t71: R<1> = R([vcltq_u32(t69[0], t70[0])]);
		t68 = R([vandq_u32(t68[0], t71[0])]);
		if !any(&t68) { break; }
		let t72: R<1>;
		let t73 = bits(&t68);
		if t73.count_ones() <= 2 {
			let mut t74 = [0u32; 8];
			let mut t75 = t73;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = iae7ce85f73780549(l, lid0, t60.as_ptr(), x48.wrapping_add(j as u32));
				t74[j] = vgetq_lane_u32::<0>(t76[0]);
			}
			t72 = core::mem::transmute::<[u32; 8], R<1>>(t74);
		} else {
			t72 = ia05bf52029c98ed7(l, lid0, t68, t60.as_ptr(), x48);
		}
		let mut t77 = Z1;
		let t78: R<1> = R([vandq_u32(t68[0], t72[0])]);
		let t79: R<1> = R([vbicq_u32(t68[0], t72[0])]);
		{
			let t80 = splat(1u32);
			t77 = R([vbslq_u32(t78[0], t80[0], t77[0])]);
		}
		{
			t77 = R([vbslq_u32(t79[0], t19[0], t77[0])]);
		}
		let t81: R<1> = R([vaddq_u32(x46[0], t77[0])]);
		x46 = R([vbslq_u32(t68[0], t81[0], x46[0])]);
		let t82: R<1> = R([vandq_u32(t68[0], live[0])]);
		x48 = x48.wrapping_add(x31);
	}
	let t83 = ie1c384c954fa64c6(l, lid0, splat(u32::MAX), x46, x30, x31, shared);
	x46 = splat(t83);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t84: R<1> = R([vceqq_u32(t18[0], t19[0])]);
		let t85: R<1> = R([vandq_u32(live[0], t84[0])]);
		{
			let t86 = bits(&t85);
			if t86 != 0 {
			    let j = 31 - t86.leading_zeros() as usize;
			    (x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x46)[j]);
			}
		}
	}
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

