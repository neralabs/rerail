//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb2e86d964f287f7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: *const u8 = core::ptr::null();
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x38 = Z1;
	let mut x40 = Z2;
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x38 = i817b785107df3fac(l, lid0, live, x35, x36, x33, t1, (arg2 as *const u32).read_unaligned(), x37);
		let t12 = ic1ed42fd1b467e8a(l, lid0, live, x38);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			let t16 = splat(1610612737u32);
			t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
		}
		{
			let t17 = Z1;
			t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
		}
		let t18 = splat64(x33 as usize as u64);
		let t19 = splat(3u32);
		let t20 = i5eb6b67aede8ef98(l, lid0, live, t18, t1, t19);
		let t21 = words1(t20);
		stj_u32(live, t13, |j| (x33 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(4294967294u32);
		let t23: R<1> = R([vceqq_u32(x38[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25: R<2>;
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = [0u32; 16];
				let mut t28 = t26;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t30: u64 = t29 as usize as u64;
					t27[j] = t30 as u32;
					t27[8 + j] = (t30 >> 32) as u32;
				}
				t25 = core::mem::transmute::<[u32; 16], R<2>>(t27);
			} else {
				let t31 = i3263a9b19f7c8ac8(l, lid0, t24, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t25 = splat64(t31 as usize as u64);
			}
			let t32 = i73d0e62144ba3ea0(l, lid0, t24, arg1, x34, t25, 5u32, x37, 2u32);
			let t33: R<1>;
			let t34 = bits(&t24);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 8];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x33, x32.wrapping_add(j as u32), 1u32);
					t35[j] = t37;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38 = splat64(x33 as usize as u64);
				let t39 = splat(1u32);
				t33 = i5eb6b67aede8ef98(l, lid0, t24, t38, t1, t39);
			}
			let t40 = ix_on(t24, t33);
			let t41 = ld_u32(x33 as *const u8, t40, 1);
			let t42 = splat(8u32);
			let t43: R<1> = R([vmulq_u32(t42[0], t41[0])]);
			let t44 = splat(2u32);
			let t45: R<1> = R([vaddq_u32(t43[0], t44[0])]);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], t45[0])]);
			let t48: R<1> = R([t47[0]]);
			let t49 = splat64(x34.wrapping_add(448usize) as usize as u64) + cat_w(t48, Z1);
			x40 = cat_w(lo(t49), hi(t49));
			let t50 = addrs_w(x40, t24);
			let t51 = i07e6d6efb48d61c2(l, lid0, t24, t0.as_ptr(), x35, x36, t32.as_ptr() as *const u8, 0u32, x33, x32);
			let t52: R<1> = R([t51[0]]);
			let t53 = splat(4294967295u32);
			let t54: R<1> = R([vsubq_u32(t53[0], t52[0])]);
			let t55 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(t24)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x40)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t54)))));
		}
		let t56: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t57 = splat(4294967293u32);
			let t58: R<1> = R([vceqq_u32(x38[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(t56[0], t58[0])]);
			{
				i8f487cd4b4cf7c4a(l, lid0, t59, x34, arg5, 1u32);
			}
			let t60: R<1> = R([vbicq_u32(t56[0], t58[0])]);
			{
				let t61 = splat(4294967292u32);
				let t62: R<1> = R([vceqq_u32(x38[0], t61[0])]);
				let t63: R<1> = R([vandq_u32(t60[0], t62[0])]);
				{
					i8f487cd4b4cf7c4a(l, lid0, t63, x34, arg5, 4u32);
				}
			}
		}
	}
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3056cac68f2731(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(56u32);
	let t1 = i9b1c3f4b861184ea(l, lid0, live, x0, t0, 8u32);
	let t2: R<1> = R([t1[0]]);
	res = x0 + cat_w(t2, Z1);
	return res;
}

