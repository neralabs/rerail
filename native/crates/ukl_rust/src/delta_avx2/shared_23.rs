//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `chains_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cec6c02b5e8db39(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x13 = 0u32;
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = 0u32;
		loop {
			if !(x17 < x12) { break; }
			x18 = 2528u32.wrapping_add(16u32.wrapping_mul(x17));
			x19 = (x11.wrapping_add((x18.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x20 = (x11.wrapping_add((x18.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
			x13 = x13.wrapping_add(x19);
			x14 = x14.wrapping_add(x19.wrapping_mul((x11.wrapping_add((x18 as u64) as usize) as *const u32).read_unaligned()));
			let mut t11: bool = x19 > 0u32;
			if t11 {
				t11 = (x20 & 65535u32) > x15;
			}
			if t11 {
				x15 = x20 & 65535u32;
			}
			x16 = x16.wrapping_add(x19.wrapping_mul(x20.wrapping_shr(16u32 as u32)));
			let t12 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		x21 = 16u32;
		loop {
			if !(x21 < 2u32.wrapping_mul(x16.wrapping_add(x13))) { break; }
			x21 = x21.wrapping_mul(2u32);
		}
		x22 = 2528u32.wrapping_add(16u32.wrapping_mul(x12)).wrapping_add(7u32) & (!7u32);
		x23 = x22.wrapping_add(8u32.wrapping_mul(x21));
		x24 = x23.wrapping_add(4u32.wrapping_mul(x13));
		x25 = x24.wrapping_add(4u32.wrapping_mul(x13)).wrapping_add(7u32) & (!7u32);
		x26 = x25.wrapping_add(4u32.wrapping_mul(x14));
		let t13 = ia847df80af381a4b(l, lid0, live, arg5, 11u32, x26 as u64);
		if !(t13) {
			return;
		}
		x27 = 0u32;
		x28 = x25;
		x29 = 0u32;
		loop {
			if !(x29 < x12) { break; }
			x30 = 2528u32.wrapping_add(16u32.wrapping_mul(x29));
			x31 = (x11.wrapping_add((x30 as u64) as usize) as *const u32).read_unaligned();
			x32 = (x11.wrapping_add((x30.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			(x11.wrapping_add((x30 as u64) as usize) as *mut u32).write_unaligned(x27);
			x33 = 0u32;
			loop {
				if !(x33 < x32) { break; }
				(x11.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x27)) as u64) as usize) as *mut u32).write_unaligned(x28);
				let t14 = x27;
				x27 = x27.wrapping_add(1u32);
				x28 = x28.wrapping_add(4u32.wrapping_mul(x31));
				let t15 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			let t16 = x29;
			x29 = x29.wrapping_add(1u32);
		}
		x34 = 0u32;
		loop {
			if !(x34 < 2u32.wrapping_mul(x21)) { break; }
			(x11.wrapping_add((x22.wrapping_add(4u32.wrapping_mul(x34)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t17 = x34;
			x34 = x34.wrapping_add(1u32);
		}
		(x11.wrapping_add(448usize) as *mut u32).write_unaligned(x12);
		(x11.wrapping_add(452usize) as *mut u32).write_unaligned(x13);
		(x11.wrapping_add(456usize) as *mut u32).write_unaligned(x15);
		(x11.wrapping_add(480usize) as *mut u32).write_unaligned(x21);
		(x11.wrapping_add(484usize) as *mut u32).write_unaligned(x22);
		(x11.wrapping_add(488usize) as *mut u32).write_unaligned(x23);
		(x11.wrapping_add(504usize) as *mut u32).write_unaligned(x24);
		(x11.wrapping_add(492usize) as *mut u32).write_unaligned(x26);
	}
}

/// `layer_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cf290150e39ca08(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 80]; 8] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i46ba30499d95dd4a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i69fd804c4ed87f4a(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0); }
		let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t7 = bits(&t5);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t9 = bits(&t5);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
		let t11 = bits(&t5);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i096028717b329210(l, lid0, t5, x2);
		}
		let t18 = bits(&t5);
		if t18 != 0 {
		    let j = 31 - t18.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t12)[j]);
		}
		let t19: R<1>;
		let t20 = bits(&t5);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i2caa2bd41f18fd1a(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
				t22[j] = t24;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			t19 = i315cf881aa9a2649(l, lid0, t5, x0, t25);
		}
		let t26 = bits(&t5);
		if t26 != 0 {
		    let j = 31 - t26.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t19)[j]);
		}
		let t27: R<1>;
		let t28 = bits(&t5);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8);
				t30[j] = t32;
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
		} else {
			t27 = ifffd04008e69d207(l, lid0, t5, x2);
		}
		let t33 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t34: R<1> = R([vaddq_u32(t33[0], t27[0])]);
		let t35 = bits(&t5);
		if t35 != 0 {
		    let j = 31 - t35.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t34)[j]);
		}
		let t36 = x2 + splat64(344u64);
		let t37: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t38 = ldj_u32(|j| (t37[j] as *const u8) as *const u8);
		let t39 = bits(&t5);
		if t39 != 0 {
		    let j = 31 - t39.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t38)[j]);
		}
		let t40 = x2 + splat64(348u64);
		let t41: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t42 = ldj_u32(|j| (t41[j] as *const u8) as *const u8);
		let t43 = bits(&t5);
		if t43 != 0 {
		    let j = 31 - t43.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t42)[j]);
		}
		let t44 = x2 + splat64(344u64);
		let t45: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t46 = t44 + splat64(48u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t45[j].wrapping_add(48u64 as u64 as usize));
		let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
		let t49 = bits(&t5);
		if t49 != 0 { let j = 31 - t49.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8); }
		if any(&t5) { ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32); }
		let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t5);
		for j in 0..8 { if t50[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0); }
		let t51 = x2 + splat64(336u64);
		let t52: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t53 = ldj_u64(|j| (t52[j] as *const u8) as *const u8);
		let t54 = x2 + t53;
		let t55 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
		let t56 = bits(&live);
		if t56 != 0 { let j = 31 - t56.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t55[8 + j] as u64) << 32 | t55[j] as u64) as u64 as usize as *const u8); }
		let t57 = x2 + splat64(344u64);
		let t58: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t59 = ldj_u64(|j| (t58[j] as *const u8) as *const u8);
		let t60 = x2 + t59;
		let t61 = core::mem::transmute::<R<2>, [u32; 16]>(t60);
		let t62 = bits(&live);
		if t62 != 0 { let j = 31 - t62.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t61[8 + j] as u64) << 32 | t61[j] as u64) as u64 as usize as *const u8); }
		let t63 = x2 + splat64(352u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
		let t68 = bits(&live);
		if t68 != 0 { let j = 31 - t68.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t67[8 + j] as u64) << 32 | t67[j] as u64) as u64 as usize as *const u8); }
		let t69: R<1>;
		let t70 = bits(&live);
		if t70.count_ones() <= 2 {
			let mut t71 = [0u32; 8];
			let mut t72 = t70;
			while t72 != 0 {
				let j = t72.trailing_zeros() as usize;
				t72 &= t72 - 1;
				let t73 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
				t71[j] = t73;
			}
			t69 = core::mem::transmute::<[u32; 8], R<1>>(t71);
		} else {
			let t74 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
			t69 = splat(t74);
		}
		let t75 = bits(&live);
		if t75 != 0 {
		    let j = 31 - t75.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t69)[j]);
		}
		let t76 = x2 + splat64(444u64);
		let t77: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t78 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
		let t79 = bits(&live);
		if t79 != 0 {
		    let j = 31 - t79.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t78)[j]);
		}
		let mut t80 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
		if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
			let t81 = x2 + splat64(392u64);
			let t82: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t83 = ldj_u64(|j| (t82[j] as *const u8) as *const u8);
			t80 = ne64(t83, splat64(0u64));
		}
		let mut t84 = Z2;
		let t85: R<1> = R([vandq_u32(live[0], t80[0])]);
		let t86: R<1> = R([vbicq_u32(live[0], t80[0])]);
		{
			let t87 = x2 + splat64(392u64);
			let t88: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t89 = ldj_u64(|j| (t88[j] as *const u8) as *const u8);
			let t90 = x2 + t89;
			t84 = R(core::array::from_fn(|r| vbslq_u32(t85[0], t90[r], t84[r])));
		}
		{
			let t91 = splat64(0u64);
			t84 = R(core::array::from_fn(|r| vbslq_u32(t86[0], t91[r], t84[r])));
		}
		let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
		let t93 = bits(&live);
		if t93 != 0 { let j = 31 - t93.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t92[8 + j] as u64) << 32 | t92[j] as u64) as usize as *const u8); }
		let t94: R<1>;
		let t95 = bits(&live);
		if t95.count_ones() <= 2 {
			let t96 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t97 = [0u32; 8];
			let mut t98 = t95;
			while t98 != 0 {
				let j = t98.trailing_zeros() as usize;
				t98 &= t98 - 1;
				let t99 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8);
				t97[j] = t99;
			}
			t94 = core::mem::transmute::<[u32; 8], R<1>>(t97);
		} else {
			t94 = i0922cf7e065fdad3(l, lid0, live, x2);
		}
		let t100 = bits(&live);
		if t100 != 0 {
		    let j = 31 - t100.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t94)[j]);
		}
		let t101: u32;
		if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
			t101 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
		} else {
			t101 = 4294967295u32;
		}
		if any(&live) { ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t101); }
		let t102 = x2 + splat64(432u64);
		let t103: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t104 = ldj_u32(|j| (t103[j] as *const u8) as *const u8);
		let t105 = bits(&live);
		if t105 != 0 {
		    let j = 31 - t105.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t104)[j]);
		}
		let t106 = x2 + splat64(436u64);
		let t107: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t108 = ldj_u32(|j| (t107[j] as *const u8) as *const u8);
		let t109 = bits(&live);
		if t109 != 0 {
		    let j = 31 - t109.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t108)[j]);
		}
		let t110 = x2 + splat64(432u64);
		let t111: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t112 = t110 + splat64(48u64);
		let t113: [usize; 8] = core::array::from_fn(|j| t111[j].wrapping_add(48u64 as u64 as usize));
		let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t112);
		let t115 = bits(&live);
		if t115 != 0 { let j = 31 - t115.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t114[8 + j] as u64) << 32 | t114[j] as u64) as u64 as usize as *const u8); }
		let t116 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t116[j] != 0 { res[j] = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d10e4035c4ab0cf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = idc7d0578fbe271c7(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d1724e9d80310a7(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i484b14894b6b7fa2(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `enc_join`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d1fdc52523399cb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i657546445d0f8f16(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i80c55c8148687ae7(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = if2bb1c37882e3a77(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = i6da425032787ca5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i5ca1addfe31db917(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i8e8c8f05a0dfba13(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = ia8b5d9e5dc2c89e7(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = ia8b5d9e5dc2c89e7(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = i477b64830f37bf10(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d22a049d1667427(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = i3a77205150eec9cd(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = i538cfcccd179dc19(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t9 = i6aeccbcff03dc744(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x4[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x5[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `kill_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d2ac677a6df5281(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<2>, x4: R<1>, x5: R<1>, x6: R<1>, x7: u32) {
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
	let t7 = i4f9e61dfcd7fe5fe(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10: R<1> = R([vaddq_u32(x9[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	let t12 = x3 + cat_w(t11, Z1);
	sta_u32(t12, live, t4);
}

/// `delta_r64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d83eb77cf3ec40b(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = x0.wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	return res;
}

/// `i128_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6da425032787ca5d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x1, x0);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `atom_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e49747e05149fcb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let [mut x1, mut x2] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	x6 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = idc7d0578fbe271c7(l, lid0, t1, x0, &mut x3, &mut x4);
		x5 = t2;
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x5[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x7 = 0u32;
		loop {
			let t8 = splat(x7);
			let t9: R<1> = R([vcltq_u32(t8[0], x5[0])]);
			let t10: R<1> = R([vandq_u32(t9[0], t1[0])]);
			if !any(&t10) { break; }
			let t11: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))]);
			let t12 = splat(255u32);
			let t13: R<1> = R([vandq_u32(t11[0], t12[0])]);
			let t14: R<1> = R([t13[0]]);
			let t15 = shl64(cat_w(t14, Z1), (8u32.wrapping_mul(x6.checked_rem(8u32).unwrap_or(0)) as u64) as u32);
			let t16 = x2 | t15;
			x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t16[r], x2[r])));
			if (((x6).checked_rem(8u32).unwrap_or(0)) == (7u32)) {
				let t17: R<2>;
				let t18 = bits(&t1);
				if t18.count_ones() <= 2 {
					let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
					let mut t21 = [0u32; 16];
					let mut t22 = t18;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = ife2bf14dc6f25c97(l, lid0, splat(u32::MAX), (t19[8 + j] as u64) << 32 | t19[j] as u64, (t20[8 + j] as u64) << 32 | t20[j] as u64);
						let t24: u64 = t23;
						t21[j] = t24 as u32;
						t21[8 + j] = (t24 >> 32) as u32;
					}
					t17 = core::mem::transmute::<[u32; 16], R<2>>(t21);
				} else {
					t17 = i611fd4470fc4c518(l, lid0, t1, x1, x2);
				}
				x1 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t17[r], x1[r])));
				x2 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t0[r], x2[r])));
			}
			let t25 = x7;
			x7 = x7.wrapping_add(1u32);
			let t26 = x6;
			x6 = x6.wrapping_add(1u32);
		}
	}
	if (((x6).checked_rem(8u32).unwrap_or(0)) != (0u32)) {
		x1 = i611fd4470fc4c518(l, lid0, live, x1, x2);
	}
	let t27 = splat64(x6 as u64);
	res = i611fd4470fc4c518(l, lid0, live, x1, t27);
	return res;
}

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e59ac596e013ec9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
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
		let t8 = splat64(x4 as usize as u64);
		let t9 = ib4277bccd8f0705b(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<1>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16 = splat(x9);
			t10 = i76407ef7fb0397e1(l, lid0, t7, x8, t16);
		}
		let t17 = i495a2a650d84a6ca(l, lid0, t7, t9.as_ptr() as *const u8, 0u32, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i5eb6b67aede8ef98(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = ie0ee5aafc8b6ba30(l, lid0, live, arg0, x2, x10, x3, a0);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t31 = [0u32; 16];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 16], R<2>>(t31);
		} else {
			t28 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t37[j], x9);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
		} else {
			let t41 = splat(x9);
			t35 = i76407ef7fb0397e1(l, lid0, live, x8, t41);
		}
		let t42: R<2>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
			let mut t47 = [0u32; 16];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
				let t50 = ie871e589ee495fe7(l, lid0, splat(u32::MAX), x1, t49, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t50[0]);
				t47[8 + j] = vgetq_lane_u32::<0>(t50[1]);
			}
			t42 = core::mem::transmute::<[u32; 16], R<2>>(t47);
		} else {
			let t51 = iota(0u32);
			let t52: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(176))]);
			let t53: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(176))]);
			let t54 = cat_w(lo(t52), lo(t53));
			let t55 = splat64((t27.as_ptr() as *const u8) as usize as u64) + t54;
			let t56 = cat_w(lo(t55), hi(t55));
			t42 = i0962ea17252101d3(l, lid0, live, x1, t56, t28, x6, x7, t35);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `text_in`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e79adbd32c800ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 24] {
	let mut x3_0: *const u8 = core::ptr::null();
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: bool = false;
	let mut x3_17: u8 = 0;
	let mut x3_18: u16 = 0;
	let mut x3_20: u32 = 0;
	let mut live = k;
	let mut res: [u8; 24] = [0u8; 24];
	x3_0 = 0usize as *const u8;
	x3_8 = 0u32;
	x3_12 = 0u32;
	x3_16 = false;
	x3_17 = 0u8;
	x3_18 = 0u16;
	x3_20 = 0u32;
	x3_0 = x0;
	x3_8 = x1;
	x3_12 = x2;
	x3_16 = 0i32 != 0;
	let mut t0 = [0u8; 24];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x3_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t0.as_mut_ptr().add(16) as *mut bool).write_unaligned(x3_16);
	(t0.as_mut_ptr().add(17) as *mut u8).write_unaligned(x3_17);
	(t0.as_mut_ptr().add(18) as *mut u16).write_unaligned(x3_18);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	res = (t0.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eb5371ad02ea953(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 36], x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i04b93537496dee10(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i6ca197bd4c093e68(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x3 = ic1436fe7db4e6b6f(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `refuse`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eb83b63942a8c28(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z1;
	let t5 = splat(x1);
	let t6 = i86bd19840e42dfa3(l, lid0, live, t3, t4, t5);
}

/// `wv_xv`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6eed8a1e04e991e3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<1>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i88d618e5f0d8cef2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t20 = if2be57f46fa6b2d9(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = ica9710b0a36b9977(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t26 = ifb785ca69901dda2(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_rel_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef436b29395fdf9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10: R<1> = R([vaddq_u32(x10[0], t9[0])]);
				let t11: R<1> = R([t10[0]]);
				let t12 = x0 + cat_w(t11, Z1);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
				let t15: R<1> = R([t14[0]]);
				let t16 = x0 + cat_w(t15, Z1);
				x13 = lda_u64(t16, live);
				let t17: R<1> = R([vcltq_u32(x6[0], x17[0])]);
				x18 = R([vshrq_n_u32::<31>(t17[0])]);
				let t18 = ne64(x13, splat64(0u64));
				x19 = R([vshrq_n_u32::<31>(t18[0])]);
				let t19: R<1> = R([vandq_u32(x18[0], x19[0])]);
				x20 = R([vandq_u32(t19[0], vdupq_n_u32(255))]);
				let t20: R<1> = R([vcneq_u32(x20[0], t4[0])]);
				let t21: R<1> = R([vandq_u32(t20[0], live[0])]);
				if any(&t21) {
					let t22 = splat(4u32);
					let t23: R<1> = R([vaddq_u32(x10[0], t22[0])]);
					let t24: R<1> = R([t23[0]]);
					let t25 = x0 + cat_w(t24, Z1);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = R([vandq_u32(x21[0], t26[0])]);
					let t27: R<1> = R([vcneq_u32(x22[0], t0[0])]);
					let mut t28 = Z1;
					let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
					let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
					{
						let t31 = splat(x8);
						t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
					}
					{
						t28 = R([vbslq_u32(t30[0], x10[0], t28[0])]);
					}
					x23 = t28;
					let t32: R<1> = R([x13[0]]);
					x24 = R([vaddq_u32(x23[0], t32[0])]);
					let t33 = splat(152u32);
					let t34: R<1> = R([vaddq_u32(x10[0], t33[0])]);
					let t35: R<1> = R([t34[0]]);
					let t36 = x0 + cat_w(t35, Z1);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38: R<1> = R([vaddq_u32(x10[0], t37[0])]);
					let t39: R<1> = R([t38[0]]);
					let t40 = x0 + cat_w(t39, Z1);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R([vshrq_n_u32::<31>(t41[0])]);
					let t42: R<1> = R([vcltq_u32(x6[0], x26[0])]);
					x28 = R([vshrq_n_u32::<31>(t42[0])]);
					let t43: R<1> = R([vandq_u32(x27[0], x28[0])]);
					x29 = R([vandq_u32(t43[0], vdupq_n_u32(255))]);
					let t44: R<1> = R([x25[0]]);
					x30 = R([vaddq_u32(x10[0], t44[0])]);
					let t45: R<1> = R([vcneq_u32(x29[0], t4[0])]);
					let mut t46 = Z1;
					let t47: R<1> = R([vandq_u32(live[0], t45[0])]);
					let t48: R<1> = R([vbicq_u32(live[0], t45[0])]);
					{
						t46 = R([vbslq_u32(t47[0], x30[0], t46[0])]);
					}
					{
						t46 = R([vbslq_u32(t48[0], x24[0], t46[0])]);
					}
					x31 = t46;
					x32 = x31;
					x10 = x32;
					break 't8;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't7;
				}
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t49 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t49[0])]);
		x37 = ib3a71fb5f5be7744(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = ib3a71fb5f5be7744(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f1fe964ad8d23c4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z1; 29];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z2; 5];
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
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x20 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ie9b6294900e29a40(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t16 = i266138b07be78a8d(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					t21 = iac4933a38f1421b1(l, lid0, t19, x11, x14, x15, x23, x17);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x20;
				x20 = R([vsubq_u32(x20[0], t26[0])]);
			}
			let t28 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i95883d5f5c3defea(l, lid0, live, t29);
		x24 = splat(t30);
		let t31: R<1> = R([vcgtq_u32(x20[0], t11[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		let mut t33: R<1> = t31;
		if any(&t32) {
			let t34: R<1> = R([vaddq_u32(x24[0], x20[0])]);
			let t35 = splat(32u32);
			let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
			let t37 = splat(480u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = cat_w(lo(t38), Z1);
			let t40 = i33e515bd44c9eac0(l, lid0, t32, arg5, 14u32, t39);
			let t41: R<1> = R([vmvnq_u32(t40[0])]);
			t33 = R([vbslq_u32(t32[0], t41[0], t33[0])]);
		}
		let t42: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			live = R([vbicq_u32(live[0], t42[0])]);
		}
		if any(&live) {
			x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t43: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t43 {
				t43 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t43 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t44 = Z1;
					let t45 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t45) {
						t44 = R([vorrq_u32(t44[0], live[0])]);
					}
					let t46: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t44[0])]);
					if any(&t46) {
						let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = R([vbslq_u32(t46[0], t47[0], x27[0])]);
						let t48: R<2>;
						let t49 = bits(&t46);
						if t49.count_ones() <= 2 {
							let mut t50 = [0u32; 16];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[8 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 16], R<2>>(t50);
						} else {
							let t55: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t56 = i23fa898e87babca6(l, lid0, t46, arg0, t55);
							t48 = splat64(t56 as usize as u64);
						}
						x29 = t48;
						let t57 = addrs_w(x29, t46);
						let t58: R<1>;
						let t59 = bits(&t46);
						if t59.count_ones() <= 2 {
							let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
							let mut t61 = [0u32; 8];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = core::mem::transmute::<[u32; 8], R<1>>(t61);
						} else {
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x29);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x29 + splat64(332u64);
							let t66: [usize; 8] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
							let t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
							let t68: R<1> = R([vaddq_u32(x26[0], t67[0])]);
							x26 = R([vbslq_u32(t64[0], t68[0], x26[0])]);
						}
					}
					let t69 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t70 = live;
				loop {
					let t71: R<1>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 8];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 8], R<1>>(t73);
					} else {
						let t76 = i0b93bd43c346be7b(l, lid0, t70, x14);
						t71 = splat(t76);
					}
					let t77 = splat(x30);
					let t78: R<1> = R([vcltq_u32(t77[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t78[0])]);
					if !any(&t70) { break; }
					let t79: R<1>;
					let t80 = bits(&t70);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 8];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t81);
					} else {
						let t84 = i096e30986a79374c(l, lid0, t70, x14, x30, 4u32);
						t79 = splat(t84);
					}
					x31 = t79;
					let t85 = splat(4294967295u32);
					let t86: R<1> = R([vcneq_u32(x31[0], t85[0])]);
					let t87: R<1> = R([vshlq_u32(x31[0], vdupq_n_s32(-3))]);
					let t88 = splat(x18);
					let t89: R<1> = R([vceqq_u32(t87[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t86[0], t89[0])]);
					let t91: R<1> = R([vandq_u32(t70[0], t90[0])]);
					let mut t92: R<1> = t90;
					if any(&t91) {
						let t93: R<1>;
						let t94 = bits(&t91);
						if t94.count_ones() <= 2 {
							let t95 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
							let mut t96 = [0u32; 8];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 8], R<1>>(t96);
						} else {
							let t99 = splat64(x14 as usize as u64);
							t93 = i34384edc517d1117(l, lid0, t91, t99, x31);
						}
						t92 = R([vbslq_u32(t91[0], t93[0], t92[0])]);
					}
					let t100: R<1> = R([vandq_u32(t70[0], t92[0])]);
					if any(&t100) {
						let t101: R<1>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let mut t103 = [0u32; 8];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x14, x30, 2u32);
							t101 = splat(t106);
						}
						let t107: R<1>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t101);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
						} else {
							let t113 = splat64(arg0 as usize as u64);
							t107 = ibaeba8100e045b96(l, lid0, t100, t113, t101);
						}
						let t114: R<1> = R([vaddq_u32(x26[0], t107[0])]);
						x26 = R([vbslq_u32(t100[0], t114[0], x26[0])]);
					}
					let t115: R<1> = R([vandq_u32(t70[0], live[0])]);
					let t116 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t117: R<1> = R([vandq_u32(live[0], x27[0])]);
				if any(&t117) {
					let t118 = splat(16u32);
					x32 = t118;
					let mut t119 = t117;
					loop {
						let t120 = bits(&t119);
						if t120.count_ones() <= 2 {
							let mut t121 = t120;
							while t121 != 0 {
								let j = t121.trailing_zeros() as usize;
								t121 &= t121 - 1;
								let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
								let mut x26_j: u32 = t122[j];
								let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut x32_j: u32 = t123[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t124 = words1(x32);
								t124[j] = x32_j as u32;
								x32 = regs1(t124);
							}
							break;
						}
						let t125 = splat(2u32);
						let t126: R<1> = R([vmulq_u32(t125[0], x26[0])]);
						let t127: R<1> = R([vcltq_u32(x32[0], t126[0])]);
						t119 = R([vandq_u32(t119[0], t127[0])]);
						if !any(&t119) { break; }
						let t128: R<1> = R([vmulq_u32(x32[0], t125[0])]);
						x32 = R([vbslq_u32(t119[0], t128[0], x32[0])]);
					}
					x33 = t11;
					let t129: R<1>;
					let t130 = bits(&t117);
					if t130.count_ones() <= 2 {
						let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
						let mut t132 = [0u32; 8];
						let mut t133 = t130;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t131[j]);
							t132[j] = t134;
						}
						t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
					} else {
						t129 = i6014be497089977a(l, lid0, t117, x32);
					}
					let t135 = splat(4u32);
					let t136: R<1> = R([vaddq_u32(t129[0], t135[0])]);
					let t137 = splat(160u32);
					x34 = R([vaddq_u32(t136[0], t137[0])]);
					let t138: R<1>;
					let t139 = bits(&t117);
					if t139.count_ones() <= 2 {
						let mut t140 = [0u32; 8];
						let mut t141 = t139;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = iac64aaa9ba7b8741(l, lid0, splat(u32::MAX), x11);
							t140[j] = t142;
						}
						t138 = core::mem::transmute::<[u32; 8], R<1>>(t140);
					} else {
						let t143 = iac64aaa9ba7b8741(l, lid0, t117, x11);
						t138 = splat(t143);
					}
					x35 = t138;
					x36 = 0u32;
					let mut t144 = t117;
					loop {
						let t145 = splat(x36);
						let t146: R<1> = R([vcltq_u32(t145[0], x35[0])]);
						t144 = R([vandq_u32(t144[0], t146[0])]);
						if !any(&t144) { break; }
						let mut t147 = Z1;
						let t148: R<1>;
						let t149 = bits(&t144);
						if t149.count_ones() <= 2 {
							let mut t150 = [0u32; 8];
							let mut t151 = t149;
							while t151 != 0 {
								let j = t151.trailing_zeros() as usize;
								t151 &= t151 - 1;
								let t152 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x36);
								t150[j] = t152;
							}
							t148 = core::mem::transmute::<[u32; 8], R<1>>(t150);
						} else {
							let t153 = i15fcd1a59d87bbe6(l, lid0, t144, x11, x36);
							t148 = splat(t153);
						}
						let t154: R<1>;
						let t155 = bits(&t144);
						if t155.count_ones() <= 2 {
							let t156 = core::mem::transmute::<R<1>, [u32; 8]>(t148);
							let mut t157 = [0u32; 8];
							let mut t158 = t155;
							while t158 != 0 {
								let j = t158.trailing_zeros() as usize;
								t158 &= t158 - 1;
								let t159 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t156[j]);
								t157[j] = t159;
							}
							t154 = core::mem::transmute::<[u32; 8], R<1>>(t157);
						} else {
							let t160 = splat64(x11 as usize as u64);
							t154 = i8b008846a4031683(l, lid0, t144, t160, t148);
						}
						let t161 = splat(24u32);
						let t162: R<1> = R([vaddq_u32(t154[0], t161[0])]);
						let t163 = ix_on(t144, t162);
						x37 = ld_u32(x11 as *const u8, t163, 1);
						x38 = 1u32;
						let mut t164 = t144;
						loop {
							let t165 = splat(x38);
							let t166: R<1> = R([vcltq_u32(t165[0], x37[0])]);
							t164 = R([vandq_u32(t164[0], t166[0])]);
							if !any(&t164) { break; }
							let mut t167 = Z1;
							let t168: R<1>;
							let t169 = bits(&t164);
							if t169.count_ones() <= 2 {
								let mut t170 = [0u32; 8];
								let mut t171 = t169;
								while t171 != 0 {
									let j = t171.trailing_zeros() as usize;
									t171 &= t171 - 1;
									let t172 = ic58fd18bbabcca99(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t170[j] = vgetq_lane_u32::<0>(t172[0]);
								}
								t168 = core::mem::transmute::<[u32; 8], R<1>>(t170);
							} else {
								t168 = ic58fd18bbabcca99(l, lid0, t164, x11, x14, x18, x36, x38);
							}
							x39 = t168;
							let t173: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t174: R<1> = R([vbicq_u32(t164[0], t173[0])]);
							let mut t175: R<1> = t173;
							if any(&t174) {
								let t176: R<1>;
								let t177 = bits(&t174);
								if t177.count_ones() <= 2 {
									let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
									let mut t179 = [0u32; 8];
									let mut t180 = t177;
									while t180 != 0 {
										let j = t180.trailing_zeros() as usize;
										t180 &= t180 - 1;
										let t181 = i87b7d0afb64ceb1f(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t178[j]);
										t179[j] = vgetq_lane_u32::<0>(t181[0]);
									}
									t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
								} else {
									t176 = i9992ed5c1553530e(l, lid0, t174, x11, x14, x18, x36, x38, x39);
								}
								let t182: R<1> = R([vmvnq_u32(t176[0])]);
								t175 = R([vbslq_u32(t174[0], t182[0], t175[0])]);
							}
							let t183: R<1> = R([vandq_u32(t164[0], t175[0])]);
							if any(&t183) {
								t167 = R([vorrq_u32(t167[0], t183[0])]);
							}
							let t184: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t167[0])]);
							if any(&t184) {
								let t185 = splat(1u32);
								let t186: R<1> = R([vsubq_u32(x39[0], t185[0])]);
								let t187 = splat(255u32);
								let t188: R<1> = R([vandq_u32(t186[0], t187[0])]);
								let t189 = splat(5u32);
								let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
								let t191 = ix_on(t184, t190);
								let t192 = arg1 as *const u32;
								let mut t193 = Z1;
								let t194 = words1(t191);
								t193 = ldj_u32(|j| t192.add(t194[j] as usize) as *const u8);
								let t195: R<2>;
								let t196 = bits(&t184);
								if t196.count_ones() <= 2 {
									let t197 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
									let mut t198 = [0u32; 16];
									let mut t199 = t196;
									while t199 != 0 {
										let j = t199.trailing_zeros() as usize;
										t199 &= t199 - 1;
										let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t197[j]);
										let t201: u64 = t200 as usize as u64;
										t198[j] = t201 as u32;
										t198[8 + j] = (t201 >> 32) as u32;
									}
									t195 = core::mem::transmute::<[u32; 16], R<2>>(t198);
								} else {
									let t202 = splat64(arg0 as usize as u64);
									t195 = i46ba30499d95dd4a(l, lid0, t184, t202, t193);
								}
								x40 = t195;
								let t203 = addrs_w(x40, t184);
								let t204: R<1>;
								let t205 = bits(&t184);
								if t205.count_ones() <= 2 {
									let t206 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t207 = [0u32; 8];
									let mut t208 = t205;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8);
										t207[j] = if t209 { u32::MAX } else { 0 };
									}
									t204 = core::mem::transmute::<[u32; 8], R<1>>(t207);
								} else {
									t204 = i4b7806d9e7fd4f05(l, lid0, t184, x40);
								}
								let mut t210 = Z1;
								let t211: R<1> = R([vandq_u32(t184[0], t204[0])]);
								let t212: R<1> = R([vbicq_u32(t184[0], t204[0])]);
								{
									let t213 = x40 + splat64(332u64);
									let t214: [usize; 8] = core::array::from_fn(|j| t203[j].wrapping_add(332u64 as u64 as usize));
									let t215 = ldj_u32(|j| (t214[j] as *const u8) as *const u8);
									t210 = R([vbslq_u32(t211[0], t215[0], t210[0])]);
								}
								{
									t210 = R([vbslq_u32(t212[0], t11[0], t210[0])]);
								}
								x41 = t210;
								x42 = t118;
								let mut t216 = t184;
								loop {
									let t217 = bits(&t216);
									if t217.count_ones() <= 2 {
										let mut t218 = t217;
										while t218 != 0 {
											let j = t218.trailing_zeros() as usize;
											t218 &= t218 - 1;
											let t219 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
											let mut x41_j: u32 = t219[j];
											let t220 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
											let mut x42_j: u32 = t220[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t221 = words1(x42);
											t221[j] = x42_j as u32;
											x42 = regs1(t221);
										}
										break;
									}
									let t222 = splat(2u32);
									let t223: R<1> = R([vmulq_u32(t222[0], x41[0])]);
									let t224: R<1> = R([vcltq_u32(x42[0], t223[0])]);
									t216 = R([vandq_u32(t216[0], t224[0])]);
									if !any(&t216) { break; }
									let t225: R<1> = R([vmulq_u32(x42[0], t222[0])]);
									x42 = R([vbslq_u32(t216[0], t225[0], x42[0])]);
								}
								let t226 = x33;
								x33 = R([vsubq_u32(x33[0], t184[0])]);
								let t227: R<1> = R([vaddq_u32(x42[0], x41[0])]);
								let t228: R<1> = R([vmulq_u32(t135[0], t227[0])]);
								let t229: R<1> = R([vaddq_u32(x34[0], t228[0])]);
								x34 = R([vbslq_u32(t184[0], t229[0], x34[0])]);
							}
							let t230: R<1> = R([vandq_u32(t164[0], live[0])]);
							let t231 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t232: R<1> = R([vandq_u32(t144[0], live[0])]);
						let t233 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t234 = splat(8u32);
					let t235: R<1> = R([vcgtq_u32(x33[0], t234[0])]);
					let t236: R<1> = R([vandq_u32(t117[0], t235[0])]);
					if any(&t236) {
						ib8e5a06b888390a3(l, lid0, t236, x25, arg5, 5u32);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					let t237: R<1> = R([vandq_u32(t117[0], live[0])]);
					if any(&t237) {
						let t238 = cat_w(lo(x34), Z1);
						let t239 = i33e515bd44c9eac0(l, lid0, t237, arg5, 15u32, t238);
						let t240: R<1> = R([vmvnq_u32(t239[0])]);
						let t241: R<1> = R([vandq_u32(t237[0], t240[0])]);
						{
							live = R([vbicq_u32(live[0], t241[0])]);
						}
						let t242: R<1> = R([vandq_u32(t237[0], live[0])]);
						if any(&t242) {
							let t243: R<2>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 16];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t248: u64 = t247 as usize as u64;
									t245[j] = t248 as u32;
									t245[8 + j] = (t248 >> 32) as u32;
								}
								t243 = core::mem::transmute::<[u32; 16], R<2>>(t245);
							} else {
								let t249 = i23fa898e87babca6(l, lid0, t242, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t243 = splat64(t249 as usize as u64);
							}
							x43 = t243;
							let t250 = addrs_w(x43, t242);
							x44 = 0u32;
							let mut t251 = t242;
							loop {
								let t252 = splat(x44);
								let t253: R<1> = R([vcltq_u32(t252[0], x32[0])]);
								t251 = R([vandq_u32(t251[0], t253[0])]);
								if !any(&t251) { break; }
								let t254 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t255: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t254, t251, t11);
								let t256: R<1> = R([vandq_u32(t251[0], live[0])]);
								let t257 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t258 = x43 + splat64(320u64);
							let t259: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t258, t242, x32);
							let t260: R<1>;
							let t261 = bits(&t242);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t263 = [0u32; 8];
								let mut t264 = t261;
								while t264 != 0 {
									let j = t264.trailing_zeros() as usize;
									t264 &= t264 - 1;
									let t265 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t262[j]);
									t263[j] = t265;
								}
								t260 = core::mem::transmute::<[u32; 8], R<1>>(t263);
							} else {
								t260 = i6014be497089977a(l, lid0, t242, x32);
							}
							let t266: R<1> = R([t260[0]]);
							let t267 = x43 + cat_w(t266, Z1);
							sta_u32(t267, t242, x33);
							x45 = t11;
							let t268: R<1>;
							let t269 = bits(&t242);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t271 = [0u32; 8];
								let mut t272 = t269;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t270[j]);
									t271[j] = t273;
								}
								t268 = core::mem::transmute::<[u32; 8], R<1>>(t271);
							} else {
								t268 = i6014be497089977a(l, lid0, t242, x32);
							}
							let t274: R<1> = R([vaddq_u32(t268[0], t135[0])]);
							x46 = R([vaddq_u32(t274[0], t137[0])]);
							x47 = 0u32;
							let mut t275 = t242;
							loop {
								let t276 = splat(x47);
								let t277: R<1> = R([vcltq_u32(t276[0], x35[0])]);
								t275 = R([vandq_u32(t275[0], t277[0])]);
								if !any(&t275) { break; }
								let mut t278 = Z1;
								let t279: R<1>;
								let t280 = bits(&t275);
								if t280.count_ones() <= 2 {
									let mut t281 = [0u32; 8];
									let mut t282 = t280;
									while t282 != 0 {
										let j = t282.trailing_zeros() as usize;
										t282 &= t282 - 1;
										let t283 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x47);
										t281[j] = t283;
									}
									t279 = core::mem::transmute::<[u32; 8], R<1>>(t281);
								} else {
									let t284 = i15fcd1a59d87bbe6(l, lid0, t275, x11, x47);
									t279 = splat(t284);
								}
								let t285: R<1>;
								let t286 = bits(&t275);
								if t286.count_ones() <= 2 {
									let t287 = core::mem::transmute::<R<1>, [u32; 8]>(t279);
									let mut t288 = [0u32; 8];
									let mut t289 = t286;
									while t289 != 0 {
										let j = t289.trailing_zeros() as usize;
										t289 &= t289 - 1;
										let t290 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t287[j]);
										t288[j] = t290;
									}
									t285 = core::mem::transmute::<[u32; 8], R<1>>(t288);
								} else {
									let t291 = splat64(x11 as usize as u64);
									t285 = i8b008846a4031683(l, lid0, t275, t291, t279);
								}
								let t292 = splat(24u32);
								let t293: R<1> = R([vaddq_u32(t285[0], t292[0])]);
								let t294 = ix_on(t275, t293);
								x48 = ld_u32(x11 as *const u8, t294, 1);
								x49 = 1u32;
								let mut t295 = t275;
								loop {
									let t296 = splat(x49);
									let t297: R<1> = R([vcltq_u32(t296[0], x48[0])]);
									t295 = R([vandq_u32(t295[0], t297[0])]);
									if !any(&t295) { break; }
									let mut t298 = Z1;
									let t299: R<1>;
									let t300 = bits(&t295);
									if t300.count_ones() <= 2 {
										let mut t301 = [0u32; 8];
										let mut t302 = t300;
										while t302 != 0 {
											let j = t302.trailing_zeros() as usize;
											t302 &= t302 - 1;
											let t303 = ic58fd18bbabcca99(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t301[j] = vgetq_lane_u32::<0>(t303[0]);
										}
										t299 = core::mem::transmute::<[u32; 8], R<1>>(t301);
									} else {
										t299 = ic58fd18bbabcca99(l, lid0, t295, x11, x14, x18, x47, x49);
									}
									x50 = t299;
									let t304: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t305: R<1> = R([vbicq_u32(t295[0], t304[0])]);
									let mut t306: R<1> = t304;
									if any(&t305) {
										let t307: R<1>;
										let t308 = bits(&t305);
										if t308.count_ones() <= 2 {
											let t309 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
											let mut t310 = [0u32; 8];
											let mut t311 = t308;
											while t311 != 0 {
												let j = t311.trailing_zeros() as usize;
												t311 &= t311 - 1;
												let t312 = i87b7d0afb64ceb1f(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t309[j]);
												t310[j] = vgetq_lane_u32::<0>(t312[0]);
											}
											t307 = core::mem::transmute::<[u32; 8], R<1>>(t310);
										} else {
											t307 = i9992ed5c1553530e(l, lid0, t305, x11, x14, x18, x47, x49, x50);
										}
										let t313: R<1> = R([vmvnq_u32(t307[0])]);
										t306 = R([vbslq_u32(t305[0], t313[0], t306[0])]);
									}
									let t314: R<1> = R([vandq_u32(t295[0], t306[0])]);
									if any(&t314) {
										t298 = R([vorrq_u32(t298[0], t314[0])]);
									}
									let t315: R<1> = R([vbicq_u32(vandq_u32(t295[0], live[0]), t298[0])]);
									if any(&t315) {
										let t316 = splat(1u32);
										let t317: R<1> = R([vsubq_u32(x50[0], t316[0])]);
										let t318 = splat(255u32);
										x51 = R([vandq_u32(t317[0], t318[0])]);
										let t319: R<1>;
										let t320 = bits(&t315);
										if t320.count_ones() <= 2 {
											let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
											let mut t322 = [0u32; 8];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t321[j]);
												t322[j] = t324;
											}
											t319 = core::mem::transmute::<[u32; 8], R<1>>(t322);
										} else {
											t319 = i6014be497089977a(l, lid0, t315, x32);
										}
										let t325: R<1> = R([vaddq_u32(t319[0], t135[0])]);
										let t326 = splat(20u32);
										let t327: R<1> = R([vmulq_u32(t326[0], x45[0])]);
										x52 = R([vaddq_u32(t325[0], t327[0])]);
										let t328 = splat(5u32);
										let t329: R<1> = R([vaddq_u32(t328[0], x51[0])]);
										let t330 = ix_on(t315, t329);
										let t331 = arg1 as *const u32;
										let mut t332 = Z1;
										let t333 = words1(t330);
										t332 = ldj_u32(|j| t331.add(t333[j] as usize) as *const u8);
										let t334: R<2>;
										let t335 = bits(&t315);
										if t335.count_ones() <= 2 {
											let t336 = core::mem::transmute::<R<1>, [u32; 8]>(t332);
											let mut t337 = [0u32; 16];
											let mut t338 = t335;
											while t338 != 0 {
												let j = t338.trailing_zeros() as usize;
												t338 &= t338 - 1;
												let t339 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t336[j]);
												let t340: u64 = t339 as usize as u64;
												t337[j] = t340 as u32;
												t337[8 + j] = (t340 >> 32) as u32;
											}
											t334 = core::mem::transmute::<[u32; 16], R<2>>(t337);
										} else {
											let t341 = splat64(arg0 as usize as u64);
											t334 = i46ba30499d95dd4a(l, lid0, t315, t341, t332);
										}
										x53 = t334;
										let t342 = addrs_w(x53, t315);
										let t343: R<1>;
										let t344 = bits(&t315);
										if t344.count_ones() <= 2 {
											let t345 = core::mem::transmute::<R<2>, [u32; 16]>(x53);
											let mut t346 = [0u32; 8];
											let mut t347 = t344;
											while t347 != 0 {
												let j = t347.trailing_zeros() as usize;
												t347 &= t347 - 1;
												let t348 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t345[8 + j] as u64) << 32 | t345[j] as u64) as usize as *const u8);
												t346[j] = if t348 { u32::MAX } else { 0 };
											}
											t343 = core::mem::transmute::<[u32; 8], R<1>>(t346);
										} else {
											t343 = i4b7806d9e7fd4f05(l, lid0, t315, x53);
										}
										let mut t349 = Z1;
										let t350: R<1> = R([vandq_u32(t315[0], t343[0])]);
										let t351: R<1> = R([vbicq_u32(t315[0], t343[0])]);
										{
											let t352 = x53 + splat64(332u64);
											let t353: [usize; 8] = core::array::from_fn(|j| t342[j].wrapping_add(332u64 as u64 as usize));
											let t354 = ldj_u32(|j| (t353[j] as *const u8) as *const u8);
											t349 = R([vbslq_u32(t350[0], t354[0], t349[0])]);
										}
										{
											t349 = R([vbslq_u32(t351[0], t11[0], t349[0])]);
										}
										x54 = t349;
										x55 = t118;
										let mut t355 = t315;
										loop {
											let t356 = bits(&t355);
											if t356.count_ones() <= 2 {
												let mut t357 = t356;
												while t357 != 0 {
													let j = t357.trailing_zeros() as usize;
													t357 &= t357 - 1;
													let t358 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
													let mut x54_j: u32 = t358[j];
													let t359 = core::mem::transmute::<R<1>, [u32; 8]>(x55);
													let mut x55_j: u32 = t359[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t360 = words1(x55);
													t360[j] = x55_j as u32;
													x55 = regs1(t360);
												}
												break;
											}
											let t361 = splat(2u32);
											let t362: R<1> = R([vmulq_u32(t361[0], x54[0])]);
											let t363: R<1> = R([vcltq_u32(x55[0], t362[0])]);
											t355 = R([vandq_u32(t355[0], t363[0])]);
											if !any(&t355) { break; }
											let t364: R<1> = R([vmulq_u32(x55[0], t361[0])]);
											x55 = R([vbslq_u32(t355[0], t364[0], x55[0])]);
										}
										let t365: R<1> = R([vaddq_u32(x52[0], t11[0])]);
										let t366: R<1> = R([t365[0]]);
										let t367 = x43 + cat_w(t366, Z1);
										sta_u32(t367, t315, x51);
										let t368: R<1> = R([vsubq_u32(x50[0], t316[0])]);
										let t369: R<1> = R([vshlq_u32(t368[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t370: R<1> = R([vaddq_u32(x52[0], t135[0])]);
										let t371: R<1> = R([t370[0]]);
										let t372 = x43 + cat_w(t371, Z1);
										sta_u32(t372, t315, t369);
										let t373: R<1> = R([vaddq_u32(x52[0], t234[0])]);
										let t374: R<1> = R([t373[0]]);
										let t375 = x43 + cat_w(t374, Z1);
										sta_u32(t375, t315, x55);
										let t376 = splat(12u32);
										let t377: R<1> = R([vaddq_u32(x52[0], t376[0])]);
										let t378: R<1> = R([t377[0]]);
										let t379 = x43 + cat_w(t378, Z1);
										sta_u32(t379, t315, x46);
										let t380: R<1> = R([vmulq_u32(t135[0], x55[0])]);
										let t381: R<1> = R([vaddq_u32(x46[0], t380[0])]);
										let t382: R<1> = R([vaddq_u32(x52[0], t118[0])]);
										let t383: R<1> = R([t382[0]]);
										let t384 = x43 + cat_w(t383, Z1);
										sta_u32(t384, t315, t381);
										x56 = 0u32;
										let mut t385 = t315;
										loop {
											let t386 = splat(x56);
											let t387: R<1> = R([vcltq_u32(t386[0], x55[0])]);
											t385 = R([vandq_u32(t385[0], t387[0])]);
											if !any(&t385) { break; }
											let t388 = splat(4u32.wrapping_mul(x56));
											let t389: R<1> = R([vaddq_u32(x46[0], t388[0])]);
											let t390: R<1> = R([t389[0]]);
											let t391 = x43 + cat_w(t390, Z1);
											sta_u32(t391, t385, t11);
											let t392: R<1> = R([vandq_u32(t385[0], live[0])]);
											let t393 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t394: R<1> = R([vaddq_u32(x55[0], x54[0])]);
										let t395: R<1> = R([vmulq_u32(t135[0], t394[0])]);
										let t396: R<1> = R([vaddq_u32(x46[0], t395[0])]);
										x46 = R([vbslq_u32(t315[0], t396[0], x46[0])]);
										let t397 = x45;
										x45 = R([vsubq_u32(x45[0], t315[0])]);
									}
									let t398: R<1> = R([vandq_u32(t295[0], live[0])]);
									let t399 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t400: R<1> = R([vandq_u32(t275[0], live[0])]);
								let t401 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t402 = bits(&t242);
							if t402 != 0 {
							    let j = 31 - t402.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t403 = live;
				loop {
					let t404 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t403 = R([vandq_u32(t403[0], t404[0])]);
					if !any(&t403) { break; }
					let mut t405 = Z1;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = ibe2a32c9d32af85b(l, lid0, t403, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x59, x17, x18);
						let t406 = splat(4294967295u32);
						let t407: R<1> = R([vcneq_u32(x60[0], t406[0])]);
						let t408: R<1> = R([vandq_u32(t403[0], t407[0])]);
						let mut t409: R<1> = t407;
						if any(&t408) {
							let t410: R<1>;
							let t411 = bits(&t408);
							if t411.count_ones() <= 2 {
								let mut t412 = [0u32; 8];
								let mut t413 = t411;
								while t413 != 0 {
									let j = t413.trailing_zeros() as usize;
									t413 &= t413 - 1;
									let t414 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t412[j] = vgetq_lane_u32::<0>(t414[0]);
								}
								t410 = core::mem::transmute::<[u32; 8], R<1>>(t412);
							} else {
								t410 = i40475e6f4363a50f(l, lid0, t408, x11, x14, x15, x59, x17);
							}
							let t415 = splat(x57);
							let t416: R<1> = R([vceqq_u32(t410[0], t415[0])]);
							t409 = R([vbslq_u32(t408[0], t416[0], t409[0])]);
						}
						let t417: R<1> = R([vandq_u32(t403[0], t409[0])]);
						if any(&t417) {
							let t418: R<1>;
							let t419 = bits(&t417);
							if t419.count_ones() <= 2 {
								let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
								let mut t421 = [0u32; 8];
								let mut t422 = t419;
								while t422 != 0 {
									let j = t422.trailing_zeros() as usize;
									t422 &= t422 - 1;
									let t423 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t420[j]);
									t421[j] = t423;
								}
								t418 = core::mem::transmute::<[u32; 8], R<1>>(t421);
							} else {
								t418 = i13a2fef9f00fbee4(l, lid0, t417, x16, x60);
							}
							let t424: R<1> = R([vaddq_u32(x58[0], t418[0])]);
							x58 = R([vbslq_u32(t417[0], t424[0], x58[0])]);
						}
						let t425 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t426: R<1> = R([vceqq_u32(x58[0], t11[0])]);
					let t427: R<1> = R([vandq_u32(t403[0], t426[0])]);
					if any(&t427) {
						t405 = R([vorrq_u32(t405[0], t427[0])]);
					}
					let t428: R<1> = R([vbicq_u32(vandq_u32(t403[0], live[0]), t405[0])]);
					if any(&t428) {
						let t429: R<2>;
						let t430 = bits(&t428);
						if t430.count_ones() <= 2 {
							let mut t431 = [0u32; 16];
							let mut t432 = t430;
							while t432 != 0 {
								let j = t432.trailing_zeros() as usize;
								t432 &= t432 - 1;
								let t433: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t434 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t433);
								let t435: u64 = t434 as usize as u64;
								t431[j] = t435 as u32;
								t431[8 + j] = (t435 >> 32) as u32;
							}
							t429 = core::mem::transmute::<[u32; 16], R<2>>(t431);
						} else {
							let t436: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t437 = i23fa898e87babca6(l, lid0, t428, arg0, t436);
							t429 = splat64(t437 as usize as u64);
						}
						x61 = i5e3ec8b09dba24e5(l, lid0, t428, t429, x58);
						let t438 = splat(4294967295u32);
						let t439: R<1> = R([vceqq_u32(x61[0], t438[0])]);
						let mut t440 = Z1;
						let t441: R<1> = R([vandq_u32(t428[0], t439[0])]);
						let t442: R<1> = R([vbicq_u32(t428[0], t439[0])]);
						{
							let t443 = splat(268435455u32);
							t440 = R([vbslq_u32(t441[0], t443[0], t440[0])]);
						}
						{
							t440 = R([vbslq_u32(t442[0], x61[0], t440[0])]);
						}
						x62 = t440;
						x63 = 0u32;
						let mut t444 = t428;
						loop {
							let t445 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t444 = R([vandq_u32(t444[0], t445[0])]);
							if !any(&t444) { break; }
							let mut t446 = Z1;
							x64 = ibe2a32c9d32af85b(l, lid0, t444, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x63, x17, x18);
							let t447: R<1> = R([vceqq_u32(x64[0], t438[0])]);
							let t448: R<1> = R([vbicq_u32(t444[0], t447[0])]);
							let mut t449: R<1> = t447;
							if any(&t448) {
								let t450: R<1>;
								let t451 = bits(&t448);
								if t451.count_ones() <= 2 {
									let mut t452 = [0u32; 8];
									let mut t453 = t451;
									while t453 != 0 {
										let j = t453.trailing_zeros() as usize;
										t453 &= t453 - 1;
										let t454 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t452[j] = vgetq_lane_u32::<0>(t454[0]);
									}
									t450 = core::mem::transmute::<[u32; 8], R<1>>(t452);
								} else {
									t450 = i40475e6f4363a50f(l, lid0, t448, x11, x14, x15, x63, x17);
								}
								let t455 = splat(x57);
								let t456: R<1> = R([vcneq_u32(t450[0], t455[0])]);
								t449 = R([vbslq_u32(t448[0], t456[0], t449[0])]);
							}
							let t457: R<1> = R([vbicq_u32(t444[0], t449[0])]);
							let mut t458: R<1> = t449;
							if any(&t457) {
								let t459: R<1>;
								let t460 = bits(&t457);
								if t460.count_ones() <= 2 {
									let t461 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
									let mut t462 = [0u32; 8];
									let mut t463 = t460;
									while t463 != 0 {
										let j = t463.trailing_zeros() as usize;
										t463 &= t463 - 1;
										let t464 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t461[j]);
										t462[j] = t464;
									}
									t459 = core::mem::transmute::<[u32; 8], R<1>>(t462);
								} else {
									t459 = i13a2fef9f00fbee4(l, lid0, t457, x16, x64);
								}
								let t465: R<1> = R([vceqq_u32(t459[0], t11[0])]);
								t458 = R([vbslq_u32(t457[0], t465[0], t458[0])]);
							}
							let t466: R<1> = R([vandq_u32(t444[0], t458[0])]);
							if any(&t466) {
								t446 = R([vorrq_u32(t446[0], t466[0])]);
							}
							let t467: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t446[0])]);
							if any(&t467) {
								let t468 = splat(4u32);
								let t469: R<1> = R([vmulq_u32(t468[0], x64[0])]);
								let t470 = splat(3u32);
								let t471: R<1> = R([vaddq_u32(t469[0], t470[0])]);
								let t472: R<1> = R([vmulq_u32(t468[0], t471[0])]);
								let t473 = splat(384u32);
								let t474: R<1> = R([vaddq_u32(t473[0], t472[0])]);
								let t475 = words1(t474);
								stj_u32(t467, x62, |j| (x16 as *mut u8).add(t475[j] as usize * 1));
								let t476 = splat(268435455u32);
								let t477: R<1> = R([vcneq_u32(x62[0], t476[0])]);
								let t478: R<1> = R([vandq_u32(t467[0], t477[0])]);
								if any(&t478) {
									let t479: R<1>;
									let t480 = bits(&t478);
									if t480.count_ones() <= 2 {
										let t481 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t482 = [0u32; 8];
										let mut t483 = t480;
										while t483 != 0 {
											let j = t483.trailing_zeros() as usize;
											t483 &= t483 - 1;
											let t484 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t481[j]);
											t482[j] = t484;
										}
										t479 = core::mem::transmute::<[u32; 8], R<1>>(t482);
									} else {
										t479 = i13a2fef9f00fbee4(l, lid0, t478, x16, x64);
									}
									let t485: R<1> = R([vaddq_u32(x62[0], t479[0])]);
									x62 = R([vbslq_u32(t478[0], t485[0], x62[0])]);
									let t486: R<1>;
									let t487 = bits(&t478);
									if t487.count_ones() <= 2 {
										let t488 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t489 = [0u32; 8];
										let mut t490 = t487;
										while t490 != 0 {
											let j = t490.trailing_zeros() as usize;
											t490 &= t490 - 1;
											let t491 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t488[j]);
											t489[j] = t491;
										}
										t486 = core::mem::transmute::<[u32; 8], R<1>>(t489);
									} else {
										t486 = i13a2fef9f00fbee4(l, lid0, t478, x16, x64);
									}
									let t492: R<1> = R([t486[0]]);
									let t493 = x22 + cat_w(t492, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t493[r], x22[r])));
								}
							}
							let t494: R<1> = R([vandq_u32(t444[0], live[0])]);
							let t495 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t496: R<1> = R([vandq_u32(t403[0], live[0])]);
					let t497 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t498 = live;
				loop {
					let t499 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t498 = R([vandq_u32(t498[0], t499[0])]);
					if !any(&t498) { break; }
					let mut t500 = Z1;
					let t501: R<1>;
					let t502 = bits(&t498);
					if t502.count_ones() <= 2 {
						let mut t503 = [0u32; 8];
						let mut t504 = t502;
						while t504 != 0 {
							let j = t504.trailing_zeros() as usize;
							t504 &= t504 - 1;
							let t505 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t503[j] = vgetq_lane_u32::<0>(t505[0]);
						}
						t501 = core::mem::transmute::<[u32; 8], R<1>>(t503);
					} else {
						t501 = i266138b07be78a8d(l, lid0, t498, x11, x14, x15, x65, x17, x18);
					}
					let t506 = splat(4294967295u32);
					let t507: R<1> = R([vceqq_u32(t501[0], t506[0])]);
					let t508: R<1> = R([vbicq_u32(t498[0], t507[0])]);
					let mut t509: R<1> = t507;
					if any(&t508) {
						let t510: R<1>;
						let t511 = bits(&t508);
						if t511.count_ones() <= 2 {
							let mut t512 = [0u32; 8];
							let mut t513 = t511;
							while t513 != 0 {
								let j = t513.trailing_zeros() as usize;
								t513 &= t513 - 1;
								let t514 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t512[j] = vgetq_lane_u32::<0>(t514[0]);
							}
							t510 = core::mem::transmute::<[u32; 8], R<1>>(t512);
						} else {
							t510 = iac4933a38f1421b1(l, lid0, t508, x11, x14, x15, x65, x17);
						}
						let t515: R<1> = R([vmvnq_u32(t510[0])]);
						t509 = R([vbslq_u32(t508[0], t515[0], t509[0])]);
					}
					let t516: R<1> = R([vandq_u32(t498[0], t509[0])]);
					if any(&t516) {
						t500 = R([vorrq_u32(t500[0], t516[0])]);
					}
					let t517: R<1> = R([vbicq_u32(vandq_u32(t498[0], live[0]), t500[0])]);
					if any(&t517) {
						let t518 = splat(1610612736u32);
						let t519: R<1> = R([vorrq_u32(t518[0], x24[0])]);
						let t520: R<1>;
						let t521 = bits(&t517);
						if t521.count_ones() <= 2 {
							let mut t522 = [0u32; 8];
							let mut t523 = t521;
							while t523 != 0 {
								let j = t523.trailing_zeros() as usize;
								t523 &= t523 - 1;
								let t524 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t522[j] = t524;
							}
							t520 = core::mem::transmute::<[u32; 8], R<1>>(t522);
						} else {
							let t525 = ida1ddee9d697f8f3(l, lid0, t517, x15, x65, 3u32);
							t520 = splat(t525);
						}
						let t526 = words1(t520);
						stj_u32(t517, t519, |j| (x15 as *mut u8).add(t526[j] as usize * 1));
						let t527 = x24;
						x24 = R([vsubq_u32(x24[0], t517[0])]);
					}
					let t528: R<1> = R([vandq_u32(t498[0], live[0])]);
					let t529 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t530 = bits(&live);
				if t530 != 0 {
				    let j = 31 - t530.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x24)[j]);
				}
				x66 = 0u32;
				let mut t531 = live;
				loop {
					let t532 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t531 = R([vandq_u32(t531[0], t532[0])]);
					if !any(&t531) { break; }
					let mut t533 = Z1;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t534: R<1>;
						let t535 = bits(&t531);
						if t535.count_ones() <= 2 {
							let mut t536 = [0u32; 8];
							let mut t537 = t535;
							while t537 != 0 {
								let j = t537.trailing_zeros() as usize;
								t537 &= t537 - 1;
								let t538 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t536[j] = vgetq_lane_u32::<0>(t538[0]);
							}
							t534 = core::mem::transmute::<[u32; 8], R<1>>(t536);
						} else {
							t534 = i266138b07be78a8d(l, lid0, t531, x11, x14, x15, x68, x17, x18);
						}
						let t539 = splat(x66);
						let t540: R<1> = R([vceqq_u32(t534[0], t539[0])]);
						let t541: R<1> = R([vandq_u32(t531[0], t540[0])]);
						let mut t542: R<1> = t540;
						if any(&t541) {
							let t543: R<1>;
							let t544 = bits(&t541);
							if t544.count_ones() <= 2 {
								let mut t545 = [0u32; 8];
								let mut t546 = t544;
								while t546 != 0 {
									let j = t546.trailing_zeros() as usize;
									t546 &= t546 - 1;
									let t547 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t545[j] = vgetq_lane_u32::<0>(t547[0]);
								}
								t543 = core::mem::transmute::<[u32; 8], R<1>>(t545);
							} else {
								t543 = iac4933a38f1421b1(l, lid0, t541, x11, x14, x15, x68, x17);
							}
							let t548: R<1> = R([vmvnq_u32(t543[0])]);
							t542 = R([vbslq_u32(t541[0], t548[0], t542[0])]);
						}
						let t549: R<1> = R([vandq_u32(t531[0], t542[0])]);
						{
							let t550 = x67;
							x67 = R([vsubq_u32(x67[0], t549[0])]);
						}
						let t551 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t552: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t553: R<1> = R([vandq_u32(t531[0], t552[0])]);
					if any(&t553) {
						t533 = R([vorrq_u32(t533[0], t553[0])]);
					}
					let t554: R<1> = R([vbicq_u32(vandq_u32(t531[0], live[0]), t533[0])]);
					if any(&t554) {
						let t555: R<2>;
						let t556 = bits(&t554);
						if t556.count_ones() <= 2 {
							let mut t557 = [0u32; 16];
							let mut t558 = t556;
							while t558 != 0 {
								let j = t558.trailing_zeros() as usize;
								t558 &= t558 - 1;
								let t559: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t560 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t559);
								let t561: u64 = t560 as usize as u64;
								t557[j] = t561 as u32;
								t557[8 + j] = (t561 >> 32) as u32;
							}
							t555 = core::mem::transmute::<[u32; 16], R<2>>(t557);
						} else {
							let t562: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t563 = i23fa898e87babca6(l, lid0, t554, arg0, t562);
							t555 = splat64(t563 as usize as u64);
						}
						x69 = i5e3ec8b09dba24e5(l, lid0, t554, t555, x67);
						let t564 = splat(4294967295u32);
						let t565: R<1> = R([vceqq_u32(x69[0], t564[0])]);
						let mut t566 = Z1;
						let t567: R<1> = R([vandq_u32(t554[0], t565[0])]);
						let t568: R<1> = R([vbicq_u32(t554[0], t565[0])]);
						{
							let t569 = splat(268435455u32);
							t566 = R([vbslq_u32(t567[0], t569[0], t566[0])]);
						}
						{
							t566 = R([vbslq_u32(t568[0], x69[0], t566[0])]);
						}
						x70 = t566;
						x71 = 0u32;
						let mut t570 = t554;
						loop {
							let t571 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t570 = R([vandq_u32(t570[0], t571[0])]);
							if !any(&t570) { break; }
							let mut t572 = Z1;
							let t573: R<1>;
							let t574 = bits(&t570);
							if t574.count_ones() <= 2 {
								let mut t575 = [0u32; 8];
								let mut t576 = t574;
								while t576 != 0 {
									let j = t576.trailing_zeros() as usize;
									t576 &= t576 - 1;
									let t577 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t575[j] = vgetq_lane_u32::<0>(t577[0]);
								}
								t573 = core::mem::transmute::<[u32; 8], R<1>>(t575);
							} else {
								t573 = i266138b07be78a8d(l, lid0, t570, x11, x14, x15, x71, x17, x18);
							}
							let t578 = splat(x66);
							let t579: R<1> = R([vcneq_u32(t573[0], t578[0])]);
							let t580: R<1> = R([vbicq_u32(t570[0], t579[0])]);
							let mut t581: R<1> = t579;
							if any(&t580) {
								let t582: R<1>;
								let t583 = bits(&t580);
								if t583.count_ones() <= 2 {
									let mut t584 = [0u32; 8];
									let mut t585 = t583;
									while t585 != 0 {
										let j = t585.trailing_zeros() as usize;
										t585 &= t585 - 1;
										let t586 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t584[j] = vgetq_lane_u32::<0>(t586[0]);
									}
									t582 = core::mem::transmute::<[u32; 8], R<1>>(t584);
								} else {
									t582 = iac4933a38f1421b1(l, lid0, t580, x11, x14, x15, x71, x17);
								}
								t581 = R([vbslq_u32(t580[0], t582[0], t581[0])]);
							}
							let t587: R<1> = R([vandq_u32(t570[0], t581[0])]);
							if any(&t587) {
								t572 = R([vorrq_u32(t572[0], t587[0])]);
							}
							let t588: R<1> = R([vbicq_u32(vandq_u32(t570[0], live[0]), t572[0])]);
							if any(&t588) {
								let t589 = splat(1610612736u32);
								let t590: R<1> = R([vorrq_u32(t589[0], x70[0])]);
								let t591: R<1>;
								let t592 = bits(&t588);
								if t592.count_ones() <= 2 {
									let mut t593 = [0u32; 8];
									let mut t594 = t592;
									while t594 != 0 {
										let j = t594.trailing_zeros() as usize;
										t594 &= t594 - 1;
										let t595 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t593[j] = t595;
									}
									t591 = core::mem::transmute::<[u32; 8], R<1>>(t593);
								} else {
									let t596 = ida1ddee9d697f8f3(l, lid0, t588, x15, x71, 3u32);
									t591 = splat(t596);
								}
								let t597 = words1(t591);
								stj_u32(t588, t590, |j| (x15 as *mut u8).add(t597[j] as usize * 1));
								let t598 = splat(268435455u32);
								let t599: R<1> = R([vcneq_u32(x70[0], t598[0])]);
								let t600: R<1> = R([vandq_u32(t588[0], t599[0])]);
								{
									let t601 = x70;
									x70 = R([vsubq_u32(x70[0], t600[0])]);
									let t602 = x22 + splat64(1u64);
									let t603 = x22;
									x22 = R(core::array::from_fn(|r| vbslq_u32(t600[0], t602[r], x22[r])));
								}
							}
							let t604: R<1> = R([vandq_u32(t570[0], live[0])]);
							let t605 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t606: R<1> = R([vandq_u32(t531[0], live[0])]);
					let t607 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t608 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t609 = core::mem::transmute::<R<2>, [u32; 16]>(t608);
				let t610 = bits(&live);
				if t610 != 0 { let j = 31 - t610.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t609[8 + j] as u64) << 32 | t609[j] as u64); }
			}
		}
	}
}

