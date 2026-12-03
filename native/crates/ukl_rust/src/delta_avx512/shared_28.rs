//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `fx_inputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84972b558a15952e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t1, 256);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcleq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 256);
	let t7 = splat(2u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	res = R([vorrq_u32(t4[0], t8[0])]);
	return res;
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85008ebd35a35b4c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	x37 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x38 = id0760d95519e7ff2(l, lid0, splat(u32::MAX), t0.as_ptr(), arg2);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x40 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x38);
	let t16 = ifaeaa7447b81b56f(l, lid0, splat(u32::MAX), x40);
	let t17 = i9aee94724eddf553(l, lid0, splat(u32::MAX), arg5, 2u32, t16 as u64);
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
		let mut t24 = [0u32; 32];
		let mut t25 = t23;
		while t25 != 0 {
			let j = t25.trailing_zeros() as usize;
			t25 &= t25 - 1;
			let t26 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27: u64 = t26 as usize as u64;
			t24[j] = t27 as u32;
			t24[16 + j] = (t27 >> 32) as u32;
		}
		t22 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		let t28 = i53284a6378676c6b(l, lid0, t21, t22);
		x42 = 0u32;
		loop {
			if !(x42 < 3u32) { break; }
			let t29: R<1>;
			let t30 = bits(&t21);
			let mut t31 = [0u32; 16];
			let mut t32 = t30;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x39);
				t31[j] = t33;
			}
			t29 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			let t34 = splat(3u32);
			let t35: R<1> = R([vsubq_u32(t29[0], t34[0])]);
			let t36 = splat(x42);
			let t37: R<1> = R([vaddq_u32(t35[0], t36[0])]);
			let t38 = ie607bbebe758a2a0(l, lid0, t21, x39, t37);
			let t39: R<2>;
			let t40 = bits(&t21);
			let mut t41 = [0u32; 32];
			let mut t42 = t40;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t44 = icaf357dcd0558c60(l, lid0, splat(u32::MAX), t43);
				t41[j] = vgetq_lane_u32::<0>(t44[0]);
				t41[16 + j] = vgetq_lane_u32::<0>(t44[1]);
			}
			t39 = core::mem::transmute::<[u32; 32], R<2>>(t41);
			let t45: R<1>;
			let t46 = bits(&t21);
			let t47 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let mut t48 = [0u32; 16];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t28.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t51: *const u8 = ((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t52 = ib172f6812a015a7c(l, lid0, splat(u32::MAX), t50, t51, (t47[16 + j] as u64) << 32 | t47[j] as u64);
				t48[j] = vgetq_lane_u32::<0>(t52[0]);
			}
			t45 = core::mem::transmute::<[u32; 16], R<1>>(t48);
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
			    (x37.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x42)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t55)[j]);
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
		let t64 = id11f8d3a283c7a17(l, lid0, splat(u32::MAX), t60.as_ptr(), x48);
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
			let mut t74 = [0u32; 16];
			let mut t75 = t73;
			while t75 != 0 {
				let j = t75.trailing_zeros() as usize;
				t75 &= t75 - 1;
				let t76 = i32c68c4e4680a4ca(l, lid0, t60.as_ptr(), x48.wrapping_add(j as u32));
				t74[j] = vgetq_lane_u32::<0>(t76[0]);
			}
			t72 = core::mem::transmute::<[u32; 16], R<1>>(t74);
		} else {
			t72 = id11f8d3a283c7a17(l, lid0, t68, t60.as_ptr(), x48);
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
	let t83 = i7c10261a91c95018(l, lid0, splat(u32::MAX), x46, x30, x31, shared);
	x46 = splat(t83);
	if (((x30) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 15))) {
	} else {
		let t84: R<1> = R([vceqq_u32(t18[0], t19[0])]);
		let t85: R<1> = R([vandq_u32(live[0], t84[0])]);
		{
			let t86 = bits(&t85);
			if t86 != 0 {
			    let j = 31 - t86.leading_zeros() as usize;
			    (x37.wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x46)[j]);
			}
		}
	}
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i851ce7db1728f6ce(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 208);
	let t3 = i2f2b03c3e6477bbe(l, lid0, live, x0b, x0i, t2);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = R([vsubq_u32(t9[0], t11[0])]);
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = i5778e131cb2a4e89(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t12 = i5e5a5c9e6162db6c(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t19: R<1> = R([vcltq_u32(x1[0], t18[0])]);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 208);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23: R<1> = R([vceqq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vorrq_u32(t19[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t5[0], t24[0])]);
		if any(&t25) {
			let t26: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t25[0], t26[0], (*x3)[0])]);
			let mut t27 = Z1;
			let t28: R<1> = R([vandq_u32(t25[0], (*x3)[0])]);
			let t29: R<1> = R([vbicq_u32(t25[0], (*x3)[0])]);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<1>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i802454d4e888592b(l, lid0, t28, t33);
				}
				let t40: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				let t41: R<1> = R([vsubq_u32(t40[0], x6[0])]);
				let t42: R<2>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
					let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
					let mut t46 = [0u32; 32];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[16 + j] = (t49 >> 32) as u32;
					}
					t42 = core::mem::transmute::<[u32; 32], R<2>>(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i2d573bf9f58babea(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<1> = R([t42[0]]);
				t27 = R([vbslq_u32(t28[0], t51[0], t27[0])]);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54: R<1> = R([vaddq_u32(t53[0], x1[0])]);
				t27 = R([vbslq_u32(t29[0], t54[0], t27[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t27[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			for j in 0..16 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		let t56: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t56) {
			let t57: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t57[0])]);
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i2f2b03c3e6477bbe(l, lid0, t56, x0b, x0i, t59);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			for j in 0..16 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	res
}

/// `consolidate_sketch_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i854b490f160a1b9d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let t16 = i04413c2151f27d1a(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i47e61e9a914797c8(l, lid0, t16.as_ptr(), x39, t19, x35, x30, x31, shared, shared_x28, arg5);
}

/// `parts_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8558cafff7a07375(l: &Launch, lid0: u32, x0: *const u8, mut x1: R<1>, x2: u32, x3: u32, shared: *const u8) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x5, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x19, mut x20_0, mut x20_4] = [Z1; 10];
	let [mut x13, mut x14, mut x18] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = i6b52d316c7b8e66f(l, lid0, splat(u32::MAX), x1, x2, shared);
	x1 = splat(t0);
	let t1 = splat(1u32);
	x5 = t1;
	let mut t2 = live;
	loop {
		let t3: R<1> = R([vcltq_u32(x5[0], x1[0])]);
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let mut x1_j: u32 = t6[j];
				let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let mut x5_j: u32 = t7[j];
				loop {
					if !(x5_j < x1_j) { break; }
					x5_j = x5_j.wrapping_shl(1u32 as u32);
				}
				let mut t8 = words1(x5);
				t8[j] = x5_j as u32;
				x5 = regs1(t8);
			}
			break;
		}
		let t9: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((1u32 & 31) as i32))]);
		x5 = R([vbslq_u32(t2[0], t9[0], x5[0])]);
	}
	x6 = 2u32;
	let mut t10 = live;
	loop {
		let t11 = splat(x6);
		let t12: R<1> = R([vcleq_u32(t11[0], x5[0])]);
		t10 = R([vandq_u32(t10[0], t12[0])]);
		if !any(&t10) { break; }
		let mut t13 = Z1;
		x7 = x6.wrapping_shr(1u32 as u32);
		't14: loop {
			if !(x7 > 0u32) { break; }
			let t15 = iota(x2);
			x8 = R([vbslq_u32(t10[0], t15[0], x8[0])]);
			let mut t16 = t10;
			loop {
				let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-1))]);
				let t18: R<1> = R([vcltq_u32(x8[0], t17[0])]);
				t16 = R([vandq_u32(t16[0], t18[0])]);
				if !any(&t16) { break; }
				let mut t19 = Z1;
				let t20 = splat(x7);
				let mut t21x = [0u32; 16];
				let mut t21y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
				for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_div(t21y[j] as u32).unwrap_or(0) as u32; }
				x9 = R([vld1q_u32(t21x.as_ptr().add(0))]);
				let t22 = splat(x7);
				let mut t23x = [0u32; 16];
				let mut t23y = [0u32; 16];
				for r in 0..1 { vst1q_u32(t23x.as_mut_ptr().add(16 * r), x8[r]); vst1q_u32(t23y.as_mut_ptr().add(16 * r), t22[r]); }
				for j in 0..16 { t23x[j] = (t23x[j] as u32).checked_rem(t23y[j] as u32).unwrap_or(0) as u32; }
				x10 = R([vld1q_u32(t23x.as_ptr().add(0))]);
				let t24: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t25 = splat(x6);
					let t26: R<1> = R([vmulq_u32(x9[0], t25[0])]);
					t24 = R([vaddq_u32(t26[0], x10[0])]);
				} else {
					let t27 = splat(2u32);
					let t28: R<1> = R([vmulq_u32(x9[0], t27[0])]);
					let t29 = splat(x7);
					let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
					t24 = R([vaddq_u32(t30[0], x10[0])]);
				}
				x11 = t24;
				let t31: R<1>;
				if ((x7) == ((x6).wrapping_shr((1u32) as u32))) {
					let t32 = splat(x6);
					let t33: R<1> = R([vmulq_u32(x9[0], t32[0])]);
					let t34 = splat(x6);
					let t35: R<1> = R([vaddq_u32(t33[0], t34[0])]);
					let t36: R<1> = R([vsubq_u32(t35[0], t1[0])]);
					t31 = R([vsubq_u32(t36[0], x10[0])]);
				} else {
					let t37 = splat(x7);
					t31 = R([vaddq_u32(x11[0], t37[0])]);
				}
				x12 = t31;
				let t38: R<1> = R([vcgeq_u32(x12[0], x1[0])]);
				let t39: R<1> = R([vandq_u32(t16[0], t38[0])]);
				if any(&t39) {
					t19 = R([vorrq_u32(t19[0], t39[0])]);
				}
				let t40: R<1> = R([vbicq_u32(vandq_u32(t16[0], live[0]), t19[0])]);
				if any(&t40) {
					let t41 = splat(8u32);
					let t42: R<1> = R([vmulq_u32(t41[0], x11[0])]);
					let t43 = splat(336u32);
					let t44: R<1> = R([vaddq_u32(t43[0], t42[0])]);
					let t45 = ix_on(t40, t44);
					x13 = ld_u64(x0 as *const u8, t45, 1);
					let t46: R<1> = R([vmulq_u32(t41[0], x12[0])]);
					let t47: R<1> = R([vaddq_u32(t43[0], t46[0])]);
					let t48 = ix_on(t40, t47);
					x14 = ld_u64(x0 as *const u8, t48, 1);
					let t49 = lt64s(x14, x13);
					let t50: R<1> = R([vandq_u32(t40[0], t49[0])]);
					{
						let t51: R<1> = R([vmulq_u32(t41[0], x11[0])]);
						let t52: R<1> = R([vaddq_u32(t43[0], t51[0])]);
						let t53 = words1(t52);
						stj_u64(t50, x14, |j| (x0 as *mut u8).add(t53[j] as usize * 1));
						let t54: R<1> = R([vmulq_u32(t41[0], x12[0])]);
						let t55: R<1> = R([vaddq_u32(t43[0], t54[0])]);
						let t56 = words1(t55);
						stj_u64(t50, x13, |j| (x0 as *mut u8).add(t56[j] as usize * 1));
					}
				}
				let t57: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t58 = splat(x3);
				let t59: R<1> = R([vaddq_u32(x8[0], t58[0])]);
				x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
			}
			i1524a186ede64168(l, lid0, t10);
			x7 = x7.wrapping_shr(1u32 as u32);
		}
		let t60: R<1> = R([vandq_u32(t10[0], live[0])]);
		x6 = x6.wrapping_shl(1u32 as u32);
	}
	let t61 = Z1;
	x15 = t61;
	x16 = 0u32;
	let mut t62 = live;
	loop {
		let t63 = splat(x16);
		let t64: R<1> = R([vcltq_u32(t63[0], x1[0])]);
		t62 = R([vandq_u32(t62[0], t64[0])]);
		if !any(&t62) { break; }
		x17 = x2.wrapping_add(x16);
		let t65 = iota(x17);
		let t66: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let mut t67 = Z2;
		let t68: R<1> = R([vandq_u32(t62[0], t66[0])]);
		let t69: R<1> = R([vbicq_u32(t62[0], t66[0])]);
		if any(&t68) {
			let t70: R<2>;
			if (8u32) == 8u32 && ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
				let t71 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t72 = vld2q_u32((t71 as *const u32).add(0));
				t70 = R([t72.0, t72.1]);
			} else {
				let mut t73 = Z2;
				if ((x17.wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t68) {
					let t74 = (x0 as *const u8).add((x17.wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
					let t75 = (8u32 as usize) * 1;
					t73 = ldj_u64(|j| t74.add(j * t75) as *const u8);
				} else {
					let t76: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
					let t77 = ix_on(t68, t76);
					t73 = ld_u64(x0 as *const u8, t77, 1);
				}
				t70 = t73;
			}
			t67 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t70[r], t67[r])));
		}
		{
			let t78 = splat64(0i64 as u64);
			t67 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t78[r], t67[r])));
		}
		x18 = t67;
		let t79: R<1> = R([vcltq_u32(t65[0], x1[0])]);
		let t80: R<2>;
		if (8u32) == 8u32 && ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
			let t81 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
			let t82 = vld2q_u32((t81 as *const u32).add(0));
			t80 = R([t82.0, t82.1]);
		} else {
			let mut t83 = Z2;
			if ((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)) as u64) + 15 * ((8u32) as u64) <= u32::MAX as u64 && all(&t62) {
				let t84 = (x0 as *const u8).add((x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32) as usize) * 1);
				let t85 = (8u32 as usize) * 1;
				t83 = ldj_u64(|j| t84.add(j * t85) as *const u8);
			} else {
				let t86: R<1> = R([vmlaq_u32(vdupq_n_u32(x17.wrapping_sub(1u32).wrapping_mul(8u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
				let t87 = ix_on(t62, t86);
				t83 = ld_u64(x0 as *const u8, t87, 1);
			}
			t80 = t83;
		}
		let t88 = ne64(t80, x18);
		let t89: R<1> = R([vceqq_u32(t65[0], t61[0])]);
		let t90: R<1> = R([vorrq_u32(t89[0], t88[0])]);
		x19 = R([vandq_u32(t79[0], t90[0])]);
		let mut t91 = Z1;
		let t92: R<1> = R([vandq_u32(t62[0], x19[0])]);
		let t93: R<1> = R([vbicq_u32(t62[0], x19[0])]);
		{
			t91 = R([vbslq_u32(t92[0], t1[0], t91[0])]);
		}
		{
			t91 = R([vbslq_u32(t93[0], t61[0], t91[0])]);
		}
		let t94 = id8f6ecd9da71ea73(l, lid0, t62, t91, x2, x3, shared);
		let t95 = iota(0u32);
		let t96 = ix_on(t62, t95);
		x20_0 = ld_u32((t94.as_ptr() as *const u8) as *const u8, t96, 8);
		let t97 = ix_on(t62, t95);
		x20_4 = ld_u32((t94.as_ptr() as *const u8).wrapping_add(4) as *const u8, t97, 8);
		i1524a186ede64168(l, lid0, t62);
		let t98: R<1> = R([vandq_u32(t62[0], x19[0])]);
		{
			let t99: R<1> = R([vaddq_u32(x15[0], x20_0[0])]);
			let t100 = splat(8u32);
			let t101: R<1> = R([vmulq_u32(t100[0], t99[0])]);
			let t102 = splat(336u32);
			let t103: R<1> = R([vaddq_u32(t102[0], t101[0])]);
			let t104 = words1(t103);
			stj_u64(t98, x18, |j| (x0 as *mut u8).add(t104[j] as usize * 1));
		}
		let t105: R<1> = R([vaddq_u32(x15[0], x20_4[0])]);
		x15 = R([vbslq_u32(t62[0], t105[0], x15[0])]);
		i1524a186ede64168(l, lid0, t62);
		let t106: R<1> = R([vandq_u32(t62[0], live[0])]);
		x16 = x16.wrapping_add(x3);
	}
	if (((x2) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 15))) {
	} else {
		let t107 = iota(x2);
		let t108: R<1> = R([vceqq_u32(t107[0], t61[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t110 = splat(8u32);
			let t111: R<1> = R([vmulq_u32(t110[0], x15[0])]);
			let t112 = splat(16u32);
			let t113: R<1> = R([vaddq_u32(t112[0], t111[0])]);
			let t114 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
			let t115 = bits(&t109);
			if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; (x0.wrapping_add(320usize) as *mut u64).write_unaligned((t114[j] as usize).wrapping_mul(1) as u64); }
			let t116 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
			let t117 = bits(&t109);
			if t117 != 0 { let j = 31 - t117.leading_zeros() as usize; (x0.wrapping_add(328usize) as *mut u64).write_unaligned((t116[j] as usize).wrapping_mul(1) as u64); }
		}
	}
	res = x15;
	return res;
}

/// `replaced_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85c998d50ff33861(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 352]; 16];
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
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = splat(x1);
				let t19 = splat64(x2 as usize as u64);
				let t20 = splat(x5);
				let t21 = i4edd2b09958ea7ad(l, lid0, t17, x0, t18, t19, t1, t20);
				x10 = ic4212d2e419de5ad(l, lid0, t17, t21.as_ptr() as *const u8, 0u32);
				let mut t22 = t17;
				loop {
					let t23 = splat(4294967295u32);
					let t24: R<1> = R([vcneq_u32(x10[0], t23[0])]);
					t22 = R([vandq_u32(t22[0], t24[0])]);
					if !any(&t22) { break; }
					let t25 = i8349ed6efba9d75b(l, lid0, t22, x0, x1, x10, x2, t1, x5);
					let t26: R<1> = R([vandq_u32(t22[0], t25[0])]);
					if any(&t26) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t27: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t28 = splat(x1);
								let t29 = splat(x11);
								let t30 = i1c165f4b51a4f777(l, lid0, t26, x0, t28, x10, t29);
								let t31 = bits(&t26);
								if t31.count_ones() <= 2 {
									let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
									let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t30);
									let mut t34 = t31;
									while t34 != 0 {
										let j = t34.trailing_zeros() as usize;
										t34 &= t34 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t32[j], x11, ((t33[16 + j] as u64) << 32 | t33[j] as u64) as i64);
									}
								} else {
									let t35 = splat64(x6 as usize as u64);
									let t36 = splat(x11);
									ieada0311f9031904(l, lid0, t26, t35, t27, t36, t30);
								}
								let t37 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t38: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t39 = splat64(x6 as usize as u64);
							let t40 = splat((-1i32) as u32);
							id743706302d0e091(l, lid0, t26, t39, t38, t40);
						}
						let t41 = x8;
						x8 = R([vsubq_u32(x8[0], t26[0])]);
					}
					let t42: R<1> = R([vandq_u32(t22[0], live[0])]);
					x10 = ic4212d2e419de5ad(l, lid0, t42, t21.as_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t43: R<2>;
						let t44 = bits(&live);
						if t44.count_ones() <= 2 {
							let mut t45 = [0u32; 32];
							let mut t46 = t44;
							while t46 != 0 {
								let j = t46.trailing_zeros() as usize;
								t46 &= t46 - 1;
								let t47 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t48: u64 = t47 as u64;
								t45[j] = t48 as u32;
								t45[16 + j] = (t48 >> 32) as u32;
							}
							t43 = core::mem::transmute::<[u32; 32], R<2>>(t45);
						} else {
							let t49 = splat64(x2 as usize as u64);
							let t50 = splat(x12);
							t43 = ida10d64194e4ab8c(l, lid0, live, t49, t1, t50);
						}
						let t51 = bits(&live);
						if t51.count_ones() <= 2 {
							let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let t53 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
							let mut t54 = t51;
							while t54 != 0 {
								let j = t54.trailing_zeros() as usize;
								t54 &= t54 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t52[j], x12, ((t53[16 + j] as u64) << 32 | t53[j] as u64) as i64);
							}
						} else {
							let t55 = splat64(x6 as usize as u64);
							let t56 = splat(x12);
							ieada0311f9031904(l, lid0, live, t55, x7, t56, t43);
						}
						let t57 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t58 = splat64(x6 as usize as u64);
					let t59 = splat(1i32 as u32);
					id743706302d0e091(l, lid0, live, t58, x7, t59);
				}
				let t60 = splat(1u32);
				res = R([vbslq_u32(live[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t61 = splat(x1);
				let t62 = splat64(x2 as usize as u64);
				let t63 = splat(x5);
				let t64 = i4edd2b09958ea7ad(l, lid0, live, x0, t61, t62, t1, t63);
				let t65 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
				x14 = ic4212d2e419de5ad(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t66 = live;
				loop {
					let t67 = splat(4294967295u32);
					let t68: R<1> = R([vcneq_u32(x14[0], t67[0])]);
					t66 = R([vandq_u32(t66[0], t68[0])]);
					if !any(&t66) { break; }
					let t69 = i8349ed6efba9d75b(l, lid0, t66, x0, x1, x14, x2, t1, x4);
					let t70: R<1> = R([vandq_u32(t66[0], t69[0])]);
					{
						let t71 = Z1;
						res = R([vbslq_u32(t70[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t72: R<1> = R([vandq_u32(t66[0], live[0])]);
					x14 = ic4212d2e419de5ad(l, lid0, t72, x13.as_mut_ptr() as *const u8, 0u32);
					t66 = R([vandq_u32(t66[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t73 = splat(x1);
						let t74 = splat64(x2 as usize as u64);
						let t75 = splat(x5);
						let t76 = i4edd2b09958ea7ad(l, lid0, live, x0, t73, t74, t1, t75);
						let t77 = core::mem::transmute::<R<1>, [u32; 16]>(live);
						for j in 0..16 { if t77[j] != 0 { core::ptr::copy(((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
						x16 = ic4212d2e419de5ad(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t78 = live;
						loop {
							let t79 = splat(4294967295u32);
							let t80: R<1> = R([vcneq_u32(x16[0], t79[0])]);
							t78 = R([vandq_u32(t78[0], t80[0])]);
							if !any(&t78) { break; }
							let t81 = i8349ed6efba9d75b(l, lid0, t78, x0, x1, x16, x2, t1, x5);
							let t82: R<1> = R([vandq_u32(t78[0], t81[0])]);
							if any(&t82) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t83: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t84 = splat(x1);
										let t85 = splat(x17);
										let t86 = i1c165f4b51a4f777(l, lid0, t82, x0, t84, x16, t85);
										let t87 = bits(&t82);
										if t87.count_ones() <= 2 {
											let t88 = core::mem::transmute::<R<1>, [u32; 16]>(t83);
											let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t86);
											let mut t90 = t87;
											while t90 != 0 {
												let j = t90.trailing_zeros() as usize;
												t90 &= t90 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t88[j], x17, ((t89[16 + j] as u64) << 32 | t89[j] as u64) as i64);
											}
										} else {
											let t91 = splat64(x6 as usize as u64);
											let t92 = splat(x17);
											ieada0311f9031904(l, lid0, t82, t91, t83, t92, t86);
										}
										let t93 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t94: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t95 = splat64(x6 as usize as u64);
									let t96 = splat((-1i32) as u32);
									id743706302d0e091(l, lid0, t82, t95, t94, t96);
								}
								let t97 = x15;
								x15 = R([vsubq_u32(x15[0], t82[0])]);
							}
							let t98: R<1> = R([vandq_u32(t78[0], live[0])]);
							x16 = ic4212d2e419de5ad(l, lid0, t98, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t99: R<1>;
						let t100 = bits(&live);
						if t100.count_ones() <= 2 {
							let mut t101 = [0u32; 16];
							let mut t102 = t100;
							while t102 != 0 {
								let j = t102.trailing_zeros() as usize;
								t102 &= t102 - 1;
								let t103 = ia61882040312d92d(l, lid0, splat(u32::MAX), x0, x1);
								t101[j] = t103;
							}
							t99 = core::mem::transmute::<[u32; 16], R<1>>(t101);
						} else {
							let t104 = ia61882040312d92d(l, lid0, live, x0, x1);
							t99 = splat(t104);
						}
						x19 = t99;
						loop {
							let t105 = splat(x18);
							let t106: R<1> = R([vcltq_u32(t105[0], x19[0])]);
							let t107: R<1> = R([vandq_u32(t106[0], live[0])]);
							if !any(&t107) { break; }
							let t108 = i0bca76fc1f5b149a(l, lid0, live, x0, x1, x18);
							let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
							if any(&t109) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t110: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t111 = i7e6f9aeedd67cef9(l, lid0, t109, x0, x1, x18, x20);
										let t112 = bits(&t109);
										if t112.count_ones() <= 2 {
											let t113 = core::mem::transmute::<R<1>, [u32; 16]>(t110);
											let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t111);
											let mut t115 = t112;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t113[j], x20, ((t114[16 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat64(x6 as usize as u64);
											let t117 = splat(x20);
											ieada0311f9031904(l, lid0, t109, t116, t110, t117, t111);
										}
										let t118 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t119: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t120 = splat64(x6 as usize as u64);
									let t121 = splat((-1i32) as u32);
									id743706302d0e091(l, lid0, t109, t120, t119, t121);
								}
								let t122 = x15;
								x15 = R([vsubq_u32(x15[0], t109[0])]);
							}
							let t123 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t124: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t125: R<2>;
							let t126 = bits(&live);
							if t126.count_ones() <= 2 {
								let mut t127 = [0u32; 32];
								let mut t128 = t126;
								while t128 != 0 {
									let j = t128.trailing_zeros() as usize;
									t128 &= t128 - 1;
									let t129 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t130: u64 = t129 as u64;
									t127[j] = t130 as u32;
									t127[16 + j] = (t130 >> 32) as u32;
								}
								t125 = core::mem::transmute::<[u32; 32], R<2>>(t127);
							} else {
								let t131 = splat64(x2 as usize as u64);
								let t132 = splat(x21);
								t125 = ida10d64194e4ab8c(l, lid0, live, t131, t1, t132);
							}
							let t133 = bits(&live);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<1>, [u32; 16]>(t124);
								let t135 = core::mem::transmute::<R<2>, [u32; 32]>(t125);
								let mut t136 = t133;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t134[j], x21, ((t135[16 + j] as u64) << 32 | t135[j] as u64) as i64);
								}
							} else {
								let t137 = splat64(x6 as usize as u64);
								let t138 = splat(x21);
								ieada0311f9031904(l, lid0, live, t137, t124, t138, t125);
							}
							let t139 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t140: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t141 = splat64(x6 as usize as u64);
						let t142 = splat(1i32 as u32);
						id743706302d0e091(l, lid0, live, t141, t140, t142);
					}
					let t143 = splat(1u32);
					let t144: R<1> = R([vaddq_u32(x15[0], t143[0])]);
					res = R([vbslq_u32(live[0], t144[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `delta_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cf2430551f83ad(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t6 = [0u32; 32];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(472)), t5[j]);
				let t9: u64 = t8 as usize as u64;
				t6[j] = t9 as u32;
				t6[16 + j] = (t9 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 32], R<2>>(t6);
		} else {
			t3 = idab979f5ca3f61f0(l, lid0, t0, x0b, x0i, x3);
		}
		x4 = t3;
		let t10 = addrs_w(x4, t0);
		let t11: R<1>;
		let t12 = bits(&t0);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
			let mut t14 = [0u32; 16];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t11 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t17: R<1> = R([vmvnq_u32(t11[0])]);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		if any(&t18) {
			let t19: R<1>;
			let t20 = bits(&t18);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t22 = [0u32; 16];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t21[16 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 16], R<1>>(t22);
			} else {
				t19 = i4bc8ee0a7dc30743(l, lid0, t18, x4);
			}
			let t25: R<1> = R([vaddq_u32(x2[0], t19[0])]);
			res = R([vbslq_u32(t18[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t26: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t26) {
			let t27: R<1>;
			let t28 = bits(&t26);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t30 = [0u32; 16];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[16 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
					t30[j] = t32;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t30);
			} else {
				t27 = ifffd04008e69d207(l, lid0, t26, x4);
			}
			let t33: R<1> = R([vaddq_u32(x2[0], t27[0])]);
			x2 = R([vbslq_u32(t26[0], t33[0], x2[0])]);
			let t34: R<1>;
			let t35 = bits(&t26);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				t34 = i096028717b329210(l, lid0, t26, x4);
			}
			x3 = t34;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_encsum_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8614cdeb8da9b370(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i9c84a482678b7404(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = i01dafae6215df449(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, t20.as_ptr() as *const u8, 0u32);
		i21ec4b5c4e59ce1e(l, lid0, live, t21.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `consolidate_stats_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8636915526cce41d(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let t16 = i7fb54eae4240f8ad(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t17, t19);
	x39 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t22 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t23 = i9c84a482678b7404(l, lid0, splat(u32::MAX), t21, t16.as_ptr() as *const u8, 0u32, t22);
	let t24 = i76d4fae68de8f749(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32, x39);
	if1a0e3be0b745bcd(l, lid0, x39, t23.as_ptr() as *const u8, 0u32, t24.as_ptr() as *const u8, 0u32, x35, x30, x31, shared_x28);
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8689cad812e84c5c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(192usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = ida10d64194e4ab8c(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = iea65ceafbb64c6d6(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t3) {
		let t5 = splat(a1);
		let t6 = ib7253f7c4976a7c7(l, lid0, t3, x0, t5, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t6[r], t2[r])));
	}
	if any(&t4) {
		let t7 = i6f65989250b28feb(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `delta_sort_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i869658fcd4733343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(x1.wrapping_add(4u32) as u64);
	let t1 = lda_u32(t0, live);
	let t2 = Z1;
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R([vbslq_u32(t5[0], x3[0], t4[0])]);
	}
	{
		t4 = R([vbslq_u32(t6[0], x2[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `consolidate_sort_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86f44e05e5e50be7(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x34_16 = Z1;
	let mut x34_0 = Z2;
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
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t14);
		let t22 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t21, 208);
		let t23 = i642df3e7497744d1(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t22, x32);
		let t24 = splat(4u32);
		let t25: R<1> = R([vmulq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vaddq_u32(x34_16[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = x34_0 + cat_w(t27, Z1);
		sta_u32(t28, live, t1);
	}
}

/// `delta_key_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87318ad3e22927be(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).wrapping_mul(11400714819323198485u64).wrapping_shr(32u64 as u32) as u32) & x1;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i87cf572f39f39ab4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = iede743ebd9b24640(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(t1);
	let t2 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t4 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t5 = bits(&t3);
		if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t4[16 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); }
		let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t7 = bits(&t3);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t9 = bits(&t3);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10: R<1>;
		let t11 = bits(&t3);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t10 = i096028717b329210(l, lid0, t3, x2);
		}
		let t16 = bits(&t3);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
		}
		let t17: R<1>;
		let t18 = bits(&t3);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i6561659770e00fcd(l, lid0, splat(u32::MAX), x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t19[j] = t21;
			}
			t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			let t22 = i6561659770e00fcd(l, lid0, t3, x0, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t17 = splat(t22);
		}
		let t23 = bits(&t3);
		if t23 != 0 {
		    let j = 31 - t23.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t17)[j]);
		}
		let t24: R<1>;
		let t25 = bits(&t3);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t27 = [0u32; 16];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t26[16 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8);
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			t24 = ifffd04008e69d207(l, lid0, t3, x2);
		}
		let t30 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t31: R<1> = R([vaddq_u32(t30[0], t24[0])]);
		let t32 = bits(&t3);
		if t32 != 0 {
		    let j = 31 - t32.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t31)[j]);
		}
		let t33 = x2 + splat64(344u64);
		let t34: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t35 = ldj_u32(|j| (t34[j] as *const u8) as *const u8);
		let t36 = bits(&t3);
		if t36 != 0 {
		    let j = 31 - t36.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t35)[j]);
		}
		let t37 = x2 + splat64(348u64);
		let t38: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
		let t40 = bits(&t3);
		if t40 != 0 {
		    let j = 31 - t40.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t39)[j]);
		}
		let t41 = x2 + splat64(344u64);
		let t42: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t43 = t41 + splat64(48u64);
		let t44: [usize; 16] = core::array::from_fn(|j| t42[j].wrapping_add(48u64 as u64 as usize));
		let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t43);
		let t46 = bits(&t3);
		if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t45[16 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t3) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t3);
		for j in 0..16 { if t47[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t48 = x2 + splat64(336u64);
		let t49: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t50 = ldj_u64(|j| (t49[j] as *const u8) as *const u8);
		let t51 = x2 + t50;
		let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t51);
		let t53 = bits(&live);
		if t53 != 0 { let j = 31 - t53.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t52[16 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8); }
		let t54 = x2 + splat64(344u64);
		let t55: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t56 = ldj_u64(|j| (t55[j] as *const u8) as *const u8);
		let t57 = x2 + t56;
		let t58 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
		let t59 = bits(&live);
		if t59 != 0 { let j = 31 - t59.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t58[16 + j] as u64) << 32 | t58[j] as u64) as u64 as usize as *const u8); }
		let t60 = x2 + splat64(352u64);
		let t61: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t62 = ldj_u64(|j| (t61[j] as *const u8) as *const u8);
		let t63 = x2 + t62;
		let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
		let t65 = bits(&live);
		if t65 != 0 { let j = 31 - t65.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t64[16 + j] as u64) << 32 | t64[j] as u64) as u64 as usize as *const u8); }
		let t66: R<1>;
		let t67 = bits(&live);
		if t67.count_ones() <= 2 {
			let mut t68 = [0u32; 16];
			let mut t69 = t67;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t68[j] = t70;
			}
			t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
		} else {
			let t71 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t66 = splat(t71);
		}
		let t72 = bits(&live);
		if t72 != 0 {
		    let j = 31 - t72.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t66)[j]);
		}
		let t73 = x2 + splat64(444u64);
		let t74: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
		let t76 = bits(&live);
		if t76 != 0 {
		    let j = 31 - t76.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t75)[j]);
		}
		let mut t77 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t78 = x2 + splat64(392u64);
			let t79: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t80 = ldj_u64(|j| (t79[j] as *const u8) as *const u8);
			t77 = ne64(t80, splat64(0u64));
		}
		let mut t81 = Z2;
		let t82: R<1> = R([vandq_u32(live[0], t77[0])]);
		let t83: R<1> = R([vbicq_u32(live[0], t77[0])]);
		{
			let t84 = x2 + splat64(392u64);
			let t85: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t86 = ldj_u64(|j| (t85[j] as *const u8) as *const u8);
			let t87 = x2 + t86;
			t81 = R(core::array::from_fn(|r| vbslq_u32(t82[0], t87[r], t81[r])));
		}
		{
			let t88 = splat64(0u64);
			t81 = R(core::array::from_fn(|r| vbslq_u32(t83[0], t88[r], t81[r])));
		}
		let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t81);
		let t90 = bits(&live);
		if t90 != 0 { let j = 31 - t90.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t89[16 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8); }
		let t91: R<1>;
		let t92 = bits(&live);
		if t92.count_ones() <= 2 {
			let t93 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
			let mut t94 = [0u32; 16];
			let mut t95 = t92;
			while t95 != 0 {
				let j = t95.trailing_zeros() as usize;
				t95 &= t95 - 1;
				let t96 = i5d1a84841b8001f0(l, lid0, splat(u32::MAX), ((t93[16 + j] as u64) << 32 | t93[j] as u64) as usize as *const u8);
				t94[j] = t96;
			}
			t91 = core::mem::transmute::<[u32; 16], R<1>>(t94);
		} else {
			t91 = i4bc8ee0a7dc30743(l, lid0, live, x2);
		}
		let t97 = bits(&live);
		if t97 != 0 {
		    let j = 31 - t97.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t91)[j]);
		}
		let t98: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t98 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t98 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t98); }
		let t99 = x2 + splat64(432u64);
		let t100: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t101 = ldj_u32(|j| (t100[j] as *const u8) as *const u8);
		let t102 = bits(&live);
		if t102 != 0 {
		    let j = 31 - t102.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t101)[j]);
		}
		let t103 = x2 + splat64(436u64);
		let t104: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t105 = ldj_u32(|j| (t104[j] as *const u8) as *const u8);
		let t106 = bits(&live);
		if t106 != 0 {
		    let j = 31 - t106.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t105)[j]);
		}
		let t107 = x2 + splat64(432u64);
		let t108: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t109 = t107 + splat64(48u64);
		let t110: [usize; 16] = core::array::from_fn(|j| t108[j].wrapping_add(48u64 as u64 as usize));
		let t111 = core::mem::transmute::<R<2>, [u32; 32]>(t109);
		let t112 = bits(&live);
		if t112 != 0 { let j = 31 - t112.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t111[16 + j] as u64) << 32 | t111[j] as u64) as u64 as usize as *const u8); }
		let t113 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t113[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_index_for`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i882a268fddb8d7ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i884d3bc3a82c4977(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<1> {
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
		let t3 = i964b9c0816f26332(l, lid0, t0, x0, x3);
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

/// `phase_encplan`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8874efe53d5061c8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x28 = [0u8; 12];
	let mut x29 = [0u8; 12];
	let mut x36 = [0u8; 64];
	let mut x37 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x9, mut x26, mut x31, mut x35] = [Z1; 4];
	let [mut x30, mut x33, mut x24_0, mut x24_8] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(184usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(240usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(240usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = i5bbb94840f076e1b(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			let t1 = i99c9e386671eeeeb(l, lid0, live, x0.wrapping_add(240usize), x4, x5);
			i48b3af9a4538dede(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 16];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				let t11 = idbd574e8f70b9cd0(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(240usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = R([vandq_u32(t12[0], t13[0])]);
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15: R<1> = R([vaddq_u32(x9[0], t14[0])]);
				let t16: R<1>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 16];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
				} else {
					let t21 = ie943971df8d11813(l, lid0, t12, x0.wrapping_add(240usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = ia90367d3ff682fa3(l, lid0, t12, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z1;
				let t24 = i481585557fd22d36(l, lid0, t12, x1, x0.wrapping_add(240usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25: R<1> = R([vmvnq_u32(t24[0])]);
				let t26: R<1> = R([vandq_u32(t12[0], t25[0])]);
				{
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t27: R<1> = R([vandq_u32(t12[0], live[0])]);
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = R([vandq_u32(t12[0], live[0])]);
			}
			let t29: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = idbd574e8f70b9cd0(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = R([vandq_u32(t31[0], t32[0])]);
			if !any(&t31) { break; }
			let mut t33 = Z1;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(240usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<1>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 16];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
				} else {
					let t39 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = ib58a6508ce371302(l, lid0, t31, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<1>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 16];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = core::mem::transmute::<[u32; 16], R<1>>(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ie943971df8d11813(l, lid0, t31, x0.wrapping_add(240usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50: R<1> = R([vaddq_u32(t41[0], t49[0])]);
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i8be4a6c8af5a3be8(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58: R<1> = R([vceqq_u32(t56[0], t57[0])]);
				let mut t59 = Z1;
				let t60: R<1> = R([vandq_u32(t31[0], t58[0])]);
				let t61: R<1> = R([vbicq_u32(t31[0], t58[0])]);
				{
					let t62 = splat(2u32);
					t59 = R([vbslq_u32(t60[0], t62[0], t59[0])]);
				}
				{
					let t63 = Z1;
					t59 = R([vbslq_u32(t61[0], t63[0], t59[0])]);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66: R<1> = R([vceqq_u32(t65[0], t57[0])]);
				let mut t67 = Z1;
				let t68: R<1> = R([vandq_u32(t31[0], t66[0])]);
				let t69: R<1> = R([vbicq_u32(t31[0], t66[0])]);
				{
					let t70 = splat(x15);
					t67 = R([vbslq_u32(t68[0], t70[0], t67[0])]);
				}
				{
					let t71 = Z1;
					t67 = R([vbslq_u32(t69[0], t71[0], t67[0])]);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = i675a4efba338736e(l, lid0, t31, x1, x0.wrapping_add(240usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74: R<1> = R([vmvnq_u32(t73[0])]);
				let t75: R<1> = R([vandq_u32(t31[0], t74[0])]);
				{
					live = R([vbicq_u32(live[0], t75[0])]);
				}
				let t76: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
				if any(&t76) {
					t33 = R([vorrq_u32(t33[0], t76[0])]);
				}
			}
			let t77: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t33[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					let t83 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<1>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 16];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
				} else {
					let t90 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = ib58a6508ce371302(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t92[r], x24_0[r])));
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t93[r], x24_8[r])));
				x25 = (x0.wrapping_add(240usize).wrapping_add(64usize) as *const u32).read_unaligned();
				let t94: R<1>;
				let t95 = bits(&t77);
				if t95.count_ones() <= 2 {
					let mut t96 = [0u32; 16];
					let mut t97 = t95;
					while t97 != 0 {
						let j = t97.trailing_zeros() as usize;
						t97 &= t97 - 1;
						let t98 = i59c15114f03ac938(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t96[j] = t98;
					}
					t94 = core::mem::transmute::<[u32; 16], R<1>>(t96);
				} else {
					let t99 = i59c15114f03ac938(l, lid0, t77, x3, (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
					t94 = splat(t99);
				}
				x26 = t94;
				let mut t100 = splat(if x25 > 16u32 { u32::MAX } else { 0 });
				if (((x25) > (16u32))) {
					t100 = ge64s(x24_8, x24_0);
				}
				let t101 = x24_8 - x24_0;
				let t102 = ge64(t101, splat64(1u64.wrapping_shl(18u64 as u32)));
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let t104: R<1> = R([vandq_u32(t103[0], t77[0])]);
				if any(&t104) {
					x27 = 3u32;
					if any(&t77) { core::ptr::write_bytes((x28.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x28.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { core::ptr::write_bytes((x29.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(3u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(4u32); }
					if any(&t77) { ((x29.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(6u32); }
					let t105: R<1>;
					let t106 = bits(&t77);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 16];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t107[j] = t109;
						}
						t105 = core::mem::transmute::<[u32; 16], R<1>>(t107);
					} else {
						let t110 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t105 = splat(t110);
					}
					let t111 = i25c9c020d676ca3c(l, lid0, t77, x0, x13, 0u32, x25, t105);
					let t112 = i5bcde9d91a39d916(l, lid0, t77, t111.as_ptr(), 4294967295u32);
					let t113 = i6a3b36628f030456(l, lid0, t77, t112.as_ptr());
					let t114: R<2>;
					let t115 = bits(&t77);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 32];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i49a101448e8aa1ce(l, lid0, splat(u32::MAX), t113.as_ptr());
							let t119: u64 = t118;
							t116[j] = t119 as u32;
							t116[16 + j] = (t119 >> 32) as u32;
						}
						t114 = core::mem::transmute::<[u32; 32], R<2>>(t116);
					} else {
						let t120 = i49a101448e8aa1ce(l, lid0, t77, t113.as_ptr());
						t114 = splat64(t120);
					}
					let t121 = t114 + splat64(128u64);
					x30 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t121[r], x30[r])));
					let t122 = Z1;
					let t123: R<1> = R([vcneq_u32(x26[0], t122[0])]);
					let t124: R<1> = R([vandq_u32(t77[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126: R<1>;
						let t127 = bits(&t124);
						if t127.count_ones() <= 2 {
							let mut t128 = [0u32; 16];
							let mut t129 = t127;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = ide7045beae85fe5d(l, lid0, splat(u32::MAX), x0, x13, x25);
								t128[j] = vgetq_lane_u32::<0>(t130[0]);
							}
							t126 = core::mem::transmute::<[u32; 16], R<1>>(t128);
						} else {
							t126 = ide7045beae85fe5d(l, lid0, t124, x0, x13, x25);
						}
						t125 = R([vbslq_u32(t124[0], t126[0], t125[0])]);
					}
					x31 = t125;
					x32 = 0u32;
					't131: loop {
						if !(x32 < 3u32) { break; }
						't132: {
							let t133: R<1> = R([vceqq_u32(x26[0], t122[0])]);
							let t134: R<1> = R([vandq_u32(vdupq_n_u32(if x32 > 0u32 { u32::MAX } else { 0 }), t133[0])]);
							let t135 = splat(2u32);
							let t136: R<1> = R([vcneq_u32(x26[0], t135[0])]);
							let t137: R<1> = R([vandq_u32(vdupq_n_u32(if x32 == 1u32 { u32::MAX } else { 0 }), t136[0])]);
							let t138: R<1> = R([vandq_u32(t137[0], x31[0])]);
							let t139: R<1> = R([vorrq_u32(t134[0], t138[0])]);
							let t140: R<1> = R([vandq_u32(t139[0], t77[0])]);
							if any(&t140) {
								break 't132;
							}
							let t141 = splat64(0u64);
							x33 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t141[r], x33[r])));
							x34 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							loop {
								if !(x34 < ((x29.as_mut_ptr() as *const u8).wrapping_add((x32 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
								let t142: R<1>;
								let t143 = bits(&t77);
								if t143.count_ones() <= 2 {
									let mut t144 = [0u32; 16];
									let mut t145 = t143;
									while t145 != 0 {
										let j = t145.trailing_zeros() as usize;
										t145 &= t145 - 1;
										let t146 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, x34);
										t144[j] = t146;
									}
									t142 = core::mem::transmute::<[u32; 16], R<1>>(t144);
								} else {
									let t147 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, x34);
									t142 = splat(t147);
								}
								let t148 = i25c9c020d676ca3c(l, lid0, t77, x0, x13, x34, x25, t142);
								let t149 = i5bcde9d91a39d916(l, lid0, t77, t148.as_ptr(), 4294967295u32);
								let t150 = i6a3b36628f030456(l, lid0, t77, t149.as_ptr());
								let t151: R<2>;
								let t152 = bits(&t77);
								if t152.count_ones() <= 2 {
									let mut t153 = [0u32; 32];
									let mut t154 = t152;
									while t154 != 0 {
										let j = t154.trailing_zeros() as usize;
										t154 &= t154 - 1;
										let t155 = i49a101448e8aa1ce(l, lid0, splat(u32::MAX), t150.as_ptr());
										let t156: u64 = t155;
										t153[j] = t156 as u32;
										t153[16 + j] = (t156 >> 32) as u32;
									}
									t151 = core::mem::transmute::<[u32; 32], R<2>>(t153);
								} else {
									let t157 = i49a101448e8aa1ce(l, lid0, t77, t150.as_ptr());
									t151 = splat64(t157);
								}
								let t158 = t151 + splat64(128u64);
								let t159 = x33 + t158;
								x33 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t159[r], x33[r])));
								let t160 = x34;
								x34 = x34.wrapping_add(1u32);
							}
							let t161 = lt64(x33, x30);
							let t162: R<1> = R([vandq_u32(t161[0], t77[0])]);
							if any(&t162) {
								x30 = R(core::array::from_fn(|r| vbslq_u32(t77[0], x33[r], x30[r])));
								x27 = x32;
							}
						}
						let t163 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					let t164: R<1>;
					let t165 = bits(&t77);
					if t165.count_ones() <= 2 {
						let mut t166 = [0u32; 16];
						let mut t167 = t165;
						while t167 != 0 {
							let j = t167.trailing_zeros() as usize;
							t167 &= t167 - 1;
							let t168 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, 0u32);
							t166[j] = t168;
						}
						t164 = core::mem::transmute::<[u32; 16], R<1>>(t166);
					} else {
						let t169 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, 0u32);
						t164 = splat(t169);
					}
					let t170 = splat(88u32);
					let t171: R<1> = R([vaddq_u32(t164[0], t170[0])]);
					let t172 = ix_on(t77, t171);
					let t173 = ld_u32((x0.wrapping_add(240usize) as *const *const u8).read_unaligned() as *const u8, t172, 1);
					x35 = R([vcneq_u32(t173[0], t122[0])]);
					let t174 = splat(2u32);
					let t175: R<1> = R([vcneq_u32(x26[0], t174[0])]);
					let t176: R<1> = R([vandq_u32(vdupq_n_u32(if x27 == 1u32 { u32::MAX } else { 0 }), t175[0])]);
					let t177: R<1> = R([vandq_u32(t176[0], x35[0])]);
					let t178: R<1> = R([vmvnq_u32(t177[0])]);
					let t179: R<1> = R([vandq_u32(vdupq_n_u32(if x27 < 3u32 { u32::MAX } else { 0 }), t178[0])]);
					let t180: R<1> = R([vandq_u32(t179[0], t77[0])]);
					if any(&t180) {
						let t181: R<1>;
						let t182 = bits(&t77);
						if t182.count_ones() <= 2 {
							let mut t183 = [0u32; 16];
							let mut t184 = t182;
							while t184 != 0 {
								let j = t184.trailing_zeros() as usize;
								t184 &= t184 - 1;
								let t185: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t186 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t185);
								t183[j] = t186;
							}
							t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
						} else {
							let t187: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t188 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t187);
							t181 = splat(t188);
						}
						let t189 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t181);
						if any(&t77) { core::ptr::copy(t189.as_ptr(), (x36.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t190: *const u8;
						if ((x27) == (1u32)) {
							t190 = x36.as_mut_ptr() as *const u8;
						} else {
							let t191: R<1>;
							let t192 = bits(&t77);
							if t192.count_ones() <= 2 {
								let mut t193 = [0u32; 16];
								let mut t194 = t192;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t196 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t195);
									t193[j] = t196;
								}
								t191 = core::mem::transmute::<[u32; 16], R<1>>(t193);
							} else {
								let t197: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t198 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t197);
								t191 = splat(t198);
							}
							let t199 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t191);
							t190 = t199.as_ptr();
						}
						let t200: *const u8;
						if ((x27) == (1u32)) {
							t200 = x36.as_mut_ptr() as *const u8;
						} else {
							let t201: R<1>;
							let t202 = bits(&t77);
							if t202.count_ones() <= 2 {
								let mut t203 = [0u32; 16];
								let mut t204 = t202;
								while t204 != 0 {
									let j = t204.trailing_zeros() as usize;
									t204 &= t204 - 1;
									let t205: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
									let t206 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x13, 0u32, t205);
									t203[j] = t206;
								}
								t201 = core::mem::transmute::<[u32; 16], R<1>>(t203);
							} else {
								let t207: u32 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
								let t208 = ie943971df8d11813(l, lid0, t77, x0.wrapping_add(240usize), x13, 0u32, t207);
								t201 = splat(t208);
							}
							let t209 = ia90367d3ff682fa3(l, lid0, t77, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t201);
							t200 = t209.as_ptr();
						}
						if any(&t77) { core::ptr::copy(t200, (x37.as_mut_ptr() as *const u8) as *mut u8, 64); }
						let t210: R<2>;
						let t211 = bits(&t77);
						if t211.count_ones() <= 2 {
							let mut t212 = [0u32; 32];
							let mut t213 = t211;
							while t213 != 0 {
								let j = t213.trailing_zeros() as usize;
								t213 &= t213 - 1;
								let t214 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
								let t215: u64 = t214;
								t212[j] = t215 as u32;
								t212[16 + j] = (t215 >> 32) as u32;
							}
							t210 = core::mem::transmute::<[u32; 32], R<2>>(t212);
						} else {
							let t216 = ie9c6e8adeb442da2(l, lid0, t77, x36.as_mut_ptr() as *const u8, x37.as_mut_ptr() as *const u8, x27 != 1u32);
							t210 = splat64(t216);
						}
						let t217: R<2>;
						let t218 = bits(&t77);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 32];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = ie9c6e8adeb442da2(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
								let t222: u64 = t221;
								t219[j] = t222 as u32;
								t219[16 + j] = (t222 >> 32) as u32;
							}
							t217 = core::mem::transmute::<[u32; 32], R<2>>(t219);
						} else {
							let t223 = ie9c6e8adeb442da2(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							t217 = splat64(t223);
						}
						let t224 = lt64(t210, t217);
						let t225: R<1> = R([vandq_u32(t224[0], t77[0])]);
						if any(&t225) {
							if any(&t77) { core::ptr::copy(x36.as_mut_ptr() as *const u8, (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(x37.as_mut_ptr() as *const u8, (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							let t226: u32;
							if ((x27) == (1u32)) {
								t226 = 0u32;
							} else {
								t226 = 18u32;
							}
							x20 = t226;
							let t227: u32;
							if ((x27) == (0u32)) {
								t227 = 0u32;
							} else {
								t227 = 1u32;
							}
							x21 = t227;
							x22 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t228: u32;
							if ((x27) == (1u32)) {
								t228 = 0u32;
							} else {
								t228 = ((x28.as_mut_ptr() as *const u8).wrapping_add((x27 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32);
							}
							x23 = t228;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t229 = i5f131b60de2222c0(l, lid0, t77, x1, x0.wrapping_add(240usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t230: R<1> = R([vmvnq_u32(t229[0])]);
				let t231: R<1> = R([vandq_u32(t77[0], t230[0])]);
				{
					live = R([vbicq_u32(live[0], t231[0])]);
				}
				let t232: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t33[0])]);
				if any(&t232) {
					let mut t233 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t234 = i5f131b60de2222c0(l, lid0, t232, x1, x0.wrapping_add(240usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t233 = R([vmvnq_u32(t234[0])]);
					}
					let t235: R<1> = R([vandq_u32(t232[0], t233[0])]);
					{
						live = R([vbicq_u32(live[0], t235[0])]);
					}
				}
			}
			let t236: R<1> = R([vandq_u32(t31[0], live[0])]);
			let t237 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			x38 = 0u32;
			let mut t238 = live;
			loop {
				let t239 = splat(if x38 < (x0.wrapping_add(240usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t238 = R([vandq_u32(t238[0], t239[0])]);
				if !any(&t238) { break; }
				x39 = x12.wrapping_add(x38.wrapping_mul(200u32));
				let t240: R<1>;
				let t241 = bits(&t238);
				if t241.count_ones() <= 2 {
					let mut t242 = [0u32; 16];
					let mut t243 = t241;
					while t243 != 0 {
						let j = t243.trailing_zeros() as usize;
						t243 &= t243 - 1;
						let t244 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 0u32);
						t242[j] = t244;
					}
					t240 = core::mem::transmute::<[u32; 16], R<1>>(t242);
				} else {
					let t245 = i99c9e386671eeeeb(l, lid0, t238, x0.wrapping_add(240usize), x38, 0u32);
					t240 = splat(t245);
				}
				let t246 = ia90367d3ff682fa3(l, lid0, t238, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t240);
				let t247 = i5f131b60de2222c0(l, lid0, t238, x1, x0.wrapping_add(240usize), x39.wrapping_add(8u32), t246.as_ptr(), 1u32, x38, 0u32, 0u32, arg5);
				let t248: R<1> = R([vmvnq_u32(t247[0])]);
				let t249: R<1> = R([vandq_u32(t238[0], t248[0])]);
				{
					live = R([vbicq_u32(live[0], t249[0])]);
				}
				let t250: R<1> = R([vandq_u32(t238[0], live[0])]);
				if any(&t250) {
					let t251: R<1>;
					let t252 = bits(&t250);
					if t252.count_ones() <= 2 {
						let mut t253 = [0u32; 16];
						let mut t254 = t252;
						while t254 != 0 {
							let j = t254.trailing_zeros() as usize;
							t254 &= t254 - 1;
							let t255 = i99c9e386671eeeeb(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), x38, 1u32);
							t253[j] = t255;
						}
						t251 = core::mem::transmute::<[u32; 16], R<1>>(t253);
					} else {
						let t256 = i99c9e386671eeeeb(l, lid0, t250, x0.wrapping_add(240usize), x38, 1u32);
						t251 = splat(t256);
					}
					let t257 = ia90367d3ff682fa3(l, lid0, t250, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t251);
					let t258 = i5f131b60de2222c0(l, lid0, t250, x1, x0.wrapping_add(240usize), x39.wrapping_add(72u32), t257.as_ptr(), 1u32, x38, 1u32, 0u32, arg5);
					let t259: R<1> = R([vmvnq_u32(t258[0])]);
					let t260: R<1> = R([vandq_u32(t250[0], t259[0])]);
					{
						live = R([vbicq_u32(live[0], t260[0])]);
					}
					let t261: R<1> = R([vandq_u32(t250[0], live[0])]);
					if any(&t261) {
						let t262: R<1>;
						let t263 = bits(&t261);
						if t263.count_ones() <= 2 {
							let mut t264 = [0u32; 16];
							let mut t265 = t263;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
								let t267 = ie943971df8d11813(l, lid0, splat(u32::MAX), x0.wrapping_add(240usize), t266, 0u32, 0u32);
								t264[j] = t267;
							}
							t262 = core::mem::transmute::<[u32; 16], R<1>>(t264);
						} else {
							let t268: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
							let t269 = ie943971df8d11813(l, lid0, t261, x0.wrapping_add(240usize), t268, 0u32, 0u32);
							t262 = splat(t269);
						}
						let t270 = ia90367d3ff682fa3(l, lid0, t261, (x0.wrapping_add(240usize) as *const *const u8).read_unaligned(), t262);
						let t271: u32 = (x0.wrapping_add(240usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(240usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x38);
						let t272 = i5f131b60de2222c0(l, lid0, t261, x1, x0.wrapping_add(240usize), x39.wrapping_add(136u32), t270.as_ptr(), 0u32, t271, 0u32, 0u32, arg5);
						let t273: R<1> = R([vmvnq_u32(t272[0])]);
						let t274: R<1> = R([vandq_u32(t261[0], t273[0])]);
						{
							live = R([vbicq_u32(live[0], t274[0])]);
						}
					}
				}
				let t275: R<1> = R([vandq_u32(t238[0], live[0])]);
				let t276 = x38;
				x38 = x38.wrapping_add(1u32);
				t238 = R([vandq_u32(t238[0], live[0])]);
			}
		}
	}
}

/// `ic_mask`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i889334a4d0167dda(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8923314ba697ade8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 + cat_w(t0, Z1);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vceqq_u32(x2[0], t4[0])]);
	let t6: R<1> = R([vorrq_u32(t3[0], t5[0])]);
	let t7 = splat(5u32);
	let t8: R<1> = R([vceqq_u32(x2[0], t7[0])]);
	res = R([vorrq_u32(t6[0], t8[0])]);
	return res;
}

/// `merge_count_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89be07aa996786ff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_12: u32 = 0;
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x7_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = x7_12;
	return res;
}

/// `consolidate_segments_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89bfaf149298b10d(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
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
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ifa18bf671f073077(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ifa18bf671f073077(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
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

