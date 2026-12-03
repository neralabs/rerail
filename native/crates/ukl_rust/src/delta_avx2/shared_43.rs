//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `intern_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if090407c2c649166(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x29: *const u8 = core::ptr::null();
	let mut x30: u32 = 0;
	let mut x31: u64 = 0;
	let mut x38: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let [mut x22, mut x23, mut x32, mut x35, mut x36, mut x37, mut x39, mut x40, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x55, mut x56, mut x33_0, mut x41_0, mut x42_0, mut x33_4, mut x33_8, mut x33_12, mut x33_16, mut x33_20, mut x33_24, mut x33_25, mut x33_26, mut x33_28] = [Z1; 31];
	let mut x34 = Z2;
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
	let t15 = i3b2b80f21a5d3b8d(l, lid0, splat(u32::MAX), arg0, arg1, arg2);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i2854445ffed4a333(l, lid0, splat(u32::MAX), t16);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned());
	x20 = ia4c1d4f3cd918378(l, lid0, splat(u32::MAX), t15.as_ptr());
	let t18 = i7a65648a5ac5d0ec(l, lid0, splat(u32::MAX), (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), x19.wrapping_sub(1u32));
	let t19 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t20 = i8b9f583bcaa74dcc(l, lid0, splat(u32::MAX), t17.as_ptr(), t18.as_ptr(), t19);
	let t21 = splat(4294967295u32);
	let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
	let mut t23 = Z1;
	let t24: R<1> = R([vmvnq_u32(t22[0])]);
	{
		let t25 = splat(x19);
		t23 = R([vbslq_u32(t22[0], t25[0], t23[0])]);
	}
	{
		let t26 = Z1;
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	x22 = t23;
	let t27 = splat(2u32);
	let t28: R<1> = R([vaddq_u32(x22[0], t27[0])]);
	let t29 = splat(2u32.wrapping_mul(x20));
	x23 = R([vaddq_u32(t28[0], t29[0])]);
	x24 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 0u32);
	x25 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 16u32);
	x26 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 24u32);
	let t30 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 48u32);
	x27 = t30.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
	x28 = arg8_x7.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x29 = arg8_x7.wrapping_add((3u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize);
	x30 = 0u32;
	let mut t31 = live;
	loop {
		let t32 = splat(x30);
		let t33: R<1> = R([vcltq_u32(t32[0], x23[0])]);
		t31 = R([vandq_u32(t31[0], t33[0])]);
		if !any(&t31) { break; }
		x31 = i7cf1c823bd3f8253(l, lid0, t31, t15.as_ptr(), x17, x22, x23, x30, x29, x9, x10, arg8);
		x30 = x31.wrapping_shr(32u64 as u32) as u32;
		let t34 = iota(x9);
		let t35 = splat(x31 as u32);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vandq_u32(t31[0], t36[0])]);
		let t39: R<1> = R([vbicq_u32(t31[0], t36[0])]);
		if any(&t38) {
			let mut t40: R<1>;
			if all(&t38) {
				let t41 = (x29 as *const u32).add(x9 as usize);
				t40 = R([vld1q_u32(t41.add(0))]);
			} else {
				let t42 = ix_on(t38, t34);
				let t43 = x29 as *const u32;
				let mut t44 = Z1;
				let t45 = words1(t42);
				t44 = ldj_u32(|j| t43.add(t45[j] as usize) as *const u8);
				t40 = t44;
			}
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t39[0], t21[0], t37[0])]);
		}
		x32 = t37;
		x33_24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_25 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x33_28 = t21;
		let t46: R<1> = R([vcneq_u32(x32[0], t21[0])]);
		let t47: R<1> = R([vandq_u32(t31[0], t46[0])]);
		if any(&t47) {
			let t48 = i1127fa15b5806003(l, lid0, t47, t15.as_ptr(), x17, x18, x22, x32);
			let t49 = iota(0u32);
			let t50 = ix_on(t47, t49);
			let t51 = ld_u32((t48.as_ptr() as *const u8) as *const u8, t50, 32);
			x33_0 = R([vbslq_u32(t47[0], t51[0], x33_0[0])]);
			let t52 = ix_on(t47, t49);
			let t53 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(4) as *const u8, t52, 32);
			x33_4 = R([vbslq_u32(t47[0], t53[0], x33_4[0])]);
			let t54 = ix_on(t47, t49);
			let t55 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(8) as *const u8, t54, 32);
			x33_8 = R([vbslq_u32(t47[0], t55[0], x33_8[0])]);
			let t56 = ix_on(t47, t49);
			let t57 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(12) as *const u8, t56, 32);
			x33_12 = R([vbslq_u32(t47[0], t57[0], x33_12[0])]);
			let t58 = ix_on(t47, t49);
			let t59 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(16) as *const u8, t58, 32);
			x33_16 = R([vbslq_u32(t47[0], t59[0], x33_16[0])]);
			let t60 = ix_on(t47, t49);
			let t61 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(20) as *const u8, t60, 32);
			x33_20 = R([vbslq_u32(t47[0], t61[0], x33_20[0])]);
			let t62 = ix_on(t47, t49);
			let t63 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(24) as *const u8, t62, 32);
			let t64: R<1> = R([vtstq_u32(t63[0], t63[0])]);
			x33_24 = R([vbslq_u32(t47[0], t64[0], x33_24[0])]);
			let t65 = ix_on(t47, t49);
			let t66 = ld_u8((t48.as_ptr() as *const u8).wrapping_add(25) as *const u8, t65, 32);
			let t67: R<1> = R([vtstq_u32(t66[0], t66[0])]);
			x33_25 = R([vbslq_u32(t47[0], t67[0], x33_25[0])]);
			let t68 = ix_on(t47, t49);
			let t69 = ld_u16((t48.as_ptr() as *const u8).wrapping_add(26) as *const u8, t68, 32);
			x33_26 = R([vbslq_u32(t47[0], t69[0], x33_26[0])]);
			let t70 = ix_on(t47, t49);
			let t71 = ld_u32((t48.as_ptr() as *const u8).wrapping_add(28) as *const u8, t70, 32);
			x33_28 = R([vbslq_u32(t47[0], t71[0], x33_28[0])]);
		}
		let mut t72 = Z2;
		let t73: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t74: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t73) {
			let mut t75 = [[0u8; 32]; 8];
			let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t80 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t83 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t75[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t76[j]); (t75[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t77[j]); (t75[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t78[j]); (t75[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t79[j]); (t75[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t80[j]); (t75[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t81[j]); (t75[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t82[j] != 0); (t75[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t83[j] != 0); (t75[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t84[j] as u16); (t75[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t85[j]); }
			let t86: R<2>;
			let t87 = bits(&t73);
			if t87.count_ones() <= 2 {
				let mut t88 = [0u32; 16];
				let mut t89 = t87;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = ((t75.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t91 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t90);
					t88[j] = vgetq_lane_u32::<0>(t91[0]);
					t88[8 + j] = vgetq_lane_u32::<0>(t91[1]);
				}
				t86 = core::mem::transmute::<[u32; 16], R<2>>(t88);
			} else {
				t86 = i1b2a03d73231b1bc(l, lid0, t73, t75.as_ptr() as *const u8, 0u32);
			}
			t72 = R(core::array::from_fn(|r| vbslq_u32(t73[0], t86[r], t72[r])));
		}
		{
			let t92 = splat64(0u64);
			t72 = R(core::array::from_fn(|r| vbslq_u32(t74[0], t92[r], t72[r])));
		}
		x34 = t72;
		let mut t93 = Z1;
		let t94: R<1> = R([vandq_u32(t31[0], x33_24[0])]);
		let t95: R<1> = R([vbicq_u32(t31[0], x33_24[0])]);
		if any(&t94) {
			let mut t96 = [[0u8; 32]; 8];
			let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t103 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t104 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t105 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t106 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t96[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t97[j]); (t96[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t98[j]); (t96[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t99[j]); (t96[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t100[j]); (t96[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t101[j]); (t96[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t102[j]); (t96[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t103[j] != 0); (t96[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t104[j] != 0); (t96[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t105[j] as u16); (t96[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t106[j]); }
			let t107: R<1>;
			let t108 = bits(&t94);
			if t108.count_ones() <= 2 {
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
				let mut t110 = [0u32; 8];
				let mut t111 = t108;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112: *const u8 = ((t96.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t113 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t112, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					t110[j] = vgetq_lane_u32::<0>(t113[0]);
				}
				t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t107 = ib1927813117edc68(l, lid0, t94, t17.as_ptr(), t96.as_ptr() as *const u8, 0u32, x34);
			}
			t93 = R([vbslq_u32(t94[0], t107[0], t93[0])]);
		}
		{
			t93 = R([vbslq_u32(t95[0], t21[0], t93[0])]);
		}
		x35 = t93;
		let t114: R<1> = R([vandq_u32(x33_24[0], x33_25[0])]);
		let t115: R<1> = R([vceqq_u32(x35[0], t21[0])]);
		x36 = R([vandq_u32(t114[0], t115[0])]);
		let mut t116 = Z1;
		let t117: R<1> = R([vandq_u32(t31[0], x36[0])]);
		let t118: R<1> = R([vbicq_u32(t31[0], x36[0])]);
		{
			t116 = R([vbslq_u32(t117[0], x32[0], t116[0])]);
		}
		{
			t116 = R([vbslq_u32(t118[0], t21[0], t116[0])]);
		}
		if ((x9.wrapping_mul(2u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t119 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32) as usize);
			let t120 = 2u32 as usize;
			stj_u32(t31, t116, |j| t119.add(j * t120) as *mut u8);
		} else {
			let t121: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t122 = words1(t121);
			stj_u32(t31, t116, |j| (arg8_x7 as *mut u32).add(t122[j] as usize) as *mut u8);
		}
		let t123: R<1> = R([x34[0]]);
		if ((x9.wrapping_mul(2u32).wrapping_add(1u32)) as u64) + 7 * ((2u32) as u64) <= u32::MAX as u64 {
			let t124 = (arg8_x7 as *mut u32).add(x9.wrapping_mul(2u32).wrapping_add(1u32) as usize);
			let t125 = 2u32 as usize;
			stj_u32(t31, t123, |j| t124.add(j * t125) as *mut u8);
		} else {
			let t126: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(2u32).wrapping_add(1u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(2u32))]);
			let t127 = words1(t126);
			stj_u32(t31, t123, |j| (arg8_x7 as *mut u32).add(t127[j] as usize) as *mut u8);
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		x37 = t21;
		x38 = 0u32;
		let mut t128 = t31;
		loop {
			let t129 = splat(x38);
			let t130: R<1> = R([vcgtq_u32(t34[0], t129[0])]);
			let t131: R<1> = R([vandq_u32(x36[0], t130[0])]);
			let t132: R<1> = R([vceqq_u32(x37[0], t21[0])]);
			let t133: R<1> = R([vandq_u32(t131[0], t132[0])]);
			t128 = R([vandq_u32(t128[0], t133[0])]);
			if !any(&t128) { break; }
			let mut t134 = splat(if (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
			if ((((arg8_x7.wrapping_add(((((2u32).wrapping_mul(x38)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (4294967295u32))) {
				let t135: R<1> = R([x34[0]]);
				let t136 = splat((arg8_x7.wrapping_add((2u32.wrapping_mul(x38).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				t134 = R([vceqq_u32(t136[0], t135[0])]);
			}
			let t137: R<1> = R([vandq_u32(t128[0], t134[0])]);
			let mut t138: R<1> = t134;
			if any(&t137) {
				let t139: u32 = (arg8_x7.wrapping_add((2u32.wrapping_mul(x38) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t140 = splat(t139);
				let t141 = i1127fa15b5806003(l, lid0, t137, t15.as_ptr(), x17, x18, x22, t140);
				let mut t142 = [[0u8; 32]; 8];
				let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t144 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t147 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t151 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t152 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t142[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t143[j]); (t142[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t144[j]); (t142[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t145[j]); (t142[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t146[j]); (t142[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t147[j]); (t142[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t148[j]); (t142[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t149[j] != 0); (t142[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t150[j] != 0); (t142[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t151[j] as u16); (t142[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t152[j]); }
				let t153: R<1>;
				let t154 = bits(&t137);
				if t154.count_ones() <= 2 {
					let mut t155 = [0u32; 8];
					let mut t156 = t154;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t158: *const u8 = ((t142.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t159 = id83049e4b6fbd206(l, lid0, splat(u32::MAX), t157, t158);
						t155[j] = if t159 { u32::MAX } else { 0 };
					}
					t153 = core::mem::transmute::<[u32; 8], R<1>>(t155);
				} else {
					t153 = if17d4af2348a5d8c(l, lid0, t137, t141.as_ptr() as *const u8, 0u32, t142.as_ptr() as *const u8, 0u32);
				}
				t138 = R([vbslq_u32(t137[0], t153[0], t138[0])]);
			}
			let t160: R<1> = R([vandq_u32(t128[0], t138[0])]);
			{
				let t161 = splat(x38);
				x37 = R([vbslq_u32(t160[0], t161[0], x37[0])]);
			}
			let t162: R<1> = R([vandq_u32(t128[0], live[0])]);
			let t163 = x38;
			x38 = x38.wrapping_add(1u32);
		}
		let t164: R<1> = R([vceqq_u32(x37[0], t21[0])]);
		x39 = R([vandq_u32(x36[0], t164[0])]);
		let mut t165 = Z1;
		let t166: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t167: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		if any(&t166) {
			let mut t168 = [[0u8; 32]; 8];
			let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
			let t170 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
			let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
			let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
			let t173 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
			let t174 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
			let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
			let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
			let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
			let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
			for j in 0..8 { (t168[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t169[j]); (t168[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t170[j]); (t168[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t171[j]); (t168[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t172[j]); (t168[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t173[j]); (t168[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t174[j]); (t168[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t175[j] != 0); (t168[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t176[j] != 0); (t168[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t177[j] as u16); (t168[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t178[j]); }
			let t179: R<1>;
			let t180 = bits(&t166);
			if t180.count_ones() <= 2 {
				let mut t181 = [0u32; 8];
				let mut t182 = t180;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = ((t168.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
					let t184 = i4e49c56be9947465(l, lid0, t183);
					t181[j] = vgetq_lane_u32::<0>(t184[0]);
				}
				t179 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t179 = i9b26401d099d4eb7(l, lid0, t166, t168.as_ptr() as *const u8, 0u32);
			}
			t165 = R([vbslq_u32(t166[0], t179[0], t165[0])]);
		}
		{
			let t185 = Z1;
			t165 = R([vbslq_u32(t167[0], t185[0], t165[0])]);
		}
		x40 = t165;
		let mut t186 = Z1;
		let t187: R<1> = R([vandq_u32(t31[0], x39[0])]);
		let t188: R<1> = R([vbicq_u32(t31[0], x39[0])]);
		{
			let t189 = splat(1u32);
			t186 = R([vbslq_u32(t187[0], t189[0], t186[0])]);
		}
		{
			let t190 = Z1;
			t186 = R([vbslq_u32(t188[0], t190[0], t186[0])]);
		}
		let t191 = ib959f363e7329cc2(l, lid0, t31, t186, x9, x10, arg8);
		let t192 = iota(0u32);
		let t193 = ix_on(t31, t192);
		x41_0 = ld_u32((t191.as_ptr() as *const u8) as *const u8, t193, 8);
		let t194 = ib959f363e7329cc2(l, lid0, t31, x40, x9, x10, arg8);
		let t195 = ix_on(t31, t192);
		x42_0 = ld_u32((t194.as_ptr() as *const u8) as *const u8, t195, 8);
		let t196: R<1>;
		let t197 = bits(&t31);
		if t197.count_ones() <= 2 {
			let mut t198 = [0u32; 8];
			let mut t199 = t197;
			while t199 != 0 {
				let j = t199.trailing_zeros() as usize;
				t199 &= t199 - 1;
				let t200 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 32u32);
				t198[j] = t200;
			}
			t196 = core::mem::transmute::<[u32; 8], R<1>>(t198);
		} else {
			let t201 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 32u32);
			t196 = splat(t201);
		}
		x43 = t196;
		let t202: R<1>;
		let t203 = bits(&t31);
		if t203.count_ones() <= 2 {
			let mut t204 = [0u32; 8];
			let mut t205 = t203;
			while t205 != 0 {
				let j = t205.trailing_zeros() as usize;
				t205 &= t205 - 1;
				let t206 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 40u32);
				t204[j] = t206;
			}
			t202 = core::mem::transmute::<[u32; 8], R<1>>(t204);
		} else {
			let t207 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 40u32);
			t202 = splat(t207);
		}
		x44 = t202;
		let t208: R<1>;
		let t209 = bits(&t31);
		if t209.count_ones() <= 2 {
			let mut t210 = [0u32; 8];
			let mut t211 = t209;
			while t211 != 0 {
				let j = t211.trailing_zeros() as usize;
				t211 &= t211 - 1;
				let t212 = ib4824771414547f4(l, lid0, splat(u32::MAX), t17.as_ptr(), 56u32);
				t210[j] = t212;
			}
			t208 = core::mem::transmute::<[u32; 8], R<1>>(t210);
		} else {
			let t213 = ib4824771414547f4(l, lid0, t31, t17.as_ptr(), 56u32);
			t208 = splat(t213);
		}
		x45 = t208;
		let t214: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
		let t215 = splat(x25);
		let t216: R<1> = R([vcltq_u32(t214[0], t215[0])]);
		let t217: R<1> = R([vandq_u32(x39[0], t216[0])]);
		let t218: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
		let t219: R<1> = R([vaddq_u32(t218[0], x40[0])]);
		let t220 = splat(x26);
		let t221: R<1> = R([vcleq_u32(t219[0], t220[0])]);
		let t222: R<1> = R([vandq_u32(t217[0], t221[0])]);
		let t223: R<1> = R([vaddq_u32(x45[0], x41_0[0])]);
		let t224 = splat(x27);
		let t225: R<1> = R([vcltq_u32(t223[0], t224[0])]);
		x46 = R([vandq_u32(t222[0], t225[0])]);
		x47 = t21;
		let t226: R<1> = R([vandq_u32(t31[0], x46[0])]);
		if any(&t226) {
			let t227: R<1>;
			let t228 = bits(&t226);
			if t228.count_ones() <= 2 {
				let mut t229 = [0u32; 8];
				let mut t230 = t228;
				while t230 != 0 {
					let j = t230.trailing_zeros() as usize;
					t230 &= t230 - 1;
					let t231 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 88u32, 1u32);
					t229[j] = t231;
				}
				t227 = core::mem::transmute::<[u32; 8], R<1>>(t229);
			} else {
				let t232 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 88u32, 1u32);
				t227 = splat(t232);
			}
			let t233: R<1> = R([vaddq_u32(t227[0], x44[0])]);
			x48 = R([vaddq_u32(t233[0], x42_0[0])]);
			x49 = x33_8;
			let mut t234 = t226;
			loop {
				let mut t235 = [[0u8; 32]; 8];
				let t236 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t237 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t238 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t239 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t244 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t245 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t235[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t236[j]); (t235[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t237[j]); (t235[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t238[j]); (t235[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t239[j]); (t235[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t240[j]); (t235[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t241[j]); (t235[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t242[j] != 0); (t235[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t243[j] != 0); (t235[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t244[j] as u16); (t235[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t245[j]); }
				let t246 = t235.as_ptr() as *const u8;
				let t247 = ib57779e0cfac104c(l, lid0, t234, t246, 0u32, &mut x49, &mut x50);
				x51 = R([vbslq_u32(t234[0], t247[0], x51[0])]);
				let t248 = Z1;
				let t249: R<1> = R([vcneq_u32(t247[0], t248[0])]);
				let t250: R<1> = R([vcneq_u32(x51[0], t21[0])]);
				let t251: R<1> = R([vandq_u32(t249[0], t250[0])]);
				t234 = R([vandq_u32(t234[0], t251[0])]);
				if !any(&t234) { break; }
				x52 = 0u32;
				let mut t252 = t234;
				loop {
					let t253 = splat(x52);
					let t254: R<1> = R([vcltq_u32(t253[0], x51[0])]);
					t252 = R([vandq_u32(t252[0], t254[0])]);
					if !any(&t252) { break; }
					let t255: R<1> = R([vshlq_u32(x50[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x52) & 31) as i32)))]);
					let t256: R<1> = R([vandq_u32(t255[0], vdupq_n_u32(255))]);
					let t257 = x48;
					x48 = R([vsubq_u32(x48[0], t252[0])]);
					let t258 = words1(t257);
					stj_u8(t252, t256, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t258[j] as usize * 1));
					let t259: R<1> = R([vandq_u32(t252[0], live[0])]);
					let t260 = x52;
					x52 = x52.wrapping_add(1u32);
				}
			}
			let t261: R<1> = R([vaddq_u32(x44[0], x42_0[0])]);
			let t262: R<1> = R([vaddq_u32(t261[0], x40[0])]);
			let t263: R<1>;
			let t264 = bits(&t226);
			if t264.count_ones() <= 2 {
				let mut t265 = [0u32; 8];
				let mut t266 = t264;
				while t266 != 0 {
					let j = t266.trailing_zeros() as usize;
					t266 &= t266 - 1;
					let t267 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 64u32, 8u32);
					t265[j] = t267;
				}
				t263 = core::mem::transmute::<[u32; 8], R<1>>(t265);
			} else {
				let t268 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 64u32, 8u32);
				t263 = splat(t268);
			}
			let t269: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t270 = splat(8u32);
			let t271: R<1> = R([vmulq_u32(t270[0], t269[0])]);
			let t272: R<1> = R([vaddq_u32(t263[0], t271[0])]);
			let t273 = cat_w(lo(t262), Z1);
			let t274 = words1(t272);
			stj_u64(t226, t273, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t274[j] as usize * 1));
			let t275: R<1>;
			let t276 = bits(&t226);
			if t276.count_ones() <= 2 {
				let mut t277 = [0u32; 8];
				let mut t278 = t276;
				while t278 != 0 {
					let j = t278.trailing_zeros() as usize;
					t278 &= t278 - 1;
					let t279 = if4f8b1f886891105(l, lid0, splat(u32::MAX), t17.as_ptr(), 72u32, 8u32);
					t277[j] = t279;
				}
				t275 = core::mem::transmute::<[u32; 8], R<1>>(t277);
			} else {
				let t280 = if4f8b1f886891105(l, lid0, t226, t17.as_ptr(), 72u32, 8u32);
				t275 = splat(t280);
			}
			let t281: R<1> = R([vaddq_u32(x43[0], x41_0[0])]);
			let t282: R<1> = R([vmulq_u32(t270[0], t281[0])]);
			let t283: R<1> = R([vaddq_u32(t275[0], t282[0])]);
			let t284 = words1(t283);
			stj_u64(t226, x34, |j| ((t17.as_ptr() as *const *const u8).read_unaligned() as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(x24);
			let t286: R<1> = R([vaddq_u32(t285[0], x43[0])]);
			let t287: R<1> = R([vaddq_u32(t286[0], x41_0[0])]);
			x47 = R([vbslq_u32(t226[0], t287[0], x47[0])]);
		}
		let t288 = (x28 as *mut u32).add(x9 as usize);
		if all(&t31) {
			vst1q_u32(t288.add(0), x47[0]);
		} else {
			stj_u32(t31, x47, |j| t288.add(j) as *mut u8);
		}
		let mut t289 = Z1;
		let t290: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t291: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			let t292 = splat(1u32);
			t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
		}
		{
			let t293 = Z1;
			t289 = R([vbslq_u32(t291[0], t293[0], t289[0])]);
		}
		x53 = i6223205258cc3a4b(l, lid0, t31, t289, x9, x10, arg8);
		let mut t294 = Z1;
		let t295: R<1> = R([vandq_u32(t31[0], x46[0])]);
		let t296: R<1> = R([vbicq_u32(t31[0], x46[0])]);
		{
			t294 = R([vbslq_u32(t295[0], x40[0], t294[0])]);
		}
		{
			let t297 = Z1;
			t294 = R([vbslq_u32(t296[0], t297[0], t294[0])]);
		}
		x54 = i6223205258cc3a4b(l, lid0, t31, t294, x9, x10, arg8);
		i1524a186ede64168(l, lid0, t31);
		let t298 = Z1;
		let t299: R<1> = R([vceqq_u32(t34[0], t298[0])]);
		let t300: R<1> = R([vandq_u32(t31[0], t299[0])]);
		{
			let t301 = bits(&t300);
			let t302 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
			let t303 = core::mem::transmute::<R<1>, [u32; 8]>(x45);
			let t304 = core::mem::transmute::<R<1>, [u32; 8]>(x44);
			let mut t305 = t301;
			while t305 != 0 {
				let j = t305.trailing_zeros() as usize;
				t305 &= t305 - 1;
				i3246a152ca54efa6(l, lid0, t17.as_ptr(), x24, t302[j], x53, t303[j], t304[j], x54);
			}
		}
		i1524a186ede64168(l, lid0, t31);
		let t306: R<1> = R([vcneq_u32(x33_28[0], t21[0])]);
		let t307: R<1> = R([vandq_u32(x33_24[0], t306[0])]);
		let t308: R<1> = R([vandq_u32(t31[0], t307[0])]);
		if any(&t308) {
			x55 = x35;
			let t309: R<1> = R([vmvnq_u32(x33_25[0])]);
			let t310: R<1> = R([vceqq_u32(x35[0], t21[0])]);
			let t311: R<1> = R([vandq_u32(t309[0], t310[0])]);
			let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
			if any(&t312) {
				let mut t313 = [[0u8; 32]; 8];
				let t314 = core::mem::transmute::<R<1>, [u32; 8]>(x33_0);
				let t315 = core::mem::transmute::<R<1>, [u32; 8]>(x33_4);
				let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x33_8);
				let t317 = core::mem::transmute::<R<1>, [u32; 8]>(x33_12);
				let t318 = core::mem::transmute::<R<1>, [u32; 8]>(x33_16);
				let t319 = core::mem::transmute::<R<1>, [u32; 8]>(x33_20);
				let t320 = core::mem::transmute::<R<1>, [u32; 8]>(x33_24);
				let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x33_25);
				let t322 = core::mem::transmute::<R<1>, [u32; 8]>(x33_26);
				let t323 = core::mem::transmute::<R<1>, [u32; 8]>(x33_28);
				for j in 0..8 { (t313[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t314[j]); (t313[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t315[j]); (t313[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t316[j]); (t313[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t317[j]); (t313[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t318[j]); (t313[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t319[j]); (t313[j].as_mut_ptr().add(24) as *mut bool).write_unaligned(t320[j] != 0); (t313[j].as_mut_ptr().add(25) as *mut bool).write_unaligned(t321[j] != 0); (t313[j].as_mut_ptr().add(26) as *mut u16).write_unaligned(t322[j] as u16); (t313[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t323[j]); }
				let t324: R<1>;
				let t325 = bits(&t312);
				if t325.count_ones() <= 2 {
					let t326 = core::mem::transmute::<R<2>, [u32; 16]>(x34);
					let mut t327 = [0u32; 8];
					let mut t328 = t325;
					while t328 != 0 {
						let j = t328.trailing_zeros() as usize;
						t328 &= t328 - 1;
						let t329: *const u8 = ((t313.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32));
						let t330 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t17.as_ptr(), t329, (t326[8 + j] as u64) << 32 | t326[j] as u64);
						t327[j] = vgetq_lane_u32::<0>(t330[0]);
					}
					t324 = core::mem::transmute::<[u32; 8], R<1>>(t327);
				} else {
					t324 = ib1927813117edc68(l, lid0, t312, t17.as_ptr(), t313.as_ptr() as *const u8, 0u32, x34);
				}
				x56 = t324;
				let t331: R<1> = R([vcneq_u32(x56[0], t21[0])]);
				let t332 = splat(x24);
				let t333: R<1> = R([vaddq_u32(t332[0], x43[0])]);
				let t334: R<1> = R([vaddq_u32(t333[0], x41_0[0])]);
				let t335: R<1> = R([vcltq_u32(x56[0], t334[0])]);
				let t336: R<1> = R([vandq_u32(t331[0], t335[0])]);
				let mut t337 = Z1;
				let t338: R<1> = R([vandq_u32(t312[0], t336[0])]);
				let t339: R<1> = R([vbicq_u32(t312[0], t336[0])]);
				{
					t337 = R([vbslq_u32(t338[0], x56[0], t337[0])]);
				}
				{
					t337 = R([vbslq_u32(t339[0], t298[0], t337[0])]);
				}
				x55 = R([vbslq_u32(t312[0], t337[0], x55[0])]);
			}
			let t340: R<1> = R([vbicq_u32(t308[0], t311[0])]);
			if any(&t340) {
				let t341: R<1> = R([vandq_u32(t340[0], x39[0])]);
				{
					x55 = R([vbslq_u32(t341[0], x47[0], x55[0])]);
				}
				let t342: R<1> = R([vbicq_u32(t340[0], x39[0])]);
				if any(&t342) {
					let t343: R<1> = R([vandq_u32(t342[0], x36[0])]);
					if any(&t343) {
						let t344 = ix_on(t343, x37);
						let t345 = x28 as *const u32;
						let mut t346 = Z1;
						let t347 = words1(t344);
						t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
						x55 = R([vbslq_u32(t343[0], t346[0], x55[0])]);
					}
				}
			}
			let t348 = words1(x33_28);
			stj_u32(t308, x55, |j| (x17 as *mut u8).add(t348[j] as usize * 1));
		}
		i20df2760bcb5ce2d(l, lid0, t31);
		let t349: R<1> = R([vandq_u32(t31[0], live[0])]);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t350 = iota(x9);
		let t351 = Z1;
		let t352: R<1> = R([vceqq_u32(t350[0], t351[0])]);
		let t353: R<1> = R([vandq_u32(live[0], t352[0])]);
		{
			if any(&t353) { (arg5.wrapping_add(95u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(x20))); }
		}
	}
}

/// `enc_dict`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0995d2b912835fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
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
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x2_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = (t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned();
	x2_56 = (t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned();
	let mut t1: bool = a2;
	if !t1 {
		t1 = x1 < 2u32;
	}
	if t1 {
		let mut t2 = [0u8; 64];
		(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t2.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t2.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t2.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t2.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t2.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t2.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t2.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x3 = i8e8c8f05a0dfba13(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = i0923fb02808295b1(l, lid0, live, a0 as u64, x3);
	x5 = i0923fb02808295b1(l, lid0, live, x1 as u64, a3);
	if (((x4).wrapping_add(x5)) >= (a4)) {
		let mut t3 = [0u8; 64];
		(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
		(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
		(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
		(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
		(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
		(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
		(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
		(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
		(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
		(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
		(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
		(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
		(t3.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
		(t3.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
		res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t4 = [0u8; 64];
	(t4.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t4.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t4.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t4.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t4.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t4.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t4.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t4.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t4.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t4.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t4.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t4.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t4.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t4.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `st_counted`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0ed75b927b07bcc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `wv_list`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0fc942ef121545b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_parent`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1238c6aaf5a8fc7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = id8b8bfbcf8188c29(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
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

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if162fa5bd3aed520(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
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
	let t1 = i5f7ddcc6f233f9f8(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a2);
		let t7 = i4804dd4dc680e9c6(l, lid0, t3, t5, t6, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t7[r], t2[r])));
	}
	if any(&t4) {
		let t8 = i40203ab05b57a920(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t8[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `text_same`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if17d4af2348a5d8c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if580de80def9e568(l, lid0, live, x0b, x0i);
	let t1 = if580de80def9e568(l, lid0, live, x1b, x1i);
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t9 = i2f52beb2f64fcf7d(l, lid0, splat(u32::MAX), t8);
				t6[j] = t9 as u32;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = i35a69df8a2675193(l, lid0, t2, t0.as_ptr() as *const u8, 0u32);
		}
		x4 = t4;
		let t10: R<1>;
		let t11 = bits(&t2);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14: *const u8 = ((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t15 = i2f52beb2f64fcf7d(l, lid0, splat(u32::MAX), t14);
				t12[j] = t15 as u32;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t10 = i35a69df8a2675193(l, lid0, t2, t1.as_ptr() as *const u8, 0u32);
		}
		x5 = t10;
		let t16: R<1> = R([vcneq_u32(x4[0], x5[0])]);
		let t17: R<1> = R([vandq_u32(t2[0], t16[0])]);
		{
			let t18 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t18[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t19: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t19) {
			let t20 = splat(0i32 as u32);
			let t21: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x4[0]), vreinterpretq_s32_u32(t20[0]))]);
			let t22: R<1> = R([vandq_u32(t19[0], t21[0])]);
			{
				let t23 = splat((-1i32) as u32);
				let t24: R<1> = R([vceqq_u32(x4[0], t23[0])]);
				res = R([vbslq_u32(t22[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t22[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}

/// `clif_t_ld`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if247f00e12432f3f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x2[0]]);
	let t2 = cat_w(t0, Z1) + cat_w(t1, Z1);
	x4 = i6bed5d03545171b9(l, lid0, live, x0, t2, x3);
	let t3: R<2>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26bc68000b767d6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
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
	let t7: R<1> = R([vandq_u32(t6[0], live[0])]);
	if any(&t7) {
		let t8 = splat(1u32);
		let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
		let t10 = x1;
		x1 = t9;
	}
	let t11: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t12: R<1> = R([vandq_u32(t11[0], live[0])]);
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14: R<1> = R([vcltq_u32(x1[0], x2[0])]);
		t13 = R([vandq_u32(t13[0], t14[0])]);
		if !any(&t13) { break; }
		let t15: R<1> = R([x1[0]]);
		let t16 = x0 + cat_w(t15, Z1);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18: R<1> = R([vsubq_u32(x4[0], t17[0])]);
		let t19 = splat(10u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let mut t21 = Z1;
		let t22: R<1> = R([vandq_u32(t13[0], t20[0])]);
		let t23: R<1> = R([vbicq_u32(t13[0], t20[0])]);
		{
			let t24: R<1> = R([vsubq_u32(x4[0], t17[0])]);
			t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
		}
		{
			let t25 = splat(32u32);
			let t26: R<1> = R([vorrq_u32(x4[0], t25[0])]);
			let t27 = splat(97u32);
			let t28: R<1> = R([vsubq_u32(t26[0], t27[0])]);
			let t29 = splat(6u32);
			let t30: R<1> = R([vcltq_u32(t28[0], t29[0])]);
			let mut t31 = Z1;
			let t32: R<1> = R([vandq_u32(t23[0], t30[0])]);
			let t33: R<1> = R([vbicq_u32(t23[0], t30[0])]);
			{
				let t34: R<1> = R([vorrq_u32(x4[0], t25[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], t27[0])]);
				let t36: R<1> = R([vaddq_u32(t35[0], t19[0])]);
				t31 = R([vbslq_u32(t32[0], t36[0], t31[0])]);
			}
			{
				let t37 = splat(16u32);
				t31 = R([vbslq_u32(t33[0], t37[0], t31[0])]);
			}
			t21 = R([vbslq_u32(t23[0], t31[0], t21[0])]);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39: R<1> = R([vceqq_u32(x5[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(t39[0], t13[0])]);
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t41[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t42: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<1> = R([x5[0]]);
			let t45 = t43 + cat_w(t44, Z1);
			x3 = R(core::array::from_fn(|r| vbslq_u32(t13[0], t45[r], x3[r])));
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47: R<1> = R([vandq_u32(t46[0], t13[0])]);
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = R([vbslq_u32(t13[0], t48[0], res[0])]);
				live = R([vbicq_u32(live[0], t13[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t13[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
		let t52 = x1;
		x1 = t51;
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t53: R<1> = R([x3[0]]);
		res = R([vbslq_u32(live[0], t53[0], res[0])]);
		return res;
	}
	res
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if26cdcc4e3d9b057(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id7315d13f6bff8b2(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = splat64(x1 as usize as u64);
	let t3 = splat(x2);
	res = iee3a3e14b9716773(l, lid0, live, t1, t2, t3, t0);
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if298084b9426c423(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = i33913ec16f0e851f(l, lid0, live, x1);
		return res;
	}
	let t1 = ie713fe6cb41d6eb5(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b148b56e0cd067(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u64 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x3 = i1949ce74b563d1ed(l, lid0, live, x0, x1, 3u32);
	x4 = i232915115eac4db6(l, lid0, live, x0, x1, 4u32, x2.wrapping_shr(7u32 as u32));
	let t0 = ifdf990ae77f4e02b(l, lid0, live, x0, x1, x4, (x2 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32)).wrapping_mul(x3), 8u32);
	let t1 = i23d466352d98c3fc(l, lid0, live, x3);
	res = t0 & t1;
	return res;
}

/// `enc_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2bb1c37882e3a77(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `sk_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if322c36acae7367f(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(32u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x1[0], t0[0])]);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		t3 = R([vbslq_u32(t4[0], x1[0], t3[0])]);
	}
	{
		t3 = R([vbslq_u32(t5[0], t0[0], t3[0])]);
	}
	let t6: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t7 = splat(1u32);
	res = R([vsubq_u32(t6[0], t7[0])]);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if325f35c9109947f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i389452a28542088e(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = i8606449c724b172b(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i4e0b300a0bb2f78c(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = R([vbslq_u32(t2[0], t9[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32cc50cc3789836(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 8] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 88);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 88);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 8];
	let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x3_8);
	for j in 0..8 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32fd5c7eb1b1666(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x3);
	let t1 = i1dfa2587f22159a6(l, lid0, live, x0, x1, x2, t0, x4);
	let t2 = splat64(x1 as usize as u64);
	let t3 = i5fc9e3d704c246fd(l, lid0, live, t2, t1, 4u32);
	res = R([vandq_u32(t3[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `rel_seal`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34c62a603e7e2dc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iae1f517d99912b43(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `wave_filter_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if352d85262c0d3d9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `merge_seal_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if35e1a0d8dddc37a(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `consolidate_count_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if385bced4e495a9d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x16_0: *const u8 = core::ptr::null();
	let mut x16_24: u32 = 0;
	let mut x16_28: u32 = 0;
	let mut x16_32: u32 = 0;
	let mut x15_36: u32 = 0;
	let mut x22 = Z1;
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
	let t15 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	x15_36 = (t15.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, x15_36);
	x16_0 = (t17.as_ptr() as *const *const u8).read_unaligned();
	x16_24 = (t17.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x16_28 = (t17.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x16_32 = (t17.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		x21 = x9.wrapping_add(x13.wrapping_mul(64u32).wrapping_add(x20));
		let t18 = iota(x9.wrapping_add(x20));
		let t19 = splat(64u32);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		let t21 = iota(x21);
		let t22 = splat(x15_36);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
		let mut t25 = Z1;
		let t26: R<1> = R([vmvnq_u32(t24[0])]);
		if any(&t24) {
			let t27: R<1>;
			if (4u32) == 4u32 && ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
				let t28 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(8 * r))));
			} else {
				let mut t29 = Z1;
				if ((x21.wrapping_mul(4u32).wrapping_add(x16_24)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t24) {
					let t30 = (x16_0 as *const u8).add((x21.wrapping_mul(4u32).wrapping_add(x16_24) as usize) * 1);
					let t31 = (4u32 as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x21.wrapping_mul(4u32).wrapping_add(x16_24)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t33 = ix_on(t24, t32);
					t29 = ld_u32(x16_0 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			t25 = R([vbslq_u32(t24[0], t27[0], t25[0])]);
		}
		{
			let t34 = splat(0i32 as u32);
			t25 = R([vbslq_u32(t26[0], t34[0], t25[0])]);
		}
		x22 = t25;
		let t35 = splat(0i32 as u32);
		let t36: R<1> = R([vcneq_u32(x22[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		{
			let t39 = splat(1u32);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			let t40 = Z1;
			t37 = R([vbslq_u32(t38[0], t40[0], t37[0])]);
		}
		let t41 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t37, x9, x10, arg8);
		x18 = x18.wrapping_add(t41);
		let t42: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x22[0]), vreinterpretq_s32_u32(t35[0]))]);
		let mut t43 = Z1;
		let t44: R<1> = R([vmvnq_u32(t42[0])]);
		{
			let t45 = splat(1u32);
			t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
		}
		{
			let t46 = Z1;
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		let t47 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), t43, x9, x10, arg8);
		x19 = x19.wrapping_add(t47);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t48 = iota(x9);
		let t49 = Z1;
		let t50: R<1> = R([vceqq_u32(t48[0], t49[0])]);
		let t51: R<1> = R([vandq_u32(live[0], t50[0])]);
		{
			if any(&t51) { (x16_0.wrapping_add((x16_28.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x18); }
			if any(&t51) { (x16_0.wrapping_add((x16_32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(x19); }
		}
	}
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3dd915c981a8c52(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `phase_enckeys`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3efb7834012820c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x15, mut x16, mut x19] = [Z1; 8];
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x17, mut x13_0, mut x14_0, mut x13_8, mut x14_8] = [Z2; 10];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t1, 184);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_rem(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t5, 184);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
	let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
	x3 = R([vandq_u32(t8[0], vdupq_n_u32(1u32))]);
	let t9 = ix_on(live, t0);
	let t10 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(92u64 as usize) as *const u8, t9, 184);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t11x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t11y.as_mut_ptr().add(8 * r), t10[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	let t12: R<1> = R([vld1q_u32(t11x.as_ptr().add(0))]);
	x4 = R([vshlq_u32(t12[0], vdupq_n_s32(-1))]);
	let t13 = ic6469ea64ed99794(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x3);
	let t14 = splat(128u32);
	x6 = R([vmulq_u32(x2[0], t14[0])]);
	let t15 = iota(0u32);
	let t16 = ix_on(live, t15);
	let t17 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t16, 32);
	let t18: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	x7 = i64966da535ac2d9c(l, lid0, live, t17, t18);
	let t19: R<1> = R([vcgeq_u32(x6[0], x7[0])]);
	let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
	{
		live = R([vbicq_u32(live[0], t20[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		x8 = i1ce374d351124efc(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t21);
		let t22 = ix_on(live, t15);
		let t23 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t22, 32);
		let t24 = splat(1u32);
		let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
		let t26 = i1ce374d351124efc(l, lid0, live, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t25);
		let t27 = ix_on(live, t15);
		let t28 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t27, 32);
		x9 = i8173a8c2b63de0e2(l, lid0, live, x8, t26, t28);
		x10 = splat64(9223372036854775807i64 as u64);
		x11 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
		let t29: R<1> = R([vcgtq_u32(x6[0], t21[0])]);
		let mut t30 = Z2;
		let t31: R<1> = R([vandq_u32(live[0], t29[0])]);
		let t32: R<1> = R([vbicq_u32(live[0], t29[0])]);
		if any(&t31) {
			let t33: R<1> = R([vsubq_u32(x6[0], t24[0])]);
			let t34 = i1ce374d351124efc(l, lid0, t31, x0b, x0i, t13.as_ptr() as *const u8, 0u32, t33);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t31[0], t34[r], t30[r])));
		}
		{
			let t35 = splat64(0i64 as u64);
			t30 = R(core::array::from_fn(|r| vbslq_u32(t32[0], t35[r], t30[r])));
		}
		x12 = t30;
		let t36 = i657546445d0f8f16(l, lid0, live);
		x13_0 = splat64((t36.as_ptr() as *const u64).read_unaligned());
		x13_8 = splat64((t36.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		let t37 = i80c55c8148687ae7(l, lid0, live);
		x14_0 = splat64((t37.as_ptr() as *const u64).read_unaligned());
		x14_8 = splat64((t37.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
		x15 = t21;
		x16 = x6;
		let mut t38 = live;
		loop {
			let t39: R<1> = R([vcltq_u32(x16[0], x7[0])]);
			t38 = R([vandq_u32(t38[0], t39[0])]);
			if !any(&t38) { break; }
			x17 = i1ce374d351124efc(l, lid0, t38, x0b, x0i, t13.as_ptr() as *const u8, 0u32, x16);
			let t40 = lt64s(x17, x10);
			let mut t41 = Z2;
			let t42: R<1> = R([vandq_u32(t38[0], t40[0])]);
			let t43: R<1> = R([vbicq_u32(t38[0], t40[0])]);
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t42[0], x17[r], t41[r])));
			}
			{
				t41 = R(core::array::from_fn(|r| vbslq_u32(t43[0], x10[r], t41[r])));
			}
			x10 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t41[r], x10[r])));
			let t44 = lt64s(x11, x17);
			let mut t45 = Z2;
			let t46: R<1> = R([vandq_u32(t38[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(t38[0], t44[0])]);
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t46[0], x17[r], t45[r])));
			}
			{
				t45 = R(core::array::from_fn(|r| vbslq_u32(t47[0], x11[r], t45[r])));
			}
			x11 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t45[r], x11[r])));
			let t48: R<1> = R([vceqq_u32(x16[0], t21[0])]);
			let t49 = ne64(x17, x12);
			let t50: R<1> = R([vorrq_u32(t48[0], t49[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(t38[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(t38[0], t50[0])]);
			{
				t51 = R([vbslq_u32(t52[0], t24[0], t51[0])]);
			}
			{
				t51 = R([vbslq_u32(t53[0], t21[0], t51[0])]);
			}
			let t54: R<1> = R([vaddq_u32(x15[0], t51[0])]);
			x15 = R([vbslq_u32(t38[0], t54[0], x15[0])]);
			x12 = x17;
			let t55 = i07eca2b3f0d3f7ef(l, lid0, t38, x17, x8, x16, x9);
			let mut t56 = [[0u8; 16]; 8];
			let t57 = core::mem::transmute::<R<2>, [u32; 16]>(x13_0);
			let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x13_8);
			for j in 0..8 { (t56[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t57[8 + j] as u64) << 32 | t57[j] as u64); (t56[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64); }
			let t59 = iaa4a33f2b90f3199(l, lid0, t38, t56.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t38, t15);
			let t61 = ld_u64((t59.as_ptr() as *const u8) as *const u8, t60, 16);
			x13_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t61[r], x13_0[r])));
			let t62 = ix_on(t38, t15);
			let t63 = ld_u64((t59.as_ptr() as *const u8).wrapping_add(8) as *const u8, t62, 16);
			x13_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t63[r], x13_8[r])));
			let mut t64 = [[0u8; 16]; 8];
			let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x14_0);
			let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x14_8);
			for j in 0..8 { (t64[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t65[8 + j] as u64) << 32 | t65[j] as u64); (t64[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
			let t67 = i4d053d48d59f3043(l, lid0, t38, t64.as_ptr() as *const u8, 0u32, t55.as_ptr() as *const u8, 0u32);
			let t68 = ix_on(t38, t15);
			let t69 = ld_u64((t67.as_ptr() as *const u8) as *const u8, t68, 16);
			x14_0 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t69[r], x14_0[r])));
			let t70 = ix_on(t38, t15);
			let t71 = ld_u64((t67.as_ptr() as *const u8).wrapping_add(8) as *const u8, t70, 16);
			x14_8 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t71[r], x14_8[r])));
			let t72: R<1> = R([vandq_u32(t38[0], live[0])]);
			let t73: R<1> = R([vaddq_u32(x16[0], t24[0])]);
			let t74 = x16;
			x16 = t73;
		}
		x19 = i6b142eaf1d8bd264(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x4, x3, x2);
		let t75 = ix_on(live, t0);
		let t76 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t75, 184);
		let t77: R<1> = R([x19[0]]);
		let t78 = t76 + cat_w(t77, Z1);
		sta_u64(t78, live, x10);
		let t79 = ix_on(live, t0);
		let t80 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t79, 184);
		let t81 = splat(8u32);
		let t82: R<1> = R([vaddq_u32(x19[0], t81[0])]);
		let t83: R<1> = R([t82[0]]);
		let t84 = t80 + cat_w(t83, Z1);
		sta_u64(t84, live, x11);
		let t85 = ix_on(live, t0);
		let t86 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t85, 184);
		let t87 = splat(16u32);
		let t88: R<1> = R([vaddq_u32(x19[0], t87[0])]);
		let t89: R<1> = R([t88[0]]);
		let t90 = t86 + cat_w(t89, Z1);
		sta_u64(t90, live, x13_0);
		let t91 = ix_on(live, t0);
		let t92 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t91, 184);
		let t93 = splat(24u32);
		let t94: R<1> = R([vaddq_u32(x19[0], t93[0])]);
		let t95: R<1> = R([t94[0]]);
		let t96 = t92 + cat_w(t95, Z1);
		sta_u64(t96, live, x13_8);
		let t97 = ix_on(live, t0);
		let t98 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t97, 184);
		let t99 = splat(32u32);
		let t100: R<1> = R([vaddq_u32(x19[0], t99[0])]);
		let t101: R<1> = R([t100[0]]);
		let t102 = t98 + cat_w(t101, Z1);
		sta_u64(t102, live, x14_0);
		let t103 = ix_on(live, t0);
		let t104 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t103, 184);
		let t105 = splat(40u32);
		let t106: R<1> = R([vaddq_u32(x19[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t104 + cat_w(t107, Z1);
		sta_u64(t108, live, x14_8);
		let t109 = ix_on(live, t0);
		let t110 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t109, 184);
		let t111 = splat(56u32);
		let t112: R<1> = R([vaddq_u32(x19[0], t111[0])]);
		let t113: R<1> = R([t112[0]]);
		let t114 = t110 + cat_w(t113, Z1);
		sta_u32(t114, live, x15);
	}
}

/// `k0_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3f1a9374d8e26e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: i64, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(128u64 as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i0e2f8fc94ddb5f59(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i0e2f8fc94ddb5f59(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 136);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 136);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 136);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 136);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 136);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 136);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 136);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 136);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(t54);
				let mut t58 = t55;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, x5);
				}
			} else {
				let t59 = splat64(x5 as u64);
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, t59);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 136);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 136);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 136);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 136);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(64u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 136);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 136);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t84, 136);
		iaee5656c67a2d849(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 136);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(32u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 136));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 136);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 136));
}

/// `uglycl_op`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3f4c0877d9a70e0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = R([vaddq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 1u32 {
			res = R([vsubq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 2u32 {
			res = R([vmulq_u32(x1[0], x2[0])]);
			return res;
		}
		if t0 <= 3u32 {
			let t2 = Z1;
			let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
			let mut t4 = Z1;
			let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
			let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
			{
				t4 = R([vbslq_u32(t5[0], t2[0], t4[0])]);
			}
			{
				let mut t7x = [0u32; 8];
				let mut t7y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_div(t7y[j] as u32).unwrap_or(0) as u32; }
				let t8: R<1> = R([vld1q_u32(t7x.as_ptr().add(0))]);
				t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
			}
			res = t4;
			return res;
		}
		if t0 <= 4u32 {
			let t9 = Z1;
			let t10: R<1> = R([vceqq_u32(x2[0], t9[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(live[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(live[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], t9[0], t11[0])]);
			}
			{
				let mut t14x = [0u32; 8];
				let mut t14y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t14y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t14x[j] = (t14x[j] as u32).checked_div(t14y[j] as u32).unwrap_or(0) as u32; }
				let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
				let mut t16x = [0u32; 8];
				let mut t16y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t16x.as_mut_ptr().add(8 * r), x1[r]); vst1q_u32(t16y.as_mut_ptr().add(8 * r), x2[r]); }
				for j in 0..8 { t16x[j] = (t16x[j] as u32).checked_rem(t16y[j] as u32).unwrap_or(0) as u32; }
				let t17: R<1> = R([vld1q_u32(t16x.as_ptr().add(0))]);
				let t18: R<1> = R([vcneq_u32(t17[0], t9[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t13[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t13[0], t18[0])]);
				{
					let t22 = splat(1u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					t19 = R([vbslq_u32(t21[0], t9[0], t19[0])]);
				}
				let t23: R<1> = R([vaddq_u32(t15[0], t19[0])]);
				t11 = R([vbslq_u32(t13[0], t23[0], t11[0])]);
			}
			res = t11;
			return res;
		}
		if t0 <= 5u32 {
			let t24: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x1[0], t25[0])]);
			}
			{
				t25 = R([vbslq_u32(t27[0], x2[0], t25[0])]);
			}
			res = t25;
			return res;
		}
		if t0 <= 6u32 {
			let t28: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(live[0], t28[0])]);
			let t31: R<1> = R([vbicq_u32(live[0], t28[0])]);
			{
				t29 = R([vbslq_u32(t30[0], x1[0], t29[0])]);
			}
			{
				t29 = R([vbslq_u32(t31[0], x2[0], t29[0])]);
			}
			res = t29;
			return res;
		}
		if t0 <= 7u32 {
			let t32: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			let mut t33 = Z1;
			let t34: R<1> = R([vandq_u32(live[0], t32[0])]);
			let t35: R<1> = R([vbicq_u32(live[0], t32[0])]);
			{
				let t36 = splat(1u32);
				t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
			}
			{
				let t37 = Z1;
				t33 = R([vbslq_u32(t35[0], t37[0], t33[0])]);
			}
			res = t33;
			return res;
		}
		if t0 <= 8u32 {
			let t38: R<1> = R([vcleq_u32(x1[0], x2[0])]);
			let mut t39 = Z1;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			{
				let t42 = splat(1u32);
				t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
			}
			{
				let t43 = Z1;
				t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
			}
			res = t39;
			return res;
		}
		if t0 <= 9u32 {
			let t44: R<1> = R([vceqq_u32(x1[0], x2[0])]);
			let mut t45 = Z1;
			let t46: R<1> = R([vandq_u32(live[0], t44[0])]);
			let t47: R<1> = R([vbicq_u32(live[0], t44[0])]);
			{
				let t48 = splat(1u32);
				t45 = R([vbslq_u32(t46[0], t48[0], t45[0])]);
			}
			{
				let t49 = Z1;
				t45 = R([vbslq_u32(t47[0], t49[0], t45[0])]);
			}
			res = t45;
			return res;
		}
		if t0 <= 10u32 {
			let t50: R<1> = R([vcneq_u32(x1[0], x2[0])]);
			let mut t51 = Z1;
			let t52: R<1> = R([vandq_u32(live[0], t50[0])]);
			let t53: R<1> = R([vbicq_u32(live[0], t50[0])]);
			{
				let t54 = splat(1u32);
				t51 = R([vbslq_u32(t52[0], t54[0], t51[0])]);
			}
			{
				let t55 = Z1;
				t51 = R([vbslq_u32(t53[0], t55[0], t51[0])]);
			}
			res = t51;
			return res;
		}
		if t0 <= 11u32 {
			let t56: R<1> = R([vcgtq_u32(x1[0], x2[0])]);
			let mut t57 = Z1;
			let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
			let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
			{
				let t60 = splat(1u32);
				t57 = R([vbslq_u32(t58[0], t60[0], t57[0])]);
			}
			{
				let t61 = Z1;
				t57 = R([vbslq_u32(t59[0], t61[0], t57[0])]);
			}
			res = t57;
			return res;
		}
		if t0 <= 12u32 {
			let t62: R<1> = R([vcgeq_u32(x1[0], x2[0])]);
			let mut t63 = Z1;
			let t64: R<1> = R([vandq_u32(live[0], t62[0])]);
			let t65: R<1> = R([vbicq_u32(live[0], t62[0])]);
			{
				let t66 = splat(1u32);
				t63 = R([vbslq_u32(t64[0], t66[0], t63[0])]);
			}
			{
				let t67 = Z1;
				t63 = R([vbslq_u32(t65[0], t67[0], t63[0])]);
			}
			res = t63;
			return res;
		}
		if t0 <= 13u32 {
			let t68 = Z1;
			let t69: R<1> = R([vcneq_u32(x1[0], t68[0])]);
			let t70: R<1> = R([vcneq_u32(x2[0], t68[0])]);
			let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
			let mut t72 = Z1;
			let t73: R<1> = R([vandq_u32(live[0], t71[0])]);
			let t74: R<1> = R([vbicq_u32(live[0], t71[0])]);
			{
				let t75 = splat(1u32);
				t72 = R([vbslq_u32(t73[0], t75[0], t72[0])]);
			}
			{
				t72 = R([vbslq_u32(t74[0], t68[0], t72[0])]);
			}
			res = t72;
			return res;
		}
		if t0 <= 14u32 {
			let t76 = Z1;
			let t77: R<1> = R([vcneq_u32(x1[0], t76[0])]);
			let t78: R<1> = R([vcneq_u32(x2[0], t76[0])]);
			let t79: R<1> = R([vorrq_u32(t77[0], t78[0])]);
			let mut t80 = Z1;
			let t81: R<1> = R([vandq_u32(live[0], t79[0])]);
			let t82: R<1> = R([vbicq_u32(live[0], t79[0])]);
			{
				let t83 = splat(1u32);
				t80 = R([vbslq_u32(t81[0], t83[0], t80[0])]);
			}
			{
				t80 = R([vbslq_u32(t82[0], t76[0], t80[0])]);
			}
			res = t80;
			return res;
		}
		if t0 <= 15u32 {
			res = Z1;
			return res;
		}
	}
	res
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if45976d7e82444e8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if !(a0) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t0 = splat(a1);
	x2 = R([vsubq_u32(x1[0], t0[0])]);
	let t1 = splat64(a2 as usize as u64);
	let t2 = i2af5ae17bf97d19d(l, lid0, live, t1, x2);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t8 = [0u32; 8];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), a2, t7[j]);
				t8[j] = t10 as u32;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t5 = i04388703f7e34912(l, lid0, t3, t1, x2);
		}
		let t11 = splat(0i32 as u32);
		let t12: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t5[0]), vreinterpretq_s32_u32(t11[0]))]);
		t4 = R([vbslq_u32(t3[0], t12[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `ukl_reduce64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if46d1f2ab5c86547(l: &Launch, lid0: u32, x0: u32, x1: u64, x2: u64) -> u64 {
	let mut x3: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	if ((x0) == (0u32)) {
		res = x1.wrapping_add(x2);
		return res;
	}
	x3 = (x1 as i64) < (x2 as i64);
	let t0: u64;
	if ((x0) == (1u32)) {
		let t1: u64;
		if x3 {
			t1 = x1;
		} else {
			t1 = x2;
		}
		t0 = t1;
	} else {
		let t2: u64;
		if x3 {
			t2 = x2;
		} else {
			t2 = x1;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `probe_past`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if46f2e325768bb54(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, t4);
		let t8 = i40203ab05b57a920(l, lid0, t4, x1b, x1i, x2, t7);
		let t9 = x0 + splat64(192u64);
		let t10 = lda_u64(t9, t4);
		let t11 = ge64s(t8, t10);
		t5 = R([vbslq_u32(t4[0], t11[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `text_utf8`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a548d2324559dc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: &mut R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x0[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 1u32;
		return res;
	}
	let t3 = splat(2048u32);
	let t4: R<1> = R([vcltq_u32(x0[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		let t6: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t7 = splat(192u32);
		let t8: R<1> = R([vorrq_u32(t7[0], t6[0])]);
		let t9 = splat(63u32);
		let t10: R<1> = R([vandq_u32(x0[0], t9[0])]);
		let t11: R<1> = R([vorrq_u32(t0[0], t10[0])]);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t13: R<1> = R([vorrq_u32(t8[0], t12[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t13[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 2u32;
		return res;
	}
	let t14 = splat(65536u32);
	let t15: R<1> = R([vcltq_u32(x0[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(t15[0], live[0])]);
	if any(&t16) {
		let t17: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
		let t18 = splat(224u32);
		let t19: R<1> = R([vorrq_u32(t18[0], t17[0])]);
		let t20: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
		let t21 = splat(63u32);
		let t22: R<1> = R([vandq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vorrq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vshlq_u32(t23[0], vdupq_n_s32((8u32 & 31) as i32))]);
		let t25: R<1> = R([vorrq_u32(t19[0], t24[0])]);
		let t26: R<1> = R([vandq_u32(x0[0], t21[0])]);
		let t27: R<1> = R([vorrq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vshlq_u32(t27[0], vdupq_n_s32((16u32 & 31) as i32))]);
		let t29: R<1> = R([vorrq_u32(t25[0], t28[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t29[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		res = 3u32;
		return res;
	}
	let t30: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))]);
	let t31 = splat(240u32);
	let t32: R<1> = R([vorrq_u32(t31[0], t30[0])]);
	let t33: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))]);
	let t34 = splat(63u32);
	let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
	let t36: R<1> = R([vorrq_u32(t0[0], t35[0])]);
	let t37: R<1> = R([vshlq_u32(t36[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t38: R<1> = R([vorrq_u32(t32[0], t37[0])]);
	let t39: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))]);
	let t40: R<1> = R([vandq_u32(t39[0], t34[0])]);
	let t41: R<1> = R([vorrq_u32(t0[0], t40[0])]);
	let t42: R<1> = R([vshlq_u32(t41[0], vdupq_n_s32((16u32 & 31) as i32))]);
	let t43: R<1> = R([vorrq_u32(t38[0], t42[0])]);
	let t44: R<1> = R([vandq_u32(x0[0], t34[0])]);
	let t45: R<1> = R([vorrq_u32(t0[0], t44[0])]);
	let t46: R<1> = R([vshlq_u32(t45[0], vdupq_n_s32((24u32 & 31) as i32))]);
	let t47: R<1> = R([vorrq_u32(t43[0], t46[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	res = 4u32;
	return res;
}

/// `k0_free_count`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4a789fdf7d52a3e(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x2 = 0u32;
	x3 = (x0.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
	loop {
		let mut t0: bool = x3 != 0u32;
		if t0 {
			t0 = x2 < x1;
		}
		let mut t1: bool = t0;
		if t1 {
			t1 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 8u32;
		}
		if !t1 { break; }
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
		x3 = (x0.wrapping_add((x3.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	}
	res = x2;
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4b93a533f233704(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
		}
		res = t1;
		return res;
	}
	if ((a1) == (4u32)) {
		res = x2 == 3u32;
		return res;
	}
	res = x2 == 0u32;
	return res;
}

/// `house_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4d426973962cfca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4dfdfe503a36bd1(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(32u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_8 = i4ce8cec11fe88405(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(32u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	x2_12 = i1144b816ec9d5567(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `atoms_span`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4f8b1f886891105(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = a0.wrapping_add(x1);
	res = ((x3 & (!x2.wrapping_sub(1u32))) as i32).wrapping_add((a1.wrapping_add((x3 as u64) as usize) as *const i32).read_unaligned().wrapping_mul(x2 as i32)) as u32;
	return res;
}

/// `sk_few_remove`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4ff76c662f2ffb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4: R<1> = R([vandq_u32(t0[0], t3[0])]);
		if any(&t4) {
			t2 = R([vorrq_u32(t2[0], t4[0])]);
		}
		let t5: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
				live = R([vbicq_u32(live[0], t5[0])]);
			}
			let t7: R<1> = R([vbicq_u32(vandq_u32(t5[0], live[0]), t2[0])]);
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], res[r])));
				live = R([vbicq_u32(live[0], t7[0])]);
			}
		}
		let t10: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5578adcef783c68(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib1e659193659b360(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib1e659193659b360(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if567056383183118(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5718bfe1b5c8a0ec(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = icc415fb23895d727(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = i1ffe33dbef75b232(l, lid0, live, t0, x3);
	let t2 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t1, *((*x1)[t2 / 8].as_mut_ptr().add((t2 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `text_it`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if580de80def9e568(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x1_0);
	let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1_4);
	let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x1_8);
	let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x1_12);
	let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1_16);
	let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x1_20);
	let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `square_map_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if586444d27485466(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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

/// `wave_retract_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5a3c6d254cd4565(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iab5889ed5bddec01(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab5889ed5bddec01(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