/// `merge_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb38e45911ea8a29(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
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
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = t22 + splat64(20u64);
		let t24 = lda_u32(t23, live);
		let t25: R<1> = R([vcltq_u32(t1[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
		if any(&t26) {
			i89af86fa252f95d3(l, lid0, t26, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t27 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t28: R<1> = R([vcltq_u32(t1[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		if any(&t29) {
			let t30 = ix_on(t29, t14);
			let t31 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t30, 64);
			let t32 = ix_on(t29, t14);
			let t33 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 64);
			let t34 = i86bfd904adce98a5(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			let t35: R<1>;
			let t36 = bits(&t29);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t40 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t39);
					t37[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				t35 = iafa774092d0910a3(l, lid0, t29, t17.as_ptr() as *const u8, 0u32);
			}
			let t41: R<1>;
			let t42 = bits(&t29);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t34.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t47 = i722995c195125eb2(l, lid0, t46, t43[j], x32.wrapping_add(j as u32));
					t44[j] = t47;
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t41 = ibaf11408bb982f28(l, lid0, t29, t34.as_ptr() as *const u8, 0u32, t35, x32);
			}
			let t48 = splat(4u32);
			let t49: R<1> = R([vmulq_u32(t48[0], t41[0])]);
			let t50: R<1> = R([vaddq_u32(t33[0], t49[0])]);
			let t51: R<1> = R([t50[0]]);
			let t52 = t31 + cat_w(t51, Z1);
			sta_u32(t52, t29, t1);
		}
		let t53 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 216);
		let t56 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t57 = ix_on(live, t14);
		let t58 = ld_u32((t56.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t57, 216);
		let t59: R<1> = R([vaddq_u32(t55[0], t58[0])]);
		let t60 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t61: R<1> = R([vmulq_u32(t59[0], t60[0])]);
		let t62: R<1> = R([vcltq_u32(t1[0], t61[0])]);
		let t63: R<1> = R([vandq_u32(live[0], t62[0])]);
		if any(&t63) {
			let t64 = ix_on(t63, t14);
			let t65 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t64, 104);
			let t66 = ix_on(t63, t14);
			let t67 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t66, 104);
			let t68 = i5d29cd83865be9c0(l, lid0, t63, t12.as_ptr() as *const u8, 0u32, x35);
			let t69 = iff581e21f3d812a8(l, lid0, t63, t20.as_ptr() as *const u8, 0u32, t68.as_ptr() as *const u8, 0u32, x35);
			let t70 = i3ebb15387aaaf876(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t71 = ix_on(t63, t14);
			let t72 = ld_u32((t70.as_ptr() as *const u8) as *const u8, t71, 216);
			let t73 = i3ebb15387aaaf876(l, lid0, t63, t12.as_ptr() as *const u8, 0u32);
			let t74 = ix_on(t63, t14);
			let t75 = ld_u32((t73.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t74, 216);
			let t76: R<1> = R([vaddq_u32(t72[0], t75[0])]);
			let t77: R<1>;
			let t78 = bits(&t63);
			if t78.count_ones() <= 2 {
				let mut t79 = [0u32; 8];
				let mut t80 = t78;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t82 = ibb398414e703c345(l, lid0, splat(u32::MAX), t81);
					t79[j] = t82;
				}
				t77 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t77 = iea67eccbc5506dda(l, lid0, t63, t17.as_ptr() as *const u8, 0u32);
			}
			let t83: R<1> = R([vmulq_u32(t76[0], t77[0])]);
			let t84 = i7c14a0f7f43b1413(l, lid0, t63, t69.as_ptr() as *const u8, 0u32, t83, x32);
			let t85 = splat(4u32);
			let t86: R<1> = R([vmulq_u32(t85[0], t84[0])]);
			let t87: R<1> = R([vaddq_u32(t67[0], t86[0])]);
			let t88: R<1> = R([t87[0]]);
			let t89 = t65 + cat_w(t88, Z1);
			sta_u32(t89, t63, t1);
		}
	}
}

/// `n_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb398414e703c345(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb7f3bff6a256582(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i84140b8404278b8c(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i84140b8404278b8c(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc1ab6a23a8372cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 352] {
	let mut x2 = [0u8; 352];
	let mut live = k;
	let mut res: [u8; 352] = [0u8; 352];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 176); }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(304usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(308usize) as *mut u32).write_unaligned(4294967295u32);
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(312usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x1)[j]);
	}
	((x2.as_mut_ptr() as *const u8).wrapping_add(300usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(316usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(320usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(328usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(332usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(296usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(264usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(272usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(280usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(288usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 352]).read_unaligned();
	return res;
}

/// `wv_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc26aac41ada5327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x4 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = splat64(0i64 as u64);
	x4 = ie2fcdccc0be11f8c(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z1;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x4[0], t2[0])]);
		t0 = R([vandq_u32(vbicq_u32(t0[0], t1[0]), t3[0])]);
		if !any(&t0) { break; }
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		if any(&t6) {
			t1 = R([vorrq_u32(t1[0], t6[0])]);
		}
		let t7: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		if any(&t7) {
			let t8: R<1>;
			let t9 = bits(&t7);
			if t9.count_ones() <= 2 {
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t9;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i2ed67d2d22053cbd(l, lid0, splat(u32::MAX), x0, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
			} else {
				let t14 = splat64(x0 as usize as u64);
				t8 = i49f4b276d410a801(l, lid0, t7, t14, x4);
			}
			let t15: R<1> = R([vandq_u32(t7[0], t8[0])]);
			{
				let t16 = x3 + splat64(1i64 as u64);
				let t17 = x3;
				x3 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t16[r], x3[r])));
			}
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t1[0])]);
		let t19: R<1>;
		let t20 = bits(&t18);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i6cb25a3f2e983bcf(l, lid0, splat(u32::MAX), x0, x1, t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			let t26 = splat(x1);
			t19 = i4b018fc862dce8d0(l, lid0, t18, t25, t26, x4);
		}
		x4 = t19;
	}
	res = x3;
	return res;
}

