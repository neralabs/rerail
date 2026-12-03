//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_drop_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31b7b592c206bc9(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x40 = [0u8; 4160];
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: *const u8 = core::ptr::null();
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x37_0: u64 = 0;
	let mut x37_8: i64 = 0;
	let [mut x43, mut x46, mut x49, mut x50_0, mut x50_4] = [Z1; 5];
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	x37_0 = (arg2 as *const u64).read_unaligned();
	x37_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x38 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x41 = if23d9fa2a5d5b457(l, lid0, t0.as_ptr(), x37_0 as u32, x40.as_mut_ptr() as *const u8);
	x42 = i2f8ba3661375c634(l, lid0, x38);
	let t16 = Z1;
	x43 = t16;
	x44 = x30;
	loop {
		let t17 = iota(x44);
		let t18 = splat(x42);
		let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
		if !all(&t19) { break; }
		let t20 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x38, x44);
		let t21 = i57fcef0d8aa4c2ed(l, lid0, splat(u32::MAX), x40.as_mut_ptr() as *const u8, x41, t20, 0u64 as u64 as usize as *const u8, t16, 0i32);
		x43 = R([vaddq_u32(x43[0], t21[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let mut t22 = live;
	loop {
		let t23 = iota(x44);
		let t24 = splat(x42);
		let t25: R<1> = R([vcltq_u32(t23[0], t24[0])]);
		t22 = R([vandq_u32(t22[0], t25[0])]);
		if !any(&t22) { break; }
		let t26: R<2>;
		let t27 = bits(&t22);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 32];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic7474d6b40a5db1b(l, lid0, x38, x44.wrapping_add(j as u32));
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[16 + j] = (t31 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t26 = i76edd25a652fc16c(l, lid0, t22, x38, x44);
		}
		let t32 = i57fcef0d8aa4c2ed(l, lid0, t22, x40.as_mut_ptr() as *const u8, x41, t26, 0u64 as u64 as usize as *const u8, t16, 0i32);
		let t33: R<1> = R([vaddq_u32(x43[0], t32[0])]);
		x43 = R([vbslq_u32(t22[0], t33[0], x43[0])]);
		let t34: R<1> = R([vandq_u32(t22[0], live[0])]);
		x44 = x44.wrapping_add(x31);
	}
	let t35 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x43, x30, x31, shared);
	x43 = splat(t35);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t36 = iota(x30);
		let t37: R<1> = R([vceqq_u32(t36[0], t16[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39 = splat64(x39 as usize as u64);
			let t40 = i315b9df1566aeb43(l, lid0, t38, t39, x43);
			let t41 = bits(&t38);
			if t41 != 0 {
			    let j = 31 - t41.leading_zeros() as usize;
			    (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t40)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x45 = (shared_x28.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x46 = t16;
	if ((x45) == (4294967295u32)) {
		return;
	}
	x47 = 0u32;
	loop {
		if !(x47 < x42) { break; }
		x48 = x30.wrapping_add(x47);
		let t42 = iota(x48);
		let t43 = splat(x42);
		let t44: R<1> = R([vcltq_u32(t42[0], t43[0])]);
		let mut t45 = Z1;
		let t46: R<1> = R([vmvnq_u32(t44[0])]);
		if any(&t44) {
			let t47: R<2>;
			let t48 = bits(&t44);
			if t48.count_ones() <= 2 {
				let mut t49 = [0u32; 32];
				let mut t50 = t48;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					let t51 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t52: u64 = t51 as u64;
					t49[j] = t52 as u32;
					t49[16 + j] = (t52 >> 32) as u32;
				}
				t47 = core::mem::transmute::<[u32; 32], R<2>>(t49);
			} else {
				t47 = i76edd25a652fc16c(l, lid0, t44, x38, x48);
			}
			let t53 = i57fcef0d8aa4c2ed(l, lid0, t44, x40.as_mut_ptr() as *const u8, x41, t47, 0u64 as u64 as usize as *const u8, t16, 0i32);
			t45 = R([vbslq_u32(t44[0], t53[0], t45[0])]);
		}
		{
			t45 = R([vbslq_u32(t46[0], t16[0], t45[0])]);
		}
		x49 = t45;
		let t54 = id8f6ecd9da71ea73(l, lid0, splat(u32::MAX), x49, x30, x31, shared);
		let t55 = iota(0u32);
		x50_0 = ld_u32((t54.as_ptr() as *const u8) as *const u8, t55, 8);
		x50_4 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(4) as *const u8, t55, 8);
		let t56: R<1> = R([vcneq_u32(x49[0], t16[0])]);
		if any(&t56) {
			let t57: R<2>;
			let t58 = bits(&t56);
			if t58.count_ones() <= 2 {
				let mut t59 = [0u32; 32];
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = ic7474d6b40a5db1b(l, lid0, x38, x48.wrapping_add(j as u32));
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[16 + j] = (t62 >> 32) as u32;
				}
				t57 = core::mem::transmute::<[u32; 32], R<2>>(t59);
			} else {
				t57 = i76edd25a652fc16c(l, lid0, t56, x38, x48);
			}
			let t63 = splat(x45);
			let t64: R<1> = R([vaddq_u32(t63[0], x46[0])]);
			let t65: R<1> = R([vaddq_u32(t64[0], x50_0[0])]);
			let t66 = i57fcef0d8aa4c2ed(l, lid0, t56, x40.as_mut_ptr() as *const u8, x41, t57, x39, t65, x37_8 as i32);
		}
		x46 = R([vaddq_u32(x46[0], x50_4[0])]);
		x47 = x47.wrapping_add(x31);
	}
}

/// `clif_f16_get`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie399122d2f4d2098(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> u64 {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x5 = ic98fe408eba121a3(l, lid0, live, x0, x1, x2, x3);
	x6 = ia70517574e3027a4(l, lid0, live, x0, x1, x2, 1u32.wrapping_add(x3), x4.wrapping_shr(10u32 as u32));
	x7 = ::rerail_reads::lanes::clif_t_mask(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x5)).0;
	let t0 = ::rerail_reads::lanes::clif_f16_ld(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x0 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x1 as usize), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>(x2 as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x6), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x4 & 1023u32).wrapping_mul(x5)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(8u32)).0;
	x8 = t0 & x7;
	let t1: u64;
	if ((x8) == (x7)) {
		t1 = i2f69491af01761a1(l, lid0, live, x0, x1, x2, x3.wrapping_add(1u32), x4);
	} else {
		t1 = x8;
	}
	res = t1;
	return res;
}