/// `ukl_atomic_add`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f740536c8e71488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `rl_head`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f8c143ff36b8025(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2 = splat(4u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6: R<1>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j], 3u32);
				t10[j] = t12;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t6 = i5fc9e3d704c246fd(l, lid0, t5, x0, x1, 3u32);
		}
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t13 = splat(1u32);
		let t14: R<1> = R([vceqq_u32(x2[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		if any(&t15) {
			let t16: R<1>;
			let t17 = bits(&t15);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t20 = [0u32; 8];
				let mut t21 = t17;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
					t20[j] = t22;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				t16 = i5fc9e3d704c246fd(l, lid0, t15, x0, x1, 2u32);
			}
			res = R([vbslq_u32(t15[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t23 = splat(0i32 as u32);
			let t24: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x3[0]), vreinterpretq_s32_u32(t23[0]))]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
			if any(&t26) {
				let t28: R<1>;
				let t29 = bits(&t26);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t32 = [0u32; 8];
					let mut t33 = t29;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						let t34 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 3u32);
						t32[j] = t34;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t32);
				} else {
					t28 = i5fc9e3d704c246fd(l, lid0, t26, x0, x1, 3u32);
				}
				t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
			}
			if any(&t27) {
				let t35: R<1>;
				let t36 = bits(&t27);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t39 = [0u32; 8];
					let mut t40 = t36;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j], 2u32);
						t39[j] = t41;
					}
					t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
				} else {
					t35 = i5fc9e3d704c246fd(l, lid0, t27, x0, x1, 2u32);
				}
				t25 = R([vbslq_u32(t27[0], t35[0], t25[0])]);
			}
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6f93f05bd9060bb2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(172u64);
	let t3 = lda_u32(t2, live);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x1[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t1 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `ukl_stc_u32`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fa391d42788715d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `k0_total`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6fb247a44eee1e74(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_doc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ff23ecfa78ca21a(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 176] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 176] = [0u8; 176];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = ic5ea95a42490b92f(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 176]).read_unaligned();
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7027bd2a5f43b330(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i6f740536c8e71488(l, lid0, t1, x0, t2);
	}
}