/// `sk_page_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc27f6f1b4d57d64(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<2> = t0;
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z1;
		let t7 = words1(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z1);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z2;
		let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], x2_w[r], t9[r])));
		}
		{
			t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], x4[r], t9[r])));
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z1;
			let t24 = words1(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<1> = R([x2_w[0]]);
			let t26: R<1> = R([vsubq_u32(t23[0], t25[0])]);
			let t27 = words1(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z1;
			let t31 = words1(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z1;
			let t33: R<1> = R([vceqq_u32(t30[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc31e0c056c2255e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = ia6f660ec5cff7f81(l, lid0, t7, x0, x1, x4, x6, x7, x5);
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x9);
			t9 = i76407ef7fb0397e1(l, lid0, t7, x8, t15);
		}
		let t16 = ieb6bd288526c8513(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i5eb6b67aede8ef98(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = i19ef005a851659f2(l, lid0, live, x0, x2, x10, x3);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t27 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat(x9);
			t34 = i76407ef7fb0397e1(l, lid0, live, x8, t40);
		}
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = if0b918bee249ea6f(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[1]);
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<1> = R([vmulq_u32(t50[0], vdupq_n_u32(168))]);
			let t52: R<1> = R([vmulhiq_u32(t50[0], vdupq_n_u32(168))]);
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i7966bb82c076346a(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc37e8830cd374b5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i64e9bf741cfb7e87(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i64e9bf741cfb7e87(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `consolidate_place_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc39d68bda14a81a(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i2af165c9e03079c0(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i2af165c9e03079c0(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `packed_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc739953c5838145(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x6 = Z1;
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3fc027e268e943d9(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		res = ibc37e8830cd374b5(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i3fc027e268e943d9(l, lid0, live, x0, t4);
	x4 = ibc37e8830cd374b5(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = i64e9bf741cfb7e87(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12: R<1> = R([vceqq_u32(x6[0], t4[0])]);
	let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = i64e9bf741cfb7e87(l, lid0, live, t14, x1);
	let t17: R<1> = R([x6[0]]);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<1> = R([x6[0]]);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<1> = R([x6[0]]);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7bdc02c20efb5c(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i750b50e9b2ac4809(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i750b50e9b2ac4809(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `merge_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcc83d5e2ea34eda(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = if564251c6af5ebfb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `clif_tape_end_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd0a9011cb08822b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i74395be421973333(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i5d05579a27357139(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd577a792169083e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i4fa5fe7bddd318c0(l, lid0, live, x0, x1, x2, x3);
	let t1: u32;
	if ((t0) > (1u32)) {
		t1 = x3.wrapping_add(1u32);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8b500de386d90e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t9 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `wv_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8ea2688bb016a6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = ic7bb96b1f3a56aa2(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], x2[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd97e34dbff8a734(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i9416e15677131d08(l, lid0, live, x0, x1, x2, x3);
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda160b0bc6158da(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i31f83c94d84a6384(l, lid0, live, x0, x1, x2, x3);
	res = i3bd9fc818d52edd8(l, lid0, live, x0, x1, x2, x3, t0);
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda24600df52ec8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i4dfb201a5255ec41(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = ic6ab53fcbc6a6b30(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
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
			let t9 = ic1a56cf9cc48f4da(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = ic1a56cf9cc48f4da(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = ic1a56cf9cc48f4da(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = ic1a56cf9cc48f4da(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = ic6ab53fcbc6a6b30(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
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

/// `wv_stride`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdb7485fa58ac7c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add((x0.wrapping_add(496usize) as *const u32).read_unaligned());
	return res;
}

/// `ch_sk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe0425f2631d71c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(180usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = splat(2u32);
	res = ic1a56cf9cc48f4da(l, lid0, live, x0, t0, x1, t1);
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe217721c28e2e56(l: &Launch, lid0: u32, x0: R<1>, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = core::mem::transmute::<[u32; 8], R<1>>(t3);
	return res;
}

/// `ch_item_reads`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe35eb0c1eeabde3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x5 = x4.wrapping_add(48u32);
	x6 = 0u32;
	x7 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x6 < x7) { break; }
		let mut t1: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x3;
		if t1 {
			t1 = ((x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe37619447d73233(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3b12774145c74b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `wv_xemit`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe627aafb2231ddd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i32, x4: *const u8, x5: u32, x6: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(192usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x4) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = ic5dbd219deeb38f0(l, lid0, live, a2, x1);
		i98747490a51aa722(l, lid0, live, a0, a1, x4, x5.wrapping_add(x6), x3, t0, x2);
	}
	res = x6.wrapping_add(1u32);
	return res;
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe6738073acaaa43(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = i30ef58712fd53093(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t8[0]))]);
		let t10: R<1> = R([vshrq_n_u32::<31>(t9[0])]);
		t4 = R([vbslq_u32(t5[0], t10[0], t4[0])]);
	}
	if any(&t6) {
		let t11 = ica260b2a5c934bf0(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<1> = R([vshrq_n_u32::<31>(t11[0])]);
		t4 = R([vbslq_u32(t6[0], t12[0], t4[0])]);
	}
	res = R([vtstq_u32(t4[0], t4[0])]);
	return res;
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe8fe847047a69c3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t3)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibea766dbb8b91587(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
    let a1: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(32usize) as *const *const u8).read_unaligned();
    let a5: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	i399dbabfb8ec6f3a(l, lid0, live, a0, 1u32);
	if a1 {
		let t0 = splat(a3);
		let t1: R<1> = R([vsubq_u32(x1[0], t0[0])]);
		let t2 = splat64(a2 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t2, t1, x2);
		return res;
	}
	if ((a4) == (((0u64) as u64 as usize as *const u8))) {
		let t3 = splat64(a2 as usize as u64);
		res = i5f3bdfadb926e537(l, lid0, live, t3, x1, x2);
		return res;
	}
	let t4: R<2>;
	if ((a5) == (2u32)) {
		let t5 = splat(a3);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat64(a4 as usize as u64);
		t4 = id9af1314c936e648(l, lid0, live, t7, t6, x2);
	} else {
		let t8 = splat(a3);
		let t9: R<1> = R([vsubq_u32(x1[0], t8[0])]);
		let t10 = splat64(a4 as usize as u64);
		t4 = i19f055e2d0d50a2b(l, lid0, live, t10, t9, x2);
	}
	res = t4;
	return res;
}

/// `clif_f17_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibef58b9f8076b821(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 7];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x4 = ifea8b917153f4d5e(l, lid0, live, x0, x1, x2, x3);
	let t0 = shr64(x4, 32u64 as u32);
	x5 = R([t0[0]]);
	x6 = R([x4[0]]);
	let t1 = i271c37d58de52cd7(l, lid0, live, x0, x1, x2, 3u32);
	x7 = R([vaddq_u32(t1[0], x6[0])]);
	x8 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x7)))));
	let t2 = splat(240u32);
	let t3: R<1> = R([vcgeq_u32(x8[0], t2[0])]);
	let t4 = splat(255u32);
	let t5: R<1> = R([vcneq_u32(x8[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
	let mut t7 = Z1;
	let t8: R<1> = R([vandq_u32(live[0], t6[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t6[0])]);
	{
		let t10 = splat(239u32);
		let t11: R<1> = R([vsubq_u32(x8[0], t10[0])]);
		t7 = R([vbslq_u32(t8[0], t11[0], t7[0])]);
	}
	{
		let t12 = Z1;
		t7 = R([vbslq_u32(t9[0], t12[0], t7[0])]);
	}
	x9 = t7;
	x10 = R([vsubq_u32(x3[0], x9[0])]);
	let t13: R<1> = R([vsubq_u32(x7[0], x9[0])]);
	x11 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_reads::lanes::clif_f17_byte(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x2)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t13)))));
	let t14: R<1> = R([vceqq_u32(x11[0], t4[0])]);
	let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
	{
		let t16: R<1>;
		let t17 = bits(&t15);
		let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
		let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
		let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
		let mut t22 = [0u32; 8];
		let mut t23 = t17;
		while t23 != 0 {
			let j = t23.trailing_zeros() as usize;
			t23 &= t23 - 1;
			let t24 = ib6c209cf5bbf4463(l, lid0, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 4u32, t21[j]);
			t22[j] = t24;
		}
		t16 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		x11 = R([vbslq_u32(t15[0], t16[0], x11[0])]);
	}
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(x11[0], t25[0])]);
	let t27: R<1> = R([vcgtq_u32(x11[0], x10[0])]);
	let t28: R<1> = R([vorrq_u32(t26[0], t27[0])]);
	let mut t29 = Z1;
	let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
	let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
	{
		let t32 = splat(4294967295u32);
		t29 = R([vbslq_u32(t30[0], t32[0], t29[0])]);
	}
	{
		let t33: R<1> = R([vsubq_u32(x10[0], x11[0])]);
		t29 = R([vbslq_u32(t31[0], t33[0], t29[0])]);
	}
	res = t29;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf2137ea93870c6a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((a0) == (4294967295u32)) {
		t0 = splat64(0i64 as u64);
	} else {
		let t1 = splat(a0);
		t0 = i8c621b52ae7d09d0(l, lid0, live, x0, x1, t1);
	}
	res = t0;
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf34d11e8aa431bb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 352] {
	let mut x2 = [0u8; 352];
	let mut live = k;
	let mut res: [u8; 352] = [0u8; 352];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x2.as_mut_ptr() as *const u8).wrapping_add(304usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(308usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(312usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(300usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(316usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(320usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(324usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(328usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(332usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(336usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(344usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(296usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(264usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(272usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(280usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(288usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 352]).read_unaligned();
	return res;
}

/// `consolidate_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfb24b891f58f7ef(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i841aecc0a15585cd(l, lid0, splat(u32::MAX), x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_204);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_204);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibffbe584376e1c32(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = 0u32;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i5536b52cbd28c1c4(l, lid0, live, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = id3f687ad0e2f3038(l, lid0, live, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
	}
	res
}

/// `shape_ix_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic011848b981a63cb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(x2);
	let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	res = lda_u8(t9, live);
	return res;
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic01b4527fd15d34a(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z1;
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
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ix_on(live, t14);
		let t24 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t23, 104);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t25, 104);
		x37 = i869658fcd4733343(l, lid0, live, t22, 32u32, t24, t26);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t27, 208);
		let t29 = idb0608be361c9111(l, lid0, live, t28);
		let t30 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t1[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i5d29cd83865be9c0(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35);
			i937d96a4a657209a(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35, t34.as_ptr() as *const u8, 0u32, x32);
		}
		let t35 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t36: R<1> = R([vcltq_u32(t1[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			ifb2a3bd8ce9fd6d1(l, lid0, t37, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t38 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 216);
		let t41 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t42, 216);
		let t44: R<1> = R([vaddq_u32(t40[0], t43[0])]);
		let t45 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46: R<1> = R([vmulq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vcltq_u32(t1[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(live[0], t47[0])]);
		if any(&t48) {
			let t49 = i5d29cd83865be9c0(l, lid0, t48, t12.as_ptr() as *const u8, 0u32, x35);
			i4cbbbefe644938be(l, lid0, t48, x35, t20.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x37, x32);
		}
		let t50 = i3ebb15387aaaf876(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 216);
		let t53 = i5d29cd83865be9c0(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t54, 472);
		let t56 = splat(1u32);
		let t57: R<1> = R([vaddq_u32(t55[0], t56[0])]);
		let t58: R<1> = R([vmulq_u32(t52[0], t57[0])]);
		let t59: R<1> = R([vcltq_u32(t1[0], t58[0])]);
		let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
		if any(&t60) {
			let t61 = i5d29cd83865be9c0(l, lid0, t60, t12.as_ptr() as *const u8, 0u32, x35);
			let t62 = bits(&t60);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t66: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ie8b46ff15853b96b(l, lid0, x35, t65, t66, t63[j], x32.wrapping_add(j as u32));
				}
			} else {
				i234f732f15f4213e(l, lid0, t60, x35, t20.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `wave_semi_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0424854e8181edc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_places_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic07ba1f418abd969(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = i4db376203b45a97f(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i4db376203b45a97f(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `wv_ends_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0ad279904dc9dec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = i71e0454f40234285(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = ie3f59bb709e17b41(l, lid0, live, t9, t8);
	res = i432ee795c44c84ee(l, lid0, live, t10);
	return res;
}

/// `probe_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0b04cfad48e00db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: bool = false;
	let mut x10: u32 = 0;
	let mut x11: i64 = 0;
	let mut x12: u64 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = i3263a9b19f7c8ac8(l, lid0, live, x0, x1);
	x3 = x2.wrapping_add(432usize);
	x4 = 0u32;
	x5 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x4 < x5) { break; }
		't1: {
			x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
			x7 = (x3.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x8 = (x2.wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as usize) as *const u64).read_unaligned();
			let mut t2: bool = ((x3.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned() & 16u32) != 0u32;
			if t2 {
				t2 = x7 == (x0.wrapping_add(300usize) as *const u32).read_unaligned();
			}
			let mut t3: bool = t2;
			if t3 {
				t3 = x8 != 0u64;
			}
			x9 = t3;
			x10 = 0u32;
			loop {
				let mut t4: bool = x10 < x7;
				if t4 {
					t4 = x9;
				}
				if !t4 { break; }
				let t5 = i6cf357adfb835b57(l, lid0, live, x0, x10);
				x9 = ((x3.wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32) == t5;
				let t6 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			if !(x9) {
				break 't1;
			}
			x11 = ieb272e1d7911abcf(l, lid0, live, x0, 0u32);
			if (((x0.wrapping_add(300usize) as *const u32).read_unaligned()) > (1u32)) {
				x12 = 2611923443488327891u64;
				x13 = 0u32;
				loop {
					if !(x13 < (x0.wrapping_add(300usize) as *const u32).read_unaligned()) { break; }
					let t7 = ieb272e1d7911abcf(l, lid0, live, x0, x13);
					x12 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(t7 as u64)).0;
					let t8 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t9 = ::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x12), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(24301u64)).0;
				x11 = t9 as i64;
			}
			let t10 = ::rerail_reads::lanes::clif_bloom_hash(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(x11 as u64)).0;
			let t11 = ::rerail_reads::lanes::clif_bloom_may(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x8 as u32), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 8>(t10)).0;
			if ((t11) == (0u32)) {
				res = 0i32 != 0;
				return res;
			}
		}
		let t12 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0c0c373d67cf196(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 256);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(5u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
	let t9 = splat(448u32);
	let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = t2 + cat_w(t11, Z1);
	x2 = lda_u32(t12, live);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 256);
	let t15: R<1> = R([vceqq_u32(t14[0], t7[0])]);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t16, 256);
	let t18 = splat(1u32);
	let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vandq_u32(t15[0], t19[0])]);
	let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
	if any(&t21) {
		let t22: R<1> = R([vceqq_u32(x2[0], t18[0])]);
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 256);
		let t25: R<1> = R([vmulq_u32(t3[0], x1[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], t7[0])]);
		let t27: R<1> = R([vmulq_u32(t7[0], t26[0])]);
		let t28: R<1> = R([vaddq_u32(t9[0], t27[0])]);
		let t29: R<1> = R([t28[0]]);
		let t30 = t24 + cat_w(t29, Z1);
		let t31 = lda_u32(t30, t21);
		let t32 = ix_on(t21, t0);
		let t33 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t32, 256);
		let t34: R<1> = R([vceqq_u32(t31[0], t33[0])]);
		let t35: R<1> = R([vandq_u32(t22[0], t34[0])]);
		res = R([vbslq_u32(t21[0], t35[0], res[0])]);
		live = R([vbicq_u32(live[0], t21[0])]);
	}
	if any(&live) {
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t36, 256);
		let t38: R<1> = R([vceqq_u32(t37[0], t7[0])]);
		let t39: R<1> = R([vandq_u32(t38[0], live[0])]);
		if any(&t39) {
			let t40 = splat(3u32);
			let t41: R<1> = R([vceqq_u32(x2[0], t40[0])]);
			res = R([vbslq_u32(live[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t42 = Z1;
			let t43: R<1> = R([vceqq_u32(x2[0], t42[0])]);
			res = R([vbslq_u32(live[0], t43[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0c7460702e213f1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i65c44fa4aefaaf28(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = splat(if a0 != 0u32 { u32::MAX } else { 0 });
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = splat(a1.wrapping_mul(8u32));
		let t7: R<1> = R([vaddq_u32(t6[0], x3[0])]);
		let t8: R<1>;
		let t9 = bits(&t4);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(t7);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j]);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i34384edc517d1117(l, lid0, t4, x0, t7);
		}
		t5 = R([vbslq_u32(t4[0], t8[0], t5[0])]);
	}
	let mut t15 = Z1;
	let t16: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t17: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		t15 = R([vbslq_u32(t16[0], x3[0], t15[0])]);
	}
	{
		t15 = R([vbslq_u32(t17[0], t0[0], t15[0])]);
	}
	res = t15;
	return res;
}

/// `k0_walk`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14b1861bbf90a2c(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x21, mut x22] = [Z1; 16];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iba61f864e9bceaa6(l, lid0, live, &mut (*x0), x2);
	let t1 = splat(21u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let mut t4 = t3;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t4[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t5 = splat(4u32);
			res = R([vbslq_u32(t4[0], t5[0], res[0])]);
			live = R([vbicq_u32(live[0], t4[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
			if any(&t4) {
				let t6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t4 = R([vandq_u32(t4[0], t6[0])]);
			}
			if !any(&t4) { break; }
		}
	}
	if any(&live) {
		let t7 = splat(4294967295u32);
		x5 = t7;
		let t8 = Z1;
		x6 = t8;
		x7 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x2);
		let mut t9 = live;
		loop {
			let t10: R<1> = R([vcneq_u32(x7[0], t7[0])]);
			t9 = R([vandq_u32(t9[0], t10[0])]);
			if !any(&t9) { break; }
			let t11 = i85258f3a0389d490(l, lid0, t9, &mut (*x0), x7);
			let t12 = splat(26u32);
			let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			{
				let t15: R<1> = R([vceqq_u32(x6[0], t8[0])]);
				let mut t16 = Z1;
				let t17: R<1> = R([vandq_u32(t14[0], t15[0])]);
				let t18: R<1> = R([vbicq_u32(t14[0], t15[0])]);
				{
					t16 = R([vbslq_u32(t17[0], x7[0], t16[0])]);
				}
				{
					t16 = R([vbslq_u32(t18[0], x5[0], t16[0])]);
				}
				x5 = R([vbslq_u32(t14[0], t16[0], x5[0])]);
				let t19 = x6;
				x6 = R([vsubq_u32(x6[0], t14[0])]);
			}
			let t20: R<1> = R([vandq_u32(t9[0], live[0])]);
			x7 = ie391e5a30b19159d(l, lid0, t20, &mut (*x0), x2, x7);
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcneq_u32(x6[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let mut t24 = t23;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t24[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
				let t25 = splat(5u32);
				res = R([vbslq_u32(t24[0], t25[0], res[0])]);
				live = R([vbicq_u32(live[0], t24[0])]);
				t24 = R([vandq_u32(t24[0], live[0])]);
				if any(&t24) {
					let t26 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t24 = R([vandq_u32(t24[0], t26[0])]);
				}
				if !any(&t24) { break; }
			}
		}
		if any(&live) {
			let t27 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x5, 29u32);
			let t28: R<1> = R([vcneq_u32(t27[0], t7[0])]);
			let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
			if any(&t29) {
				let mut t30 = t29;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], x5[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					let t31 = splat(6u32);
					res = R([vbslq_u32(t30[0], t31[0], res[0])]);
					live = R([vbicq_u32(live[0], t30[0])]);
					t30 = R([vandq_u32(t30[0], live[0])]);
					if any(&t30) {
						let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t30 = R([vandq_u32(t30[0], t32[0])]);
					}
					if !any(&t30) { break; }
				}
			}
			if any(&live) {
				let t33 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x2, 28u32);
				let t34: R<1> = R([vcneq_u32(t33[0], t7[0])]);
				let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
				if any(&t35) {
					let mut t36 = t35;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t36[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t37 = splat(7u32);
						res = R([vbslq_u32(t36[0], t37[0], res[0])]);
						live = R([vbicq_u32(live[0], t36[0])]);
						t36 = R([vandq_u32(t36[0], live[0])]);
						if any(&t36) {
							let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t36 = R([vandq_u32(t36[0], t38[0])]);
						}
						if !any(&t36) { break; }
					}
				}
				if any(&live) {
					let mut t39 = live;
					loop {
						x9 = ice6d1c0f04c02f65(l, lid0, t39, &mut (*x0), x5, &mut x8, &mut (*x3));
						let t40: R<1> = R([vcneq_u32(x9[0], t7[0])]);
						let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
						{
							res = R([vbslq_u32(t41[0], x9[0], res[0])]);
							live = R([vbicq_u32(live[0], t41[0])]);
						}
						t39 = R([vandq_u32(t39[0], live[0])]);
						if any(&t39) {
							let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t39 = R([vandq_u32(t39[0], t42[0])]);
						}
						if !any(&t39) { break; }
					}
					if any(&live) {
						let t43 = cat_w(lo(x2), Z1);
						let t44 = splat64(0i64 as u64);
						ib0638640ec43fe45(l, lid0, live, x1b, x1i, 0u32, (*x0)[21], t43, x8, 0i64, t44, t44);
						x10 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x5, 30u32);
						let t45: R<1> = R([vcneq_u32(x10[0], t7[0])]);
						let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
						if any(&t46) {
							let mut t47 = t46;
							loop {
								let t48 = splat((-1i32) as u32);
								x11 = iad26eef56539517d(l, lid0, t47, &mut (*x0), x1b, x1i, x2, t48, x10, &mut (*x3));
								let t49: R<1> = R([vcneq_u32(x11[0], t7[0])]);
								let t50: R<1> = R([vandq_u32(t47[0], t49[0])]);
								{
									res = R([vbslq_u32(t50[0], x11[0], res[0])]);
									live = R([vbicq_u32(live[0], t50[0])]);
								}
								t47 = R([vandq_u32(t47[0], live[0])]);
								if any(&t47) {
									let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t47 = R([vandq_u32(t47[0], t51[0])]);
								}
								if !any(&t47) { break; }
							}
						}
						if any(&live) {
							x12 = idae18b6520e2f2eb(l, lid0, live, &mut (*x0), x2, 27u32);
							let t52: R<1> = R([vceqq_u32(x12[0], t7[0])]);
							let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
							{
								res = R([vbslq_u32(t53[0], t7[0], res[0])]);
								live = R([vbicq_u32(live[0], t53[0])]);
							}
							if any(&live) {
								let t54 = iba61f864e9bceaa6(l, lid0, live, &mut (*x0), x12);
								let t55 = splat(23u32);
								let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
								let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
								if any(&t57) {
									let mut t58 = t57;
									loop {
										(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t58[0], x12[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
										let t59 = splat(8u32);
										res = R([vbslq_u32(t58[0], t59[0], res[0])]);
										live = R([vbicq_u32(live[0], t58[0])]);
										t58 = R([vandq_u32(t58[0], live[0])]);
										if any(&t58) {
											let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t58 = R([vandq_u32(t58[0], t60[0])]);
										}
										if !any(&t58) { break; }
									}
								}
								if any(&live) {
									x13 = splat(0i32 as u32);
									x14 = i6781c27d460af23d(l, lid0, live, &mut (*x0), x12);
									let mut t61 = live;
									loop {
										let t62: R<1> = R([vcneq_u32(x14[0], t7[0])]);
										t61 = R([vandq_u32(t61[0], t62[0])]);
										if !any(&t61) { break; }
										let mut t63 = Z1;
										let t64 = i47e9c1c09a6b8389(l, lid0, t61, &mut (*x0), x14);
										let t65: R<1> = R([vmvnq_u32(t64[0])]);
										let t66: R<1> = R([vandq_u32(t61[0], t65[0])]);
										if any(&t66) {
											t63 = R([vorrq_u32(t63[0], t66[0])]);
										}
										let t67: R<1> = R([vbicq_u32(vandq_u32(t61[0], live[0]), t63[0])]);
										if any(&t67) {
											x15 = iba61f864e9bceaa6(l, lid0, t67, &mut (*x0), x14);
											let t68 = splat(25u32);
											let t69: R<1> = R([vceqq_u32(x15[0], t68[0])]);
											let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
											if any(&t70) {
												let mut t71 = t70;
												loop {
													let t72 = (*x0)[22];
													x16 = ia92ee935a824e1aa(l, lid0, t71, &mut (*x0), x1b, x1i, x2, x13, t72, x14, &mut (*x3));
													let t73: R<1> = R([vcneq_u32(x16[0], t7[0])]);
													let t74: R<1> = R([vandq_u32(t71[0], t73[0])]);
													{
														res = R([vbslq_u32(t74[0], x16[0], res[0])]);
														live = R([vbicq_u32(live[0], t74[0])]);
													}
													t71 = R([vandq_u32(t71[0], live[0])]);
													if any(&t71) {
														let t75 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t71 = R([vandq_u32(t71[0], t75[0])]);
													}
													if !any(&t71) { break; }
												}
											}
											let t76: R<1> = R([vbicq_u32(t67[0], t69[0])]);
											if any(&t76) {
												let t77 = splat(26u32);
												let t78: R<1> = R([vceqq_u32(x15[0], t77[0])]);
												let t79: R<1> = R([vandq_u32(t76[0], t78[0])]);
												if any(&t79) {
													x17 = idae18b6520e2f2eb(l, lid0, t79, &mut (*x0), x14, 33u32);
													let t80: R<1> = R([vceqq_u32(x17[0], t7[0])]);
													let t81: R<1> = R([vandq_u32(t79[0], t80[0])]);
													if any(&t81) {
														let mut t82 = t81;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t82[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t83 = splat(9u32);
															res = R([vbslq_u32(t82[0], t83[0], res[0])]);
															live = R([vbicq_u32(live[0], t82[0])]);
															t82 = R([vandq_u32(t82[0], live[0])]);
															if any(&t82) {
																let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t82 = R([vandq_u32(t82[0], t84[0])]);
															}
															if !any(&t82) { break; }
														}
													}
													let t85: R<1> = R([vbicq_u32(vandq_u32(t79[0], live[0]), t63[0])]);
													if any(&t85) {
														let t86 = iba61f864e9bceaa6(l, lid0, t85, &mut (*x0), x17);
														let t87: R<1> = R([vcneq_u32(t86[0], t68[0])]);
														let t88: R<1> = R([vandq_u32(t85[0], t87[0])]);
														if any(&t88) {
															let mut t89 = t88;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t89[0], x17[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t90 = splat(10u32);
																res = R([vbslq_u32(t89[0], t90[0], res[0])]);
																live = R([vbicq_u32(live[0], t89[0])]);
																t89 = R([vandq_u32(t89[0], live[0])]);
																if any(&t89) {
																	let t91 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t89 = R([vandq_u32(t89[0], t91[0])]);
																}
																if !any(&t89) { break; }
															}
														}
														let t92: R<1> = R([vbicq_u32(vandq_u32(t85[0], live[0]), t63[0])]);
														if any(&t92) {
															let mut t93 = t92;
															loop {
																let t94 = (*x0)[23];
																x18 = ia92ee935a824e1aa(l, lid0, t93, &mut (*x0), x1b, x1i, x2, x13, t94, x17, &mut (*x3));
																let t95: R<1> = R([vcneq_u32(x18[0], t7[0])]);
																let t96: R<1> = R([vandq_u32(t93[0], t95[0])]);
																{
																	res = R([vbslq_u32(t96[0], x18[0], res[0])]);
																	live = R([vbicq_u32(live[0], t96[0])]);
																}
																t93 = R([vandq_u32(t93[0], live[0])]);
																if any(&t93) {
																	let t97 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t93 = R([vandq_u32(t93[0], t97[0])]);
																}
																if !any(&t93) { break; }
															}
														}
													}
												}
												let t98: R<1> = R([vbicq_u32(t76[0], t78[0])]);
												if any(&t98) {
													let t99 = splat(27u32);
													let t100: R<1> = R([vceqq_u32(x15[0], t99[0])]);
													let t101: R<1> = R([vandq_u32(t98[0], t100[0])]);
													if any(&t101) {
														x19 = idae18b6520e2f2eb(l, lid0, t101, &mut (*x0), x14, 35u32);
														let t102: R<1> = R([vceqq_u32(x19[0], t7[0])]);
														let t103: R<1> = R([vandq_u32(t101[0], t102[0])]);
														if any(&t103) {
															let mut t104 = t103;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t104[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																let t105 = splat(11u32);
																res = R([vbslq_u32(t104[0], t105[0], res[0])]);
																live = R([vbicq_u32(live[0], t104[0])]);
																t104 = R([vandq_u32(t104[0], live[0])]);
																if any(&t104) {
																	let t106 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t104 = R([vandq_u32(t104[0], t106[0])]);
																}
																if !any(&t104) { break; }
															}
														}
														let t107: R<1> = R([vbicq_u32(vandq_u32(t101[0], live[0]), t63[0])]);
														if any(&t107) {
															let t108 = sx64(x13);
															let t109 = ie8a881b8ff706423(l, lid0, t107, &mut (*x0), x19);
															let t110 = cat_w(lo(x2), Z1);
															ib0638640ec43fe45(l, lid0, t107, x1b, x1i, 1u32, (*x0)[21], t110, t108, (-1i32) as i64, (*x0)[24], t109);
															x20 = 0u32;
															let mut t111 = t107;
															loop {
																let t112 = splat(if x20 < 2u32 { u32::MAX } else { 0 });
																t111 = R([vandq_u32(t111[0], t112[0])]);
																if !any(&t111) { break; }
																let t113: u32;
																if ((x20) == (0u32)) {
																	t113 = 34u32;
																} else {
																	t113 = 36u32;
																}
																x21 = idae18b6520e2f2eb(l, lid0, t111, &mut (*x0), x14, t113);
																let t114: R<1> = R([vceqq_u32(x21[0], t7[0])]);
																let t115: R<1> = R([vandq_u32(t111[0], t114[0])]);
																if any(&t115) {
																	let mut t116 = t115;
																	loop {
																		(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t116[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
																		let t117 = splat(12u32);
																		res = R([vbslq_u32(t116[0], t117[0], res[0])]);
																		live = R([vbicq_u32(live[0], t116[0])]);
																		t116 = R([vandq_u32(t116[0], live[0])]);
																		if any(&t116) {
																			let t118 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t116 = R([vandq_u32(t116[0], t118[0])]);
																		}
																		if !any(&t116) { break; }
																	}
																}
																let t119: R<1> = R([vandq_u32(t111[0], live[0])]);
																if any(&t119) {
																	let t120 = sx64(x13);
																	let t121 = cat_w(lo(x2), Z1);
																	let t122 = splat64((x20 as i64) as u64);
																	let t123 = cat_w(lo(x21), Z1);
																	ib0638640ec43fe45(l, lid0, t119, x1b, x1i, 2u32, (*x0)[21], t121, t120, (-1i32) as i64, t122, t123);
																	let mut t124 = t119;
																	loop {
																		x22 = i83907c7acd4e7add(l, lid0, t124, &mut (*x0), x1b, x1i, x21, &mut (*x3));
																		let t125: R<1> = R([vcneq_u32(x22[0], t7[0])]);
																		let t126: R<1> = R([vandq_u32(t124[0], t125[0])]);
																		{
																			res = R([vbslq_u32(t126[0], x22[0], res[0])]);
																			live = R([vbicq_u32(live[0], t126[0])]);
																		}
																		t124 = R([vandq_u32(t124[0], live[0])]);
																		if any(&t124) {
																			let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																			t124 = R([vandq_u32(t124[0], t127[0])]);
																		}
																		if !any(&t124) { break; }
																	}
																}
																let t128: R<1> = R([vandq_u32(t111[0], live[0])]);
																let t129 = x20;
																x20 = x20.wrapping_add(1u32);
																t111 = R([vandq_u32(t111[0], live[0])]);
															}
														}
													}
													let t130: R<1> = R([vbicq_u32(t98[0], t100[0])]);
													if any(&t130) {
														let mut t131 = t130;
														loop {
															(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t131[0], x14[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
															let t132 = splat(13u32);
															res = R([vbslq_u32(t131[0], t132[0], res[0])]);
															live = R([vbicq_u32(live[0], t131[0])]);
															t131 = R([vandq_u32(t131[0], live[0])]);
															if any(&t131) {
																let t133 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t131 = R([vandq_u32(t131[0], t133[0])]);
															}
															if !any(&t131) { break; }
														}
													}
												}
											}
											let t134: R<1> = R([vbicq_u32(vandq_u32(t67[0], live[0]), t63[0])]);
											if any(&t134) {
												let t135 = x13;
												x13 = R([vsubq_u32(x13[0], t134[0])]);
											}
										}
										let t136: R<1> = R([vandq_u32(t61[0], live[0])]);
										let t137 = ie391e5a30b19159d(l, lid0, t136, &mut (*x0), x12, x14);
										x14 = R([vbslq_u32(t136[0], t137[0], x14[0])]);
										t61 = R([vandq_u32(t61[0], live[0])]);
									}
									if any(&live) {
										res = R([vbslq_u32(live[0], t7[0], res[0])]);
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

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic15045e605c57842(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u64 = 0;
	let mut x36 = Z2;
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
		x35 = (x33.wrapping_add(328usize) as *const u64).read_unaligned();
		(x34.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x35)));
		(x34.wrapping_add(328usize) as *mut u64).write_unaligned(x35);
		let t12 = (x33.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		let mut t13: R<2>;
		if all(&live) {
			let t14 = vld2q_u32((t12 as *const u32).add(0));
			t13 = R([t14.0, t14.1]);
		} else {
			let t15 = ix_on(live, t1);
			t13 = ld_u64(x33.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x36 = t13;
		let t16 = x36 * x36;
		let t17 = (x34.wrapping_add(336usize) as *const u8).add((x32 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), Reg2(t16[0], t16[1]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