/// `semi_change_semi_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f71c417959ae07(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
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
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t5 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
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
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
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
							let t19: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t20: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t21: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23 = i12a08f808c7a646e(l, lid0, splat(u32::MAX), t0.as_ptr(), t19, t20, ph, t21, t22);
							t17[j] = t23;
						}
						t15 = core::mem::transmute::<[u32; 16], R<1>>(t17);
					} else {
						let t24: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t25: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t26: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28 = i12a08f808c7a646e(l, lid0, t13, t0.as_ptr(), t24, t25, ph, t26, t27);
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
					idc2664276807d1d5(l, lid0, x30, ph, t30[j]);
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

/// `sk_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4336067a61b4546(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>) {
	let mut live = k;
	let t0 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 16>(x0b as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x0i))), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x1)))));
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie48aad283aad7d65(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = Z1;
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 24);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t9 = splat(1u32);
		let t10: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t9[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t10[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t11: R<1> = R([t8[0]]);
		let t12 = t7 + cat_w(t11, Z1);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 24);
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
				let t42 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t41, 24);
				let t43: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t42[0])]);
				let t44: R<1> = R([vandq_u32(t40[0], t43[0])]);
				t38 = R([vandq_u32(t38[0], t44[0])]);
				if !any(&t38) { break; }
				let t45 = ix_on(t38, t0);
				let t46 = ld_u64(x0b as *const u8, t45, 24);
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
			let t57 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t56, 24);
			let t58: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t57[0])]);
			let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
			if any(&t59) {
				let t60 = i7d881ea48724f194(l, lid0, t59, t16, &mut (*x2));
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				let t61 = ix_on(live, t0);
				let t62 = ld_u64(x0b as *const u8, t61, 24);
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
						let t91 = i6861048802417ecb(l, lid0, t90, x0b, x0i, &mut (*x1));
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

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie48d075a382fb305(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = icd8e507a95feb1e1(l, lid0, live, x0, x1);
	let t0 = splat(15u32);
	let t1 = i598495a9c52a294f(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5152e37f67315a8(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ib9cf6635cc776d49(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 0i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = i10ec81a4ee76e698(l, lid0, splat(u32::MAX), t17, t19);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t22 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t23 = i395a41c26edc114a(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t24 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t18, 184);
	let t25 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t26: R<1> = R([vmulq_u32(t24[0], t25[0])]);
	let t27 = i03b1c4100f556941(l, lid0, splat(u32::MAX), t21, t22, t26);
	i45bef276de2f40d0(l, lid0, t16.as_ptr() as *const u8, 0u32, t20.as_ptr() as *const u8, 0u32, t27.as_ptr() as *const u8, 0u32, x35, x30, x31, shared_x28);
}

/// `same_cols`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5f550415024bb89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>, x3: *const u8, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x1);
		let t3 = splat(x6);
		let t4 = if5dc5e31970a99bf(l, lid0, t0, x0, t2, x2, t3);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 32];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x3, x4.wrapping_add(j as u32), x6);
				let t10: u64 = t9 as u64;
				t7[j] = t10 as u32;
				t7[16 + j] = (t10 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 32], R<2>>(t7);
		} else {
			let t11 = splat64(x3 as usize as u64);
			let t12 = iota(x4);
			let t13 = splat(x6);
			t5 = ida10d64194e4ab8c(l, lid0, t0, t11, t12, t13);
		}
		let t14 = ne64(t4, t5);
		let t15: R<1> = R([vandq_u32(t0[0], t14[0])]);
		{
			let t16 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t15[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_lang_name`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie607bbebe758a2a0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 24]; 16] {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x6_8, mut x6_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 16] = [[0u8; 24]; 16];
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(328usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	x4 = 336u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = x4.wrapping_add(4u32.wrapping_mul(x3));
	x6_0 = 0usize as *const u8;
	let t0 = Z1;
	x6_8 = t0;
	x6_12 = t0;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t1: R<1> = R([vcgtq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t3) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], t6[0])]);
		let t9 = splat(x4);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		t2 = R([vbslq_u32(t3[0], t12[0], t2[0])]);
	}
	{
		t2 = R([vbslq_u32(t4[0], t0[0], t2[0])]);
	}
	let t13 = splat(x5);
	x6_8 = R([vaddq_u32(t13[0], t2[0])]);
	let t14 = splat(4u32);
	let t15: R<1> = R([vmulq_u32(t14[0], x1[0])]);
	let t16 = splat(x4);
	let t17: R<1> = R([vaddq_u32(t16[0], t15[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u32(x0 as *const u8, t18, 1);
	let t20 = splat(x5);
	x6_12 = R([vaddq_u32(t20[0], t19[0])]);
	x6_16 = 0i32 != 0;
	let mut t21 = [[0u8; 24]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x6_8);
	let t23 = core::mem::transmute::<R<1>, [u32; 16]>(x6_12);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t21[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t21[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t21[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t21[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t21[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `text_it`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie66b65b1283b46b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> [u8; 40] {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut x1_16: u32 = 0;
	let mut x1_20: u32 = 0;
	let mut x1_24: u32 = 0;
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let mut live = k;
	let mut res: [u8; 40] = [0u8; 40];
	if !any(&live) { return res; }
	x1_0 = (x0 as *const u32).read_unaligned();
	x1_4 = (x0.wrapping_add(4) as *const u32).read_unaligned();
	x1_8 = (x0.wrapping_add(8) as *const u32).read_unaligned();
	x1_12 = (x0.wrapping_add(12) as *const u32).read_unaligned();
	x1_16 = (x0.wrapping_add(16) as *const u32).read_unaligned();
	x1_20 = (x0.wrapping_add(20) as *const u32).read_unaligned();
	x1_24 = a0;
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t0 = [0u8; 40];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x1_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x1_20);
	(t0.as_mut_ptr().add(24) as *mut u32).write_unaligned(x1_24);
	(t0.as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36);
	res = (t0.as_ptr() as *const [u8; 40]).read_unaligned();
	return res;
}

/// `consolidate_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie68e6e76d493c3e9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = iee400b70c567fe29(l, lid0, splat(u32::MAX), x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i0aa8d24318f1973d(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = idf15d465efeb3803(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, (t5.as_ptr() as *const u32).read_unaligned().wrapping_mul(t6));
	let mut t7: bool = x9;
	if !t7 {
		t7 = x10;
	}
	res = t7;
	return res;
}

/// `rel_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie713fe6cb41d6eb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie753be31fd6aa15a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = i19b9ecba5ac7d49b(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x2[0], t0[0])]);
	let t2 = splat(24u32);
	let t3: R<1> = R([vaddq_u32(x2[0], t2[0])]);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0 as *const u8, t4, 1);
	let t6 = splat(8u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(t1[0], t7[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		t9 = R([vbslq_u32(t10[0], x2[0], t9[0])]);
	}
	{
		t9 = R([vbslq_u32(t11[0], t0[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `layer_part_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie75eee4966f8df7c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
		let t11 = i153475363ec58b7a(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t11[r], t5[r])));
	}
	res = t5;
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie82998d9b2da8f8a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32, x2: u32) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = x1 < x2;
	if t0 {
		t0 = ((x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as i32) == 43i32;
	}
	if t0 {
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	if ((x1) == (x2)) {
		res = 4294967295u32;
		return res;
	}
	x3 = 0u64;
	't2: loop {
		if !(x1 < x2) { break; }
		x4 = (x0.wrapping_add((x1 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t3: u32;
		if (((x4).wrapping_sub(48u32)) < (10u32)) {
			t3 = x4.wrapping_sub(48u32);
		} else {
			let t4: u32;
			if (((((x4) | (32u32))).wrapping_sub(97u32)) < (6u32)) {
				t4 = (x4 | 32u32).wrapping_sub(97u32).wrapping_add(10u32);
			} else {
				t4 = 16u32;
			}
			t3 = t4;
		}
		x5 = t3;
		if ((x5) == (16u32)) {
			res = 4294967295u32;
			return res;
		}
		x3 = x3.wrapping_mul(16u64).wrapping_add(x5 as u64);
		if ((x3) > (4294967295u64)) {
			res = 4294967295u32;
			return res;
		}
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	res = x3 as u32;
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie875493852b66e2b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (x3.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie88d1cfa6f4286b6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: i64 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = iacac44d6a8f4bde5(l, lid0, live, x0, x1, x2);
	if ((x3) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = i4ae5160894f9d0c6(l, lid0, live, x0, x3);
	x4 = i35cf0f3ff4565174(l, lid0, live, t0.as_ptr(), x2);
	x5 = x1;
	't1: loop {
		if !(x5 != x3) { break; }
		let t2 = i4ae5160894f9d0c6(l, lid0, live, x0, x5);
		let t3 = i84ba2ace711d7f5d(l, lid0, live, t2.as_ptr(), x4, x2);
		if t3 {
			res = 0i32 != 0;
			return res;
		}
		x5 = (t2.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
	}
	res = 1i32 != 0;
	return res;
}

/// `sk_decode_cleared`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8a41a45222a886a(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = i0bec236fd89aac22(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `runs_set`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8cfb02f572f0a47(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: i64) {
	let mut x4: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		(x0.wrapping_add(x4.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *mut i64).write_unaligned(x3);
	} else {
		(x0.wrapping_add(x4.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *mut i32).write_unaligned(x3 as i32);
	}
}

/// `rows_init`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie91df85af503c493(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: u32, x5: R<1>) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		if !(x6 < x4) { break; }
		let t0 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t1 = splat(255u32);
		let t2: R<1> = R([vandq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t0].0[0], t1[0])]);
		let t3 = splat(x6.wrapping_mul(776u32));
		let t4: R<1> = R([vaddq_u32(x2[0], t3[0])]);
		let t5 = Z1;
		let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
		let t7 = words1(t6);
		stj_u32(live, t2, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
		let t8 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = splat(65540u32);
		let t10: R<1> = R([vceqq_u32((*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[t8].0[0], t9[0])]);
		let mut t11 = Z1;
		let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
		{
			let t14 = splat((-2147483648i32) as u32);
			t11 = R([vbslq_u32(t12[0], t14[0], t11[0])]);
		}
		{
			let t15 = splat(0i32 as u32);
			t11 = R([vbslq_u32(t13[0], t15[0], t11[0])]);
		}
		let t16 = splat(x6.wrapping_mul(776u32));
		let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
		let t18 = splat(4u32);
		let t19: R<1> = R([vaddq_u32(t17[0], t18[0])]);
		let t20 = words1(t19);
		stj_u32(live, t11, |j| (x0 as *mut u8).add(t20[j] as usize * 1));
		let t21 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t22 = splat(8u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = words1(t23);
	stj_u32(live, x5, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	let t25 = splat(20u32);
	let t26: R<1> = R([vaddq_u32(x1[0], t25[0])]);
	let t27 = splat(x4);
	let t28 = words1(t26);
	stj_u32(live, t27, |j| (x0 as *mut u8).add(t28[j] as usize * 1));
	let t29 = splat(24u32);
	let t30: R<1> = R([vaddq_u32(x1[0], t29[0])]);
	let t31 = splat(x4);
	ie9bd61efa50485c8(l, lid0, live, x0, t30, x2, t31, 8u32);
}

/// `k0_pass_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92a596b3f69a018(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x33 = [[0u8; 200]; 16];
	let mut x37 = [[0u8; 136]; 16];
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: *const u8 = core::ptr::null();
	let mut x41: *const u8 = core::ptr::null();
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x34, mut x35, mut x36, mut x38] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let t0 = ic282e46b40e447f3(l, lid0, tab, blk0, blk1, blk2, blk3, blk4, blk5, blk6, blk7, blk8, blk9, blk10, blk11, blk12, blk13, blk14, blk15, blk16, blk17, blk18, blk19, blkd);
	x30 = ica1e3f42a1079222(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i7784ea28afd5fd48(l, lid0, arg5, ph, x30);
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
		let t12 = splat(4294967295u32);
		x35 = t12;
		let t13 = t0.as_ptr();
		let t14 = x33.as_mut_ptr() as *const u8;
		x36 = id4e389f844c01492(l, lid0, live, t13, arg1, arg2, t1, t14, 0u32, &mut x34);
		let t15 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t15[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t16 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t16[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t17 = Z1;
		let t18 = iota(0u32);
		let t19 = words1(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8) as *mut u8).add(t19[j] as usize * 136));
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t20[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t21 = words1(t18);
		stj_u32(live, t17, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t21[j] as usize * 136));
		let t22 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t22[j] != 0 { core::ptr::write_bytes(((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t23 = splat64(0u64);
		let t24 = words1(t18);
		stj_u64(live, t23, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t24[j] as usize * 136));
		let t25 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t26 = words1(t18);
		stj_u8(live, t25, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t26[j] as usize * 136));
		let t27 = splat(0i32 as u32);
		let t28 = words1(t18);
		stj_u32(live, t27, |j| ((x37.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t28[j] as usize * 136));
		let t29 = x33.as_mut_ptr() as *const u8;
		let t30 = x37.as_mut_ptr() as *const u8;
		x38 = i8f7558b22b148d04(l, lid0, live, t29, 0u32, t30, 0u32, x36, &mut x35);
		x39 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x40 = id0760d95519e7ff2(l, lid0, live, t0.as_ptr(), arg2);
		x41 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x42 = iedeb8262966b3b5c(l, lid0, live, x40);
		x43 = 0u32;
		loop {
			if !(x43 < 8u32) { break; }
			let t31 = ix_on(live, t18);
			let t32 = ld_u32((x37.as_mut_ptr() as *const u8).wrapping_add((x43 as u64).wrapping_mul(4u64) as usize) as *const u8, t31, 136);
			let t33 = ifaeaa7447b81b56f(l, lid0, live, x42);
			let t34: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(x43).wrapping_mul(4u32).wrapping_add(t33)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t35 = words1(t34);
			stj_u32(live, t32, |j| (x39 as *mut u8).add(t35[j] as usize * 1));
			let t36 = x43;
			x43 = x43.wrapping_add(1u32);
		}
		let t37: R<1> = R([vcneq_u32(x38[0], t12[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39: R<1>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 16];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x42);
					t41[j] = t43;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t41);
			} else {
				let t44 = ifaeaa7447b81b56f(l, lid0, t38, x42);
				t39 = splat(t44);
			}
			let t45: R<1> = R([vmlaq_u32(vdupq_n_u32(x32.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t46: R<1> = R([vaddq_u32(t39[0], t45[0])]);
			let t47 = words1(t46);
			stj_u32(t38, t12, |j| (x39 as *mut u8).add(t47[j] as usize * 1));
		}
	}
}

/// `rr_sym_value`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie941256188daf76f(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie989d614338db2c1(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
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
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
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
		x47 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x41[t37], x30, x31, shared);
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

/// `span_set`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9bd61efa50485c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>, x3: R<1>, x4: u32) {
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1: R<1> = R([vandq_u32(x1[0], t0[0])]);
	x5 = cat_w(lo(t1), Z1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = splat(0i32 as u32);
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	{
		let t8: R<1> = R([x2[0]]);
		let t9 = cat_w(t8, Z1) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[1]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		for j in 0..16 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<1> = R([vld1q_u32(t13xl.as_ptr().add(0))]);
		let t15: R<1> = R([vld1q_u32(t13xh.as_ptr().add(0))]);
		let t16 = cat_w(t14, t15);
		let t17: R<1> = R([t16[0]]);
		t4 = R([vbslq_u32(t6[0], t17[0], t4[0])]);
	}
	let t18 = words1(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20: R<1> = R([vaddq_u32(x1[0], t19[0])]);
	let t21 = words1(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `k0_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9e945d001380f69(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1b: *const u8, x1i: u32, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i7518628096b50e88(l, lid0, live, &mut (*x0), x2);
	let t0 = splat(42u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = idda4d72611322189(l, lid0, t2, &mut (*x0), x2);
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t7 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 3u32, ((t5[16 + j] as u64) << 32 | t5[j] as u64) as i64, ((t6[j] as usize).wrapping_mul(1) as u64) as i64, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64, 0i64, 0i64, 0i64);
			}
		} else {
			let t9 = cat_w(lo(x2), Z1);
			let t10 = splat64(0i64 as u64);
			i0f063624a8c4b0a8(l, lid0, t2, x1b, x1i, 3u32, (*x0)[21], t9, t3, 0i64, t10, t10);
		}
	}
	let t11: R<1> = R([vbicq_u32(live[0], t1[0])]);
	if any(&t11) {
		let t12 = splat(46u32);
		let t13: R<1> = R([vceqq_u32(x4[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t11[0], t13[0])]);
		if any(&t14) {
			let t15 = i7ed83c152c484a34(l, lid0, t14, &mut (*x0), x2);
			let t16 = Z1;
			let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(t14[0], t17[0])]);
			if any(&t18) {
				let mut t19 = t18;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					res = R([vbslq_u32(t19[0], t16[0], res[0])]);
					live = R([vbicq_u32(live[0], t19[0])]);
					t19 = R([vandq_u32(t19[0], live[0])]);
					if any(&t19) {
						let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t19 = R([vandq_u32(t19[0], t20[0])]);
					}
					if !any(&t19) { break; }
				}
			}
			let t21: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t21) {
				let t22 = i7ed83c152c484a34(l, lid0, t21, &mut (*x0), x2);
				let t23 = bits(&t21);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t26 = core::mem::transmute::<R<1>, [u32; 16]>(t22);
					let mut t27 = t23;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 4u32, ((t24[16 + j] as u64) << 32 | t24[j] as u64) as i64, ((t25[j] as usize).wrapping_mul(1) as u64) as i64, ((t26[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64);
					}
				} else {
					let t28 = cat_w(lo(x2), Z1);
					let t29 = cat_w(lo(t22), Z1);
					let t30 = splat64(0i64 as u64);
					i0f063624a8c4b0a8(l, lid0, t21, x1b, x1i, 4u32, (*x0)[21], t28, t29, 0i64, t30, t30);
				}
			}
		}
		let t31: R<1> = R([vbicq_u32(t11[0], t13[0])]);
		if any(&t31) {
			let t32 = splat(44u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t31[0], t33[0])]);
			if any(&t34) {
				let t35 = i7e4632dd75d589b9(l, lid0, t34, &mut (*x0), x2, &mut x5);
				let t36: R<1> = R([vmvnq_u32(t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				if any(&t37) {
					let mut t38 = t37;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t38[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t39 = splat(1u32);
						res = R([vbslq_u32(t38[0], t39[0], res[0])]);
						live = R([vbicq_u32(live[0], t38[0])]);
						t38 = R([vandq_u32(t38[0], live[0])]);
						if any(&t38) {
							let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t38 = R([vandq_u32(t38[0], t40[0])]);
						}
						if !any(&t38) { break; }
					}
				}
				let t41: R<1> = R([vandq_u32(t34[0], live[0])]);
				if any(&t41) {
					let t42 = bits(&t41);
					if t42.count_ones() <= 2 {
						let t43 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
						let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let t45 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
						let mut t46 = t42;
						while t46 != 0 {
							let j = t46.trailing_zeros() as usize;
							t46 &= t46 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 5u32, ((t43[16 + j] as u64) << 32 | t43[j] as u64) as i64, ((t44[j] as usize).wrapping_mul(1) as u64) as i64, ((t45[16 + j] as u64) << 32 | t45[j] as u64) as i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t47 = cat_w(lo(x2), Z1);
						let t48 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t41, x1b, x1i, 5u32, (*x0)[21], t47, x5, 0i64, t48, t48);
					}
				}
			}
			let t49: R<1> = R([vbicq_u32(t31[0], t33[0])]);
			if any(&t49) {
				let t50 = splat(43u32);
				let t51: R<1> = R([vceqq_u32(x4[0], t50[0])]);
				let t52: R<1> = R([vandq_u32(t49[0], t51[0])]);
				if any(&t52) {
					let t53 = bits(&t52);
					if t53.count_ones() <= 2 {
						let t54 = core::mem::transmute::<R<2>, [u32; 32]>((*x0)[21]);
						let t55 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t56 = t53;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							id8b931b571353942(l, lid0, (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(136)), 6u32, ((t54[16 + j] as u64) << 32 | t54[j] as u64) as i64, ((t55[j] as usize).wrapping_mul(1) as u64) as i64, 0i64, 0i64, 0i64, 0i64);
						}
					} else {
						let t57 = cat_w(lo(x2), Z1);
						let t58 = splat64(0i64 as u64);
						i0f063624a8c4b0a8(l, lid0, t52, x1b, x1i, 6u32, (*x0)[21], t57, t58, 0i64, t58, t58);
					}
				}
				let t59: R<1> = R([vbicq_u32(t49[0], t51[0])]);
				if any(&t59) {
					let mut t60 = t59;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t60[0], x2[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
						let t61 = splat(2u32);
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
						t60 = R([vandq_u32(t60[0], live[0])]);
						if any(&t60) {
							let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t60 = R([vandq_u32(t60[0], t62[0])]);
						}
						if !any(&t60) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t63 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t63[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_clear`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1a89895a6ffe6b(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = splat(u32::MAX);
	(x0 as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(0u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(0u64);
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(0u8);
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	x2 = 0u32;
	loop {
		if !(x2 < 256u32) { break; }
		(x0.wrapping_add(336usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(0i32);
		let t1 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea1ff49f07fdfdc2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, mut x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<1> = R([t2[0]]);
		let t4: R<1> = R([vandq_u32(t3[0], vdupq_n_u32(255))]);
		let t5 = x1;
		x1 = R([vsubq_u32(x1[0], t0[0])]);
		let t6 = words1(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t8 = shr64(x2, 7u64 as u32);
		x2 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t8[r], x2[r])));
	}
	let t9: R<1> = R([x2[0]]);
	let t10: R<1> = R([vandq_u32(t9[0], vdupq_n_u32(255))]);
	let t11 = splat(1u32);
	let t12: R<1> = R([vaddq_u32(x1[0], t11[0])]);
	let t13 = x1;
	x1 = t12;
	let t14 = words1(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `n_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea67eccbc5506dda(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa23d27a3b30db4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i04e1099cdc922ba9(l, lid0, live, x0, x1, x2, x3);
	let t1 = i41ae6d930543b744(l, lid0, live, x0, x1, x2, x3);
	res = t0.wrapping_add(t1);
	return res;
}

/// `layer_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaacf9d64a24cbb1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(56usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	id53f47c813b1cd89(l, lid0, live, a0, 1u32);
	let t0 = splat64(a1 as usize as u64);
	res = i2d573bf9f58babea(l, lid0, live, t0, x1, x2);
	return res;
}

/// `ix_rank`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8575eeb76f7424(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
			t1 = i332ef09b66d5407e(l, lid0, splat(u32::MAX), x0, x6, x2);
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

/// `k0_relation`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebd342caa525ee6d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(200))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(200))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i2ee2c8c515910b59(l, lid0, live, t5, x1, 7u32);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let mut t9 = t8;
		loop {
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t9[0], x1[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t10 = splat(3u32);
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
			t9 = R([vandq_u32(t9[0], live[0])]);
			if any(&t9) {
				let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t9 = R([vandq_u32(t9[0], t11[0])]);
			}
			if !any(&t9) { break; }
		}
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i080fc3b2be3fca85(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			t12 = ie25c15c8f4d8ca93(l, lid0, live, x0b, x0i, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebe867b2b06da4c9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t5, 280);
			let t7 = ix_on(t3, t4);
			let t8 = ld_u32(x0b.wrapping_add(276u64 as usize) as *const u8, t7, 280);
			let t9: R<1> = R([vcltq_u32(t6[0], t8[0])]);
			t3 = R([vandq_u32(t3[0], t9[0])]);
			if !any(&t3) { break; }
			let mut t10 = Z1;
			let t11 = ix_on(t3, t4);
			let t12 = ld_u32(x0b.wrapping_add(264u64 as usize) as *const u8, t11, 280);
			let t13 = splat(1u32);
			let t14: R<1> = R([vceqq_u32(t12[0], t13[0])]);
			let mut t15 = Z1;
			let t16: R<1> = R([vandq_u32(t3[0], t14[0])]);
			let t17: R<1> = R([vbicq_u32(t3[0], t14[0])]);
			if any(&t16) {
				let t18 = ix_on(t16, t4);
				let t19 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t18, 280);
				let t20 = ix_on(t16, t4);
				let t21 = ld_u32(x0b.wrapping_add(268u64 as usize) as *const u8, t20, 280);
				let t22 = ix_on(t16, t4);
				let t23 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t22, 280);
				let t24: R<1>;
				let t25 = bits(&t16);
				if t25.count_ones() <= 2 {
					let t26 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
					let t27 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
					let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t23);
					let mut t29 = [0u32; 16];
					let mut t30 = t25;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = i68a7b422a8f795be(l, lid0, ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, 0u32, t27[j], t28[j]);
						t29[j] = t31;
					}
					t24 = core::mem::transmute::<[u32; 16], R<1>>(t29);
				} else {
					t24 = ibaa008ab1e0cd56f(l, lid0, t16, t19, 0u32, t21, t23);
				}
				t15 = R([vbslq_u32(t16[0], t24[0], t15[0])]);
			}
			if any(&t17) {
				let t32 = ix_on(t17, t4);
				let t33 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t32, 280);
				t15 = R([vbslq_u32(t17[0], t33[0], t15[0])]);
			}
			x1 = t15;
			let t34 = ix_on(t3, t4);
			let t35 = ld_u32(x0b.wrapping_add(272u64 as usize) as *const u8, t34, 280);
			let t36 = t35;
			let t37: R<1> = R([vaddq_u32(t35[0], t13[0])]);
			let t38 = words1(t4);
			stj_u32(t3, t37, |j| (x0b.wrapping_add(272u64 as usize) as *mut u8).add(t38[j] as usize * 280));
			let t39 = ix_on(t3, t4);
			let t40 = ld_u32(x0b.wrapping_add(176u64 as usize).wrapping_add(32u64 as usize) as *const u8, t39, 280);
			let t41: R<1> = R([vcltq_u32(x1[0], t40[0])]);
			let t42 = ix_on(t3, t4);
			let t43 = ld_u32(x0b.wrapping_add(176u64 as usize).wrapping_add(36u64 as usize) as *const u8, t42, 280);
			let t44: R<1> = R([vcgeq_u32(x1[0], t43[0])]);
			let t45: R<1> = R([vorrq_u32(t41[0], t44[0])]);
			let t46: R<1> = R([vandq_u32(t3[0], t45[0])]);
			if any(&t46) {
				t10 = R([vorrq_u32(t10[0], t46[0])]);
			}
			let t47: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t10[0])]);
			if any(&t47) {
				let t48 = ix_on(t47, t4);
				let t49 = ld_u32(x0b.wrapping_add(260u64 as usize) as *const u8, t48, 280);
				let t50 = i153475363ec58b7a(l, lid0, t47, x0b.wrapping_add(176u64 as usize), x0i, x1, t49);
				let t51 = ix_on(t47, t4);
				let t52 = ld_u64(x0b.wrapping_add(240u64 as usize) as *const u8, t51, 280);
				let t53 = ne64(t50, t52);
				let t54: R<1> = R([vandq_u32(t47[0], t53[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t4);
					let t56 = ld_u32(x0b.wrapping_add(264u64 as usize) as *const u8, t55, 280);
					let t57 = Z1;
					let t58: R<1> = R([vceqq_u32(t56[0], t57[0])]);
					let t59: R<1> = R([vandq_u32(t54[0], t58[0])]);
					if any(&t59) {
						let t60 = ix_on(t59, t4);
						let t61 = ld_u32(x0b.wrapping_add(276u64 as usize) as *const u8, t60, 280);
						let t62 = words1(t4);
						stj_u32(t59, t61, |j| (x0b.wrapping_add(272u64 as usize) as *mut u8).add(t62[j] as usize * 280));
					}
					t10 = R([vorrq_u32(t10[0], t54[0])]);
				}
				let t63: R<1> = R([vbicq_u32(vandq_u32(t47[0], live[0]), t10[0])]);
				if any(&t63) {
					let t64 = ix_on(t63, t4);
					let t65 = ld_u32(x0b.wrapping_add(248u64 as usize) as *const u8, t64, 280);
					let t66 = ix_on(t63, t4);
					let t67 = ld_u32(x0b.wrapping_add(252u64 as usize) as *const u8, t66, 280);
					let t68 = ia86f8b6820f8366c(l, lid0, t63, x0b, x0i, t65, t67, x0b.wrapping_add(176u64 as usize), x0i, x1);
					let t69: R<1> = R([vandq_u32(t63[0], t68[0])]);
					{
						res = R([vbslq_u32(t69[0], x1[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t70: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t70) {
			let t71 = iota(x0i);
			let t72 = ix_on(t70, t71);
			let t73 = ld_u32(x0b.wrapping_add(256u64 as usize) as *const u8, t72, 280);
			let t74 = splat(4294967295u32);
			let t75: R<1> = R([vceqq_u32(t73[0], t74[0])]);
			let t76: R<1> = R([vandq_u32(t70[0], t75[0])]);
			{
				res = R([vbslq_u32(t76[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t76[0])]);
			}
			let t77: R<1> = R([vbicq_u32(vandq_u32(t70[0], live[0]), t2[0])]);
			if any(&t77) {
				let t78 = ix_on(t77, t71);
				let t79 = ld_u32(x0b.wrapping_add(256u64 as usize) as *const u8, t78, 280);
				i95d689acc65a2954(l, lid0, t77, x0b, x0i, t79);
			}
		}
		let t80: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `src_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca28be3e006d6f7(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t1, 208);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `sk_count`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied10bbafa3f7d27b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: i64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i55fab4fe745dd830(l, lid0, live, x1);
	let t0 = i9ef947b75eb11bf3(l, lid0, live, x1);
	(x0.wrapping_add(336usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(((x0.wrapping_add(336usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const i32).read_unaligned() as u32).wrapping_add((t0 as u32).wrapping_mul(x2 as u32)) as i32);
}

/// `k0_pass_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied166af09aa6ee4c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, x2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	res = i6874341529fc457a(l, lid0, live, x6, x9);
	return res;
}

/// `rr_sym_text`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied3c770049275e5b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i549b476427d77a98(l, lid0, splat(u32::MAX), x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48224a11c59d7f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if (((x0.wrapping_add((((x1).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x3;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ord_passes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedb8ce0982f937db(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `blk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede743ebd9b24640(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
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
	let t1 = i501d144acd223c19(l, lid0, live, t0, x1);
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

/// `docs_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb8262966b3b5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(328usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `cache_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedeb92724043aa38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `src_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee400b70c567fe29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [u8; 208] {
	let mut x4 = [0u8; 208];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	if any(&live) { core::ptr::copy(x0, (x4.as_mut_ptr() as *const u8) as *mut u8, 176); }
	if x3 {
		let t0 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(t0);
		((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned().wrapping_add(344usize));
		((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned((x2 as *const u32).read_unaligned());
		let t1: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *const *const u8).read_unaligned();
		let t2 = idb16c44b2d552bb4(l, lid0, live, t1);
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(t2);
		((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(4294967295u32);
		((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(0u32);
		res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	((x4.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x4.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut u32).write_unaligned(x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(196usize) as *mut u32).write_unaligned(x5_4);
	((x4.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut u32).write_unaligned(x5_8);
	let t3 = i3263a9b19f7c8ac8(l, lid0, live, x0, x5_0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut *const u8).write_unaligned(t3.wrapping_add(424usize));
	((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(0u32);
	x6 = x5_0;
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t4 = i4ae5160894f9d0c6(l, lid0, live, x0, x6);
		let t5 = i8b192b33d765a1b5(l, lid0, live, t4.as_ptr());
		((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(204usize) as *const u32).read_unaligned().wrapping_add((t4.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned().wrapping_sub((t4.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_add(t5)));
		x6 = (t4.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned();
		let t6 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

