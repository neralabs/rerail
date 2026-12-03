//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c500be26f1ae448(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x37: *const u8 = core::ptr::null();
	let mut x38: *const u8 = core::ptr::null();
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x43: u32 = 0;
	let mut x45: u32 = 0;
	let mut x47: *const u8 = core::ptr::null();
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x60: u32 = 0;
	let mut x66: u32 = 0;
	let mut x69: u32 = 0;
	let mut x71: u32 = 0;
	let mut x78: u32 = 0;
	let mut x79: u32 = 0;
	let mut x81: u32 = 0;
	let mut x85: u32 = 0;
	let mut x87: u32 = 0;
	let mut x88: u32 = 0;
	let mut x90: u32 = 0;
	let mut x93: u32 = 0;
	let [mut x42, mut x46, mut x48, mut x49, mut x53, mut x54, mut x55, mut x56, mut x59, mut x61, mut x63, mut x64, mut x67, mut x68, mut x70, mut x72, mut x73, mut x74, mut x76, mut x77, mut x80, mut x82, mut x83, mut x84, mut x86, mut x89, mut x91, mut x92] = [Z1; 28];
	let [mut x44, mut x51, mut x62, mut x65, mut x75] = [Z2; 5];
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
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x39 = (arg2 as *const u32).read_unaligned();
		x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x41 = i6c8e98bfafafbb28(l, lid0, live, x37);
		let t12 = Z1;
		x42 = t12;
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i556270d6317fc0ac(l, lid0, live, arg1, t13, t14, 5u32, x40, 2u32);
		x44 = splat64(0u64);
		x45 = 0u32;
		loop {
			if !(x45 < x41) { break; }
			let t16 = i266138b07be78a8d(l, lid0, live, x33, x36, x37, x45, x39, x40);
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
						let t25 = ib7d9c12d4acb7c41(l, lid0, splat(u32::MAX), x33, x36, x37, x45, x39);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					t21 = ib7d9c12d4acb7c41(l, lid0, t19, x33, x36, x37, x45, x39);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x42;
				x42 = R([vsubq_u32(x42[0], t26[0])]);
			}
			let t28 = x45;
			x45 = x45.wrapping_add(1u32);
		}
		let t29 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i95883d5f5c3defea(l, lid0, live, t29);
		x46 = splat(t30);
		let t31: R<1> = R([vcgtq_u32(x42[0], t12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		let mut t33: R<1> = t31;
		if any(&t32) {
			let t34: R<1> = R([vaddq_u32(x46[0], x42[0])]);
			let t35 = splat(32u32);
			let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
			let t37 = splat(448u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = cat_w(lo(t38), Z1);
			let t40 = ib9c0127b0d67ad33(l, lid0, t32, arg5, 14u32, t39);
			let t41: R<1> = R([vmvnq_u32(t40[0])]);
			t33 = R([vbslq_u32(t32[0], t41[0], t33[0])]);
		}
		let t42: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			live = R([vbicq_u32(live[0], t42[0])]);
		}
		if any(&live) {
			x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t43: bool = (x47.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t43 {
				t43 = (x47.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t43 {
				x48 = t12;
				x49 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x50 = 0u32;
				loop {
					if !(x50 < 8u32) { break; }
					let mut t44 = Z1;
					let t45 = i793a484afe7d18bd(l, lid0, live, x36, x40.wrapping_mul(8u32).wrapping_add(x50));
					if !(t45) {
						t44 = R([vorrq_u32(t44[0], live[0])]);
					}
					let t46: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t44[0])]);
					if any(&t46) {
						let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x49 = R([vbslq_u32(t46[0], t47[0], x49[0])]);
						let t48: R<2>;
						let t49 = bits(&t46);
						if t49.count_ones() <= 2 {
							let mut t50 = [0u32; 16];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[8 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 16], R<2>>(t50);
						} else {
							let t55: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t56 = i3263a9b19f7c8ac8(l, lid0, t46, t0.as_ptr(), t55);
							t48 = splat64(t56 as usize as u64);
						}
						x51 = t48;
						let t57 = addrs_w(x51, t46);
						let t58: R<1>;
						let t59 = bits(&t46);
						if t59.count_ones() <= 2 {
							let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x51);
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
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x51);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x51 + splat64(332u64);
							let t66: [usize; 8] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
							let t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
							let t68: R<1> = R([vaddq_u32(x48[0], t67[0])]);
							x48 = R([vbslq_u32(t64[0], t68[0], x48[0])]);
						}
					}
					let t69 = x50;
					x50 = x50.wrapping_add(1u32);
				}
				x52 = 0u32;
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
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x36);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 8], R<1>>(t73);
					} else {
						let t76 = i0b93bd43c346be7b(l, lid0, t70, x36);
						t71 = splat(t76);
					}
					let t77 = splat(x52);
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
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t81);
					} else {
						let t84 = i096e30986a79374c(l, lid0, t70, x36, x52, 4u32);
						t79 = splat(t84);
					}
					x53 = t79;
					let t85 = splat(4294967295u32);
					let t86: R<1> = R([vcneq_u32(x53[0], t85[0])]);
					let t87: R<1> = R([vshlq_u32(x53[0], vdupq_n_s32(-3))]);
					let t88 = splat(x40);
					let t89: R<1> = R([vceqq_u32(t87[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t86[0], t89[0])]);
					let t91: R<1> = R([vandq_u32(t70[0], t90[0])]);
					let mut t92: R<1> = t90;
					if any(&t91) {
						let t93: R<1>;
						let t94 = bits(&t91);
						if t94.count_ones() <= 2 {
							let t95 = core::mem::transmute::<R<1>, [u32; 8]>(x53);
							let mut t96 = [0u32; 8];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x36, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 8], R<1>>(t96);
						} else {
							let t99 = splat64(x36 as usize as u64);
							t93 = i34384edc517d1117(l, lid0, t91, t99, x53);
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
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x36, x52, 2u32);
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
								let t112 = ia8c7a9e78f2ecb98(l, lid0, splat(u32::MAX), t0.as_ptr(), t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
						} else {
							t107 = ied78fd8255171e61(l, lid0, t100, t0.as_ptr(), t101);
						}
						let t113: R<1> = R([vaddq_u32(x48[0], t107[0])]);
						x48 = R([vbslq_u32(t100[0], t113[0], x48[0])]);
					}
					let t114: R<1> = R([vandq_u32(t70[0], live[0])]);
					let t115 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t116: R<1> = R([vandq_u32(live[0], x49[0])]);
				if any(&t116) {
					let t117 = splat(16u32);
					x54 = t117;
					let mut t118 = t116;
					loop {
						let t119 = splat(2u32);
						let t120: R<1> = R([vmulq_u32(t119[0], x48[0])]);
						let t121: R<1> = R([vcltq_u32(x54[0], t120[0])]);
						t118 = R([vandq_u32(t118[0], t121[0])]);
						if !any(&t118) { break; }
						let t122 = bits(&t118);
						if t122.count_ones() <= 2 {
							let mut t123 = t122;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = core::mem::transmute::<R<1>, [u32; 8]>(x48);
								let mut x48_j: u32 = t124[j];
								let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
								let mut x54_j: u32 = t125[j];
								loop {
									if !(x54_j < 2u32.wrapping_mul(x48_j)) { break; }
									x54_j = x54_j.wrapping_mul(2u32);
								}
								let mut t126 = words1(x54);
								t126[j] = x54_j as u32;
								x54 = regs1(t126);
							}
							break;
						}
						let t127: R<1> = R([vmulq_u32(x54[0], t119[0])]);
						x54 = R([vbslq_u32(t118[0], t127[0], x54[0])]);
					}
					x55 = t12;
					let t128: R<1>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
					} else {
						t128 = i6014be497089977a(l, lid0, t116, x54);
					}
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(t128[0], t134[0])]);
					let t136 = splat(160u32);
					x56 = R([vaddq_u32(t135[0], t136[0])]);
					x57 = (x33.wrapping_add(520usize) as *const u32).read_unaligned();
					x58 = 0u32;
					't137: loop {
						if !(x58 < x57) { break; }
						let t138: R<1>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 8];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x58);
								t140[j] = t142;
							}
							t138 = core::mem::transmute::<[u32; 8], R<1>>(t140);
						} else {
							let t143 = if0fc942ef121545b(l, lid0, t116, x33, 520u32, x58);
							t138 = splat(t143);
						}
						let t144: R<1>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 8]>(t138);
							let mut t147 = [0u32; 8];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t146[j]);
								t147[j] = t149;
							}
							t144 = core::mem::transmute::<[u32; 8], R<1>>(t147);
						} else {
							let t150 = splat64(x33 as usize as u64);
							t144 = i8b008846a4031683(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152: R<1> = R([vaddq_u32(t144[0], t151[0])]);
						let t153 = ix_on(t116, t152);
						x59 = ld_u32(x33 as *const u8, t153, 1);
						x60 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x60);
							let t156: R<1> = R([vcltq_u32(t155[0], x59[0])]);
							t154 = R([vandq_u32(t154[0], t156[0])]);
							if !any(&t154) { break; }
							let mut t157 = Z1;
							let t158: R<1>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 8];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i325f0b5007266986(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = core::mem::transmute::<[u32; 8], R<1>>(t160);
							} else {
								t158 = i325f0b5007266986(l, lid0, t154, x33, x36, x40, x58, x60);
							}
							x61 = t158;
							let t163: R<1> = R([vceqq_u32(x61[0], t12[0])]);
							let t164: R<1> = R([vbicq_u32(t154[0], t163[0])]);
							let mut t165: R<1> = t163;
							if any(&t164) {
								let t166: R<1>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x61);
									let mut t169 = [0u32; 8];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = i3e45e3cada239277(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = core::mem::transmute::<[u32; 8], R<1>>(t169);
								} else {
									t166 = i6557885f8ded1b3a(l, lid0, t164, x33, x36, x40, x58, x60, x61);
								}
								let t172: R<1> = R([vmvnq_u32(t166[0])]);
								t165 = R([vbslq_u32(t164[0], t172[0], t165[0])]);
							}
							let t173: R<1> = R([vandq_u32(t154[0], t165[0])]);
							if any(&t173) {
								t157 = R([vorrq_u32(t157[0], t173[0])]);
							}
							let t174: R<1> = R([vbicq_u32(vandq_u32(t154[0], live[0]), t157[0])]);
							if any(&t174) {
								let t175 = splat(1u32);
								let t176: R<1> = R([vsubq_u32(x61[0], t175[0])]);
								let t177 = splat(255u32);
								let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
								let t179 = splat(5u32);
								let t180: R<1> = R([vaddq_u32(t179[0], t178[0])]);
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z1;
								let t184 = words1(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<2>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = core::mem::transmute::<R<1>, [u32; 8]>(t183);
									let mut t188 = [0u32; 16];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[8 + j] = (t191 >> 32) as u32;
									}
									t185 = core::mem::transmute::<[u32; 16], R<2>>(t188);
								} else {
									t185 = ice66b0c7e9b39d53(l, lid0, t174, t0.as_ptr(), t183);
								}
								x62 = t185;
								let t192 = addrs_w(x62, t174);
								let t193: R<1>;
								let t194 = bits(&t174);
								if t194.count_ones() <= 2 {
									let t195 = core::mem::transmute::<R<2>, [u32; 16]>(x62);
									let mut t196 = [0u32; 8];
									let mut t197 = t194;
									while t197 != 0 {
										let j = t197.trailing_zeros() as usize;
										t197 &= t197 - 1;
										let t198 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
										t196[j] = if t198 { u32::MAX } else { 0 };
									}
									t193 = core::mem::transmute::<[u32; 8], R<1>>(t196);
								} else {
									t193 = i4b7806d9e7fd4f05(l, lid0, t174, x62);
								}
								let mut t199 = Z1;
								let t200: R<1> = R([vandq_u32(t174[0], t193[0])]);
								let t201: R<1> = R([vbicq_u32(t174[0], t193[0])]);
								{
									let t202 = x62 + splat64(332u64);
									let t203: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(332u64 as u64 as usize));
									let t204 = ldj_u32(|j| (t203[j] as *const u8) as *const u8);
									t199 = R([vbslq_u32(t200[0], t204[0], t199[0])]);
								}
								{
									t199 = R([vbslq_u32(t201[0], t12[0], t199[0])]);
								}
								x63 = t199;
								x64 = t117;
								let mut t205 = t174;
								loop {
									let t206 = splat(2u32);
									let t207: R<1> = R([vmulq_u32(t206[0], x63[0])]);
									let t208: R<1> = R([vcltq_u32(x64[0], t207[0])]);
									t205 = R([vandq_u32(t205[0], t208[0])]);
									if !any(&t205) { break; }
									let t209 = bits(&t205);
									if t209.count_ones() <= 2 {
										let mut t210 = t209;
										while t210 != 0 {
											let j = t210.trailing_zeros() as usize;
											t210 &= t210 - 1;
											let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x63);
											let mut x63_j: u32 = t211[j];
											let t212 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
											let mut x64_j: u32 = t212[j];
											loop {
												if !(x64_j < 2u32.wrapping_mul(x63_j)) { break; }
												x64_j = x64_j.wrapping_mul(2u32);
											}
											let mut t213 = words1(x64);
											t213[j] = x64_j as u32;
											x64 = regs1(t213);
										}
										break;
									}
									let t214: R<1> = R([vmulq_u32(x64[0], t206[0])]);
									x64 = R([vbslq_u32(t205[0], t214[0], x64[0])]);
								}
								let t215 = x55;
								x55 = R([vsubq_u32(x55[0], t174[0])]);
								let t216: R<1> = R([vaddq_u32(x64[0], x63[0])]);
								let t217: R<1> = R([vmulq_u32(t134[0], t216[0])]);
								let t218: R<1> = R([vaddq_u32(x56[0], t217[0])]);
								x56 = R([vbslq_u32(t174[0], t218[0], x56[0])]);
							}
							let t219: R<1> = R([vandq_u32(t154[0], live[0])]);
							let t220 = x60;
							x60 = x60.wrapping_add(1u32);
						}
						let t221 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t222 = splat(8u32);
					let t223: R<1> = R([vcgtq_u32(x55[0], t222[0])]);
					let t224: R<1> = R([vandq_u32(t116[0], t223[0])]);
					if any(&t224) {
						i8f487cd4b4cf7c4a(l, lid0, t224, x47, arg5, 5u32);
						live = R([vbicq_u32(live[0], t224[0])]);
					}
					let t225: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t225) {
						let t226 = cat_w(lo(x56), Z1);
						let t227 = ib9c0127b0d67ad33(l, lid0, t225, arg5, 15u32, t226);
						let t228: R<1> = R([vmvnq_u32(t227[0])]);
						let t229: R<1> = R([vandq_u32(t225[0], t228[0])]);
						{
							live = R([vbicq_u32(live[0], t229[0])]);
						}
						let t230: R<1> = R([vandq_u32(t225[0], live[0])]);
						if any(&t230) {
							let t231: R<2>;
							let t232 = bits(&t230);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 16];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t236: u64 = t235 as usize as u64;
									t233[j] = t236 as u32;
									t233[8 + j] = (t236 >> 32) as u32;
								}
								t231 = core::mem::transmute::<[u32; 16], R<2>>(t233);
							} else {
								let t237 = i3263a9b19f7c8ac8(l, lid0, t230, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t231 = splat64(t237 as usize as u64);
							}
							x65 = t231;
							let t238 = addrs_w(x65, t230);
							x66 = 0u32;
							let mut t239 = t230;
							loop {
								let t240 = splat(x66);
								let t241: R<1> = R([vcltq_u32(t240[0], x54[0])]);
								t239 = R([vandq_u32(t239[0], t241[0])]);
								if !any(&t239) { break; }
								let t242 = x65 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64);
								let t243: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64) as u64 as usize));
								sta_u32(t242, t239, t12);
								let t244: R<1> = R([vandq_u32(t239[0], live[0])]);
								let t245 = x66;
								x66 = x66.wrapping_add(1u32);
							}
							let t246 = x65 + splat64(320u64);
							let t247: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t246, t230, x54);
							let t248: R<1>;
							let t249 = bits(&t230);
							if t249.count_ones() <= 2 {
								let t250 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
								let mut t251 = [0u32; 8];
								let mut t252 = t249;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t250[j]);
									t251[j] = t253;
								}
								t248 = core::mem::transmute::<[u32; 8], R<1>>(t251);
							} else {
								t248 = i6014be497089977a(l, lid0, t230, x54);
							}
							let t254: R<1> = R([t248[0]]);
							let t255 = x65 + cat_w(t254, Z1);
							sta_u32(t255, t230, x55);
							x67 = t12;
							let t256: R<1>;
							let t257 = bits(&t230);
							if t257.count_ones() <= 2 {
								let t258 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
								let mut t259 = [0u32; 8];
								let mut t260 = t257;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t258[j]);
									t259[j] = t261;
								}
								t256 = core::mem::transmute::<[u32; 8], R<1>>(t259);
							} else {
								t256 = i6014be497089977a(l, lid0, t230, x54);
							}
							let t262: R<1> = R([vaddq_u32(t256[0], t134[0])]);
							x68 = R([vaddq_u32(t262[0], t136[0])]);
							x69 = 0u32;
							't263: loop {
								if !(x69 < x57) { break; }
								let t264: R<1>;
								let t265 = bits(&t230);
								if t265.count_ones() <= 2 {
									let mut t266 = [0u32; 8];
									let mut t267 = t265;
									while t267 != 0 {
										let j = t267.trailing_zeros() as usize;
										t267 &= t267 - 1;
										let t268 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x69);
										t266[j] = t268;
									}
									t264 = core::mem::transmute::<[u32; 8], R<1>>(t266);
								} else {
									let t269 = if0fc942ef121545b(l, lid0, t230, x33, 520u32, x69);
									t264 = splat(t269);
								}
								let t270: R<1>;
								let t271 = bits(&t230);
								if t271.count_ones() <= 2 {
									let t272 = core::mem::transmute::<R<1>, [u32; 8]>(t264);
									let mut t273 = [0u32; 8];
									let mut t274 = t271;
									while t274 != 0 {
										let j = t274.trailing_zeros() as usize;
										t274 &= t274 - 1;
										let t275 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t272[j]);
										t273[j] = t275;
									}
									t270 = core::mem::transmute::<[u32; 8], R<1>>(t273);
								} else {
									let t276 = splat64(x33 as usize as u64);
									t270 = i8b008846a4031683(l, lid0, t230, t276, t264);
								}
								let t277 = splat(24u32);
								let t278: R<1> = R([vaddq_u32(t270[0], t277[0])]);
								let t279 = ix_on(t230, t278);
								x70 = ld_u32(x33 as *const u8, t279, 1);
								x71 = 1u32;
								let mut t280 = t230;
								loop {
									let t281 = splat(x71);
									let t282: R<1> = R([vcltq_u32(t281[0], x70[0])]);
									t280 = R([vandq_u32(t280[0], t282[0])]);
									if !any(&t280) { break; }
									let mut t283 = Z1;
									let t284: R<1>;
									let t285 = bits(&t280);
									if t285.count_ones() <= 2 {
										let mut t286 = [0u32; 8];
										let mut t287 = t285;
										while t287 != 0 {
											let j = t287.trailing_zeros() as usize;
											t287 &= t287 - 1;
											let t288 = i325f0b5007266986(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71);
											t286[j] = vgetq_lane_u32::<0>(t288[0]);
										}
										t284 = core::mem::transmute::<[u32; 8], R<1>>(t286);
									} else {
										t284 = i325f0b5007266986(l, lid0, t280, x33, x36, x40, x69, x71);
									}
									x72 = t284;
									let t289: R<1> = R([vceqq_u32(x72[0], t12[0])]);
									let t290: R<1> = R([vbicq_u32(t280[0], t289[0])]);
									let mut t291: R<1> = t289;
									if any(&t290) {
										let t292: R<1>;
										let t293 = bits(&t290);
										if t293.count_ones() <= 2 {
											let t294 = core::mem::transmute::<R<1>, [u32; 8]>(x72);
											let mut t295 = [0u32; 8];
											let mut t296 = t293;
											while t296 != 0 {
												let j = t296.trailing_zeros() as usize;
												t296 &= t296 - 1;
												let t297 = i3e45e3cada239277(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71, t294[j]);
												t295[j] = vgetq_lane_u32::<0>(t297[0]);
											}
											t292 = core::mem::transmute::<[u32; 8], R<1>>(t295);
										} else {
											t292 = i6557885f8ded1b3a(l, lid0, t290, x33, x36, x40, x69, x71, x72);
										}
										let t298: R<1> = R([vmvnq_u32(t292[0])]);
										t291 = R([vbslq_u32(t290[0], t298[0], t291[0])]);
									}
									let t299: R<1> = R([vandq_u32(t280[0], t291[0])]);
									if any(&t299) {
										t283 = R([vorrq_u32(t283[0], t299[0])]);
									}
									let t300: R<1> = R([vbicq_u32(vandq_u32(t280[0], live[0]), t283[0])]);
									if any(&t300) {
										let t301 = splat(1u32);
										let t302: R<1> = R([vsubq_u32(x72[0], t301[0])]);
										let t303 = splat(255u32);
										x73 = R([vandq_u32(t302[0], t303[0])]);
										let t304: R<1>;
										let t305 = bits(&t300);
										if t305.count_ones() <= 2 {
											let t306 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
											let mut t307 = [0u32; 8];
											let mut t308 = t305;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t306[j]);
												t307[j] = t309;
											}
											t304 = core::mem::transmute::<[u32; 8], R<1>>(t307);
										} else {
											t304 = i6014be497089977a(l, lid0, t300, x54);
										}
										let t310: R<1> = R([vaddq_u32(t304[0], t134[0])]);
										let t311 = splat(20u32);
										let t312: R<1> = R([vmulq_u32(t311[0], x67[0])]);
										x74 = R([vaddq_u32(t310[0], t312[0])]);
										let t313 = splat(5u32);
										let t314: R<1> = R([vaddq_u32(t313[0], x73[0])]);
										let t315 = ix_on(t300, t314);
										let t316 = arg1 as *const u32;
										let mut t317 = Z1;
										let t318 = words1(t315);
										t317 = ldj_u32(|j| t316.add(t318[j] as usize) as *const u8);
										let t319: R<2>;
										let t320 = bits(&t300);
										if t320.count_ones() <= 2 {
											let t321 = core::mem::transmute::<R<1>, [u32; 8]>(t317);
											let mut t322 = [0u32; 16];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t321[j]);
												let t325: u64 = t324 as usize as u64;
												t322[j] = t325 as u32;
												t322[8 + j] = (t325 >> 32) as u32;
											}
											t319 = core::mem::transmute::<[u32; 16], R<2>>(t322);
										} else {
											t319 = ice66b0c7e9b39d53(l, lid0, t300, t0.as_ptr(), t317);
										}
										x75 = t319;
										let t326 = addrs_w(x75, t300);
										let t327: R<1>;
										let t328 = bits(&t300);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 16]>(x75);
											let mut t330 = [0u32; 8];
											let mut t331 = t328;
											while t331 != 0 {
												let j = t331.trailing_zeros() as usize;
												t331 &= t331 - 1;
												let t332 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8);
												t330[j] = if t332 { u32::MAX } else { 0 };
											}
											t327 = core::mem::transmute::<[u32; 8], R<1>>(t330);
										} else {
											t327 = i4b7806d9e7fd4f05(l, lid0, t300, x75);
										}
										let mut t333 = Z1;
										let t334: R<1> = R([vandq_u32(t300[0], t327[0])]);
										let t335: R<1> = R([vbicq_u32(t300[0], t327[0])]);
										{
											let t336 = x75 + splat64(332u64);
											let t337: [usize; 8] = core::array::from_fn(|j| t326[j].wrapping_add(332u64 as u64 as usize));
											let t338 = ldj_u32(|j| (t337[j] as *const u8) as *const u8);
											t333 = R([vbslq_u32(t334[0], t338[0], t333[0])]);
										}
										{
											t333 = R([vbslq_u32(t335[0], t12[0], t333[0])]);
										}
										x76 = t333;
										x77 = t117;
										let mut t339 = t300;
										loop {
											let t340 = splat(2u32);
											let t341: R<1> = R([vmulq_u32(t340[0], x76[0])]);
											let t342: R<1> = R([vcltq_u32(x77[0], t341[0])]);
											t339 = R([vandq_u32(t339[0], t342[0])]);
											if !any(&t339) { break; }
											let t343 = bits(&t339);
											if t343.count_ones() <= 2 {
												let mut t344 = t343;
												while t344 != 0 {
													let j = t344.trailing_zeros() as usize;
													t344 &= t344 - 1;
													let t345 = core::mem::transmute::<R<1>, [u32; 8]>(x76);
													let mut x76_j: u32 = t345[j];
													let t346 = core::mem::transmute::<R<1>, [u32; 8]>(x77);
													let mut x77_j: u32 = t346[j];
													loop {
														if !(x77_j < 2u32.wrapping_mul(x76_j)) { break; }
														x77_j = x77_j.wrapping_mul(2u32);
													}
													let mut t347 = words1(x77);
													t347[j] = x77_j as u32;
													x77 = regs1(t347);
												}
												break;
											}
											let t348: R<1> = R([vmulq_u32(x77[0], t340[0])]);
											x77 = R([vbslq_u32(t339[0], t348[0], x77[0])]);
										}
										let t349: R<1> = R([vaddq_u32(x74[0], t12[0])]);
										let t350: R<1> = R([t349[0]]);
										let t351 = x65 + cat_w(t350, Z1);
										sta_u32(t351, t300, x73);
										let t352: R<1> = R([vsubq_u32(x72[0], t301[0])]);
										let t353: R<1> = R([vshlq_u32(t352[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t354: R<1> = R([vaddq_u32(x74[0], t134[0])]);
										let t355: R<1> = R([t354[0]]);
										let t356 = x65 + cat_w(t355, Z1);
										sta_u32(t356, t300, t353);
										let t357: R<1> = R([vaddq_u32(x74[0], t222[0])]);
										let t358: R<1> = R([t357[0]]);
										let t359 = x65 + cat_w(t358, Z1);
										sta_u32(t359, t300, x77);
										let t360 = splat(12u32);
										let t361: R<1> = R([vaddq_u32(x74[0], t360[0])]);
										let t362: R<1> = R([t361[0]]);
										let t363 = x65 + cat_w(t362, Z1);
										sta_u32(t363, t300, x68);
										let t364: R<1> = R([vmulq_u32(t134[0], x77[0])]);
										let t365: R<1> = R([vaddq_u32(x68[0], t364[0])]);
										let t366: R<1> = R([vaddq_u32(x74[0], t117[0])]);
										let t367: R<1> = R([t366[0]]);
										let t368 = x65 + cat_w(t367, Z1);
										sta_u32(t368, t300, t365);
										x78 = 0u32;
										let mut t369 = t300;
										loop {
											let t370 = splat(x78);
											let t371: R<1> = R([vcltq_u32(t370[0], x77[0])]);
											t369 = R([vandq_u32(t369[0], t371[0])]);
											if !any(&t369) { break; }
											let t372 = splat(4u32.wrapping_mul(x78));
											let t373: R<1> = R([vaddq_u32(x68[0], t372[0])]);
											let t374: R<1> = R([t373[0]]);
											let t375 = x65 + cat_w(t374, Z1);
											sta_u32(t375, t369, t12);
											let t376: R<1> = R([vandq_u32(t369[0], live[0])]);
											let t377 = x78;
											x78 = x78.wrapping_add(1u32);
										}
										let t378: R<1> = R([vaddq_u32(x77[0], x76[0])]);
										let t379: R<1> = R([vmulq_u32(t134[0], t378[0])]);
										let t380: R<1> = R([vaddq_u32(x68[0], t379[0])]);
										x68 = R([vbslq_u32(t300[0], t380[0], x68[0])]);
										let t381 = x67;
										x67 = R([vsubq_u32(x67[0], t300[0])]);
									}
									let t382: R<1> = R([vandq_u32(t280[0], live[0])]);
									let t383 = x71;
									x71 = x71.wrapping_add(1u32);
								}
								let t384 = x69;
								x69 = x69.wrapping_add(1u32);
							}
							let t385 = bits(&t230);
							if t385 != 0 {
							    let j = 31 - t385.leading_zeros() as usize;
							    (x47.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x54)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x79 = 0u32;
				let mut t386 = live;
				loop {
					let t387 = splat(if x79 < 8u32 { u32::MAX } else { 0 });
					t386 = R([vandq_u32(t386[0], t387[0])]);
					if !any(&t386) { break; }
					let mut t388 = Z1;
					x80 = t12;
					x81 = 0u32;
					loop {
						if !(x81 < x41) { break; }
						x82 = i5042df0526322a80(l, lid0, t386, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x81, x39, x40);
						let t389 = splat(4294967295u32);
						let t390: R<1> = R([vcneq_u32(x82[0], t389[0])]);
						let t391: R<1> = R([vandq_u32(t386[0], t390[0])]);
						let mut t392: R<1> = t390;
						if any(&t391) {
							let t393: R<1>;
							let t394 = bits(&t391);
							if t394.count_ones() <= 2 {
								let mut t395 = [0u32; 8];
								let mut t396 = t394;
								while t396 != 0 {
									let j = t396.trailing_zeros() as usize;
									t396 &= t396 - 1;
									let t397 = id7e5fde5a2afaa77(l, lid0, splat(u32::MAX), x33, x36, x37, x81, x39);
									t395[j] = vgetq_lane_u32::<0>(t397[0]);
								}
								t393 = core::mem::transmute::<[u32; 8], R<1>>(t395);
							} else {
								t393 = id7e5fde5a2afaa77(l, lid0, t391, x33, x36, x37, x81, x39);
							}
							let t398 = splat(x79);
							let t399: R<1> = R([vceqq_u32(t393[0], t398[0])]);
							t392 = R([vbslq_u32(t391[0], t399[0], t392[0])]);
						}
						let t400: R<1> = R([vandq_u32(t386[0], t392[0])]);
						if any(&t400) {
							let t401: R<1>;
							let t402 = bits(&t400);
							if t402.count_ones() <= 2 {
								let t403 = core::mem::transmute::<R<1>, [u32; 8]>(x82);
								let mut t404 = [0u32; 8];
								let mut t405 = t402;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t403[j]);
									t404[j] = t406;
								}
								t401 = core::mem::transmute::<[u32; 8], R<1>>(t404);
							} else {
								t401 = i13a2fef9f00fbee4(l, lid0, t400, x38, x82);
							}
							let t407: R<1> = R([vaddq_u32(x80[0], t401[0])]);
							x80 = R([vbslq_u32(t400[0], t407[0], x80[0])]);
						}
						let t408 = x81;
						x81 = x81.wrapping_add(1u32);
					}
					let t409: R<1> = R([vceqq_u32(x80[0], t12[0])]);
					let t410: R<1> = R([vandq_u32(t386[0], t409[0])]);
					if any(&t410) {
						t388 = R([vorrq_u32(t388[0], t410[0])]);
					}
					let t411: R<1> = R([vbicq_u32(vandq_u32(t386[0], live[0]), t388[0])]);
					if any(&t411) {
						let t412: R<2>;
						let t413 = bits(&t411);
						if t413.count_ones() <= 2 {
							let mut t414 = [0u32; 16];
							let mut t415 = t413;
							while t415 != 0 {
								let j = t415.trailing_zeros() as usize;
								t415 &= t415 - 1;
								let t416: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t417 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t416);
								let t418: u64 = t417 as usize as u64;
								t414[j] = t418 as u32;
								t414[8 + j] = (t418 >> 32) as u32;
							}
							t412 = core::mem::transmute::<[u32; 16], R<2>>(t414);
						} else {
							let t419: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t420 = i3263a9b19f7c8ac8(l, lid0, t411, t0.as_ptr(), t419);
							t412 = splat64(t420 as usize as u64);
						}
						x83 = ide9c5d5cdba55919(l, lid0, t411, t412, x80);
						let t421 = splat(4294967295u32);
						let t422: R<1> = R([vceqq_u32(x83[0], t421[0])]);
						let mut t423 = Z1;
						let t424: R<1> = R([vandq_u32(t411[0], t422[0])]);
						let t425: R<1> = R([vbicq_u32(t411[0], t422[0])]);
						{
							let t426 = splat(268435455u32);
							t423 = R([vbslq_u32(t424[0], t426[0], t423[0])]);
						}
						{
							t423 = R([vbslq_u32(t425[0], x83[0], t423[0])]);
						}
						x84 = t423;
						x85 = 0u32;
						let mut t427 = t411;
						loop {
							let t428 = splat(if x85 < x41 { u32::MAX } else { 0 });
							t427 = R([vandq_u32(t427[0], t428[0])]);
							if !any(&t427) { break; }
							let mut t429 = Z1;
							x86 = i5042df0526322a80(l, lid0, t427, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x85, x39, x40);
							let t430: R<1> = R([vceqq_u32(x86[0], t421[0])]);
							let t431: R<1> = R([vbicq_u32(t427[0], t430[0])]);
							let mut t432: R<1> = t430;
							if any(&t431) {
								let t433: R<1>;
								let t434 = bits(&t431);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 8];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = id7e5fde5a2afaa77(l, lid0, splat(u32::MAX), x33, x36, x37, x85, x39);
										t435[j] = vgetq_lane_u32::<0>(t437[0]);
									}
									t433 = core::mem::transmute::<[u32; 8], R<1>>(t435);
								} else {
									t433 = id7e5fde5a2afaa77(l, lid0, t431, x33, x36, x37, x85, x39);
								}
								let t438 = splat(x79);
								let t439: R<1> = R([vcneq_u32(t433[0], t438[0])]);
								t432 = R([vbslq_u32(t431[0], t439[0], t432[0])]);
							}
							let t440: R<1> = R([vbicq_u32(t427[0], t432[0])]);
							let mut t441: R<1> = t432;
							if any(&t440) {
								let t442: R<1>;
								let t443 = bits(&t440);
								if t443.count_ones() <= 2 {
									let t444 = core::mem::transmute::<R<1>, [u32; 8]>(x86);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 8], R<1>>(t445);
								} else {
									t442 = i13a2fef9f00fbee4(l, lid0, t440, x38, x86);
								}
								let t448: R<1> = R([vceqq_u32(t442[0], t12[0])]);
								t441 = R([vbslq_u32(t440[0], t448[0], t441[0])]);
							}
							let t449: R<1> = R([vandq_u32(t427[0], t441[0])]);
							if any(&t449) {
								t429 = R([vorrq_u32(t429[0], t449[0])]);
							}
							let t450: R<1> = R([vbicq_u32(vandq_u32(t427[0], live[0]), t429[0])]);
							if any(&t450) {
								let t451 = splat(4u32);
								let t452: R<1> = R([vmulq_u32(t451[0], x86[0])]);
								let t453 = splat(3u32);
								let t454: R<1> = R([vaddq_u32(t452[0], t453[0])]);
								let t455: R<1> = R([vmulq_u32(t451[0], t454[0])]);
								let t456 = splat(384u32);
								let t457: R<1> = R([vaddq_u32(t456[0], t455[0])]);
								let t458 = words1(t457);
								stj_u32(t450, x84, |j| (x38 as *mut u8).add(t458[j] as usize * 1));
								let t459 = splat(268435455u32);
								let t460: R<1> = R([vcneq_u32(x84[0], t459[0])]);
								let t461: R<1> = R([vandq_u32(t450[0], t460[0])]);
								if any(&t461) {
									let t462: R<1>;
									let t463 = bits(&t461);
									if t463.count_ones() <= 2 {
										let t464 = core::mem::transmute::<R<1>, [u32; 8]>(x86);
										let mut t465 = [0u32; 8];
										let mut t466 = t463;
										while t466 != 0 {
											let j = t466.trailing_zeros() as usize;
											t466 &= t466 - 1;
											let t467 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t464[j]);
											t465[j] = t467;
										}
										t462 = core::mem::transmute::<[u32; 8], R<1>>(t465);
									} else {
										t462 = i13a2fef9f00fbee4(l, lid0, t461, x38, x86);
									}
									let t468: R<1> = R([vaddq_u32(x84[0], t462[0])]);
									x84 = R([vbslq_u32(t461[0], t468[0], x84[0])]);
									let t469: R<1>;
									let t470 = bits(&t461);
									if t470.count_ones() <= 2 {
										let t471 = core::mem::transmute::<R<1>, [u32; 8]>(x86);
										let mut t472 = [0u32; 8];
										let mut t473 = t470;
										while t473 != 0 {
											let j = t473.trailing_zeros() as usize;
											t473 &= t473 - 1;
											let t474 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t471[j]);
											t472[j] = t474;
										}
										t469 = core::mem::transmute::<[u32; 8], R<1>>(t472);
									} else {
										t469 = i13a2fef9f00fbee4(l, lid0, t461, x38, x86);
									}
									let t475: R<1> = R([t469[0]]);
									let t476 = x44 + cat_w(t475, Z1);
									x44 = R(core::array::from_fn(|r| vbslq_u32(t461[0], t476[r], x44[r])));
								}
							}
							let t477: R<1> = R([vandq_u32(t427[0], live[0])]);
							let t478 = x85;
							x85 = x85.wrapping_add(1u32);
						}
					}
					let t479: R<1> = R([vandq_u32(t386[0], live[0])]);
					let t480 = x79;
					x79 = x79.wrapping_add(1u32);
				}
				x87 = 0u32;
				let mut t481 = live;
				loop {
					let t482 = splat(if x87 < x41 { u32::MAX } else { 0 });
					t481 = R([vandq_u32(t481[0], t482[0])]);
					if !any(&t481) { break; }
					let mut t483 = Z1;
					let t484: R<1>;
					let t485 = bits(&t481);
					if t485.count_ones() <= 2 {
						let mut t486 = [0u32; 8];
						let mut t487 = t485;
						while t487 != 0 {
							let j = t487.trailing_zeros() as usize;
							t487 &= t487 - 1;
							let t488 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39, x40);
							t486[j] = vgetq_lane_u32::<0>(t488[0]);
						}
						t484 = core::mem::transmute::<[u32; 8], R<1>>(t486);
					} else {
						t484 = i266138b07be78a8d(l, lid0, t481, x33, x36, x37, x87, x39, x40);
					}
					let t489 = splat(4294967295u32);
					let t490: R<1> = R([vceqq_u32(t484[0], t489[0])]);
					let t491: R<1> = R([vbicq_u32(t481[0], t490[0])]);
					let mut t492: R<1> = t490;
					if any(&t491) {
						let t493: R<1>;
						let t494 = bits(&t491);
						if t494.count_ones() <= 2 {
							let mut t495 = [0u32; 8];
							let mut t496 = t494;
							while t496 != 0 {
								let j = t496.trailing_zeros() as usize;
								t496 &= t496 - 1;
								let t497 = ib7d9c12d4acb7c41(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39);
								t495[j] = vgetq_lane_u32::<0>(t497[0]);
							}
							t493 = core::mem::transmute::<[u32; 8], R<1>>(t495);
						} else {
							t493 = ib7d9c12d4acb7c41(l, lid0, t491, x33, x36, x37, x87, x39);
						}
						let t498: R<1> = R([vmvnq_u32(t493[0])]);
						t492 = R([vbslq_u32(t491[0], t498[0], t492[0])]);
					}
					let t499: R<1> = R([vandq_u32(t481[0], t492[0])]);
					if any(&t499) {
						t483 = R([vorrq_u32(t483[0], t499[0])]);
					}
					let t500: R<1> = R([vbicq_u32(vandq_u32(t481[0], live[0]), t483[0])]);
					if any(&t500) {
						let t501 = splat(1610612736u32);
						let t502: R<1> = R([vorrq_u32(t501[0], x46[0])]);
						let t503: R<1>;
						let t504 = bits(&t500);
						if t504.count_ones() <= 2 {
							let mut t505 = [0u32; 8];
							let mut t506 = t504;
							while t506 != 0 {
								let j = t506.trailing_zeros() as usize;
								t506 &= t506 - 1;
								let t507 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x87, 3u32);
								t505[j] = t507;
							}
							t503 = core::mem::transmute::<[u32; 8], R<1>>(t505);
						} else {
							let t508 = ida1ddee9d697f8f3(l, lid0, t500, x37, x87, 3u32);
							t503 = splat(t508);
						}
						let t509 = words1(t503);
						stj_u32(t500, t502, |j| (x37 as *mut u8).add(t509[j] as usize * 1));
						let t510 = x46;
						x46 = R([vsubq_u32(x46[0], t500[0])]);
					}
					let t511: R<1> = R([vandq_u32(t481[0], live[0])]);
					let t512 = x87;
					x87 = x87.wrapping_add(1u32);
				}
				let t513 = bits(&live);
				if t513 != 0 {
				    let j = 31 - t513.leading_zeros() as usize;
				    (x47.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x46)[j]);
				}
				x88 = 0u32;
				let mut t514 = live;
				loop {
					let t515 = splat(if x88 < 8u32 { u32::MAX } else { 0 });
					t514 = R([vandq_u32(t514[0], t515[0])]);
					if !any(&t514) { break; }
					let mut t516 = Z1;
					x89 = t12;
					x90 = 0u32;
					loop {
						if !(x90 < x41) { break; }
						let t517: R<1>;
						let t518 = bits(&t514);
						if t518.count_ones() <= 2 {
							let mut t519 = [0u32; 8];
							let mut t520 = t518;
							while t520 != 0 {
								let j = t520.trailing_zeros() as usize;
								t520 &= t520 - 1;
								let t521 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39, x40);
								t519[j] = vgetq_lane_u32::<0>(t521[0]);
							}
							t517 = core::mem::transmute::<[u32; 8], R<1>>(t519);
						} else {
							t517 = i266138b07be78a8d(l, lid0, t514, x33, x36, x37, x90, x39, x40);
						}
						let t522 = splat(x88);
						let t523: R<1> = R([vceqq_u32(t517[0], t522[0])]);
						let t524: R<1> = R([vandq_u32(t514[0], t523[0])]);
						let mut t525: R<1> = t523;
						if any(&t524) {
							let t526: R<1>;
							let t527 = bits(&t524);
							if t527.count_ones() <= 2 {
								let mut t528 = [0u32; 8];
								let mut t529 = t527;
								while t529 != 0 {
									let j = t529.trailing_zeros() as usize;
									t529 &= t529 - 1;
									let t530 = ib7d9c12d4acb7c41(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39);
									t528[j] = vgetq_lane_u32::<0>(t530[0]);
								}
								t526 = core::mem::transmute::<[u32; 8], R<1>>(t528);
							} else {
								t526 = ib7d9c12d4acb7c41(l, lid0, t524, x33, x36, x37, x90, x39);
							}
							let t531: R<1> = R([vmvnq_u32(t526[0])]);
							t525 = R([vbslq_u32(t524[0], t531[0], t525[0])]);
						}
						let t532: R<1> = R([vandq_u32(t514[0], t525[0])]);
						{
							let t533 = x89;
							x89 = R([vsubq_u32(x89[0], t532[0])]);
						}
						let t534 = x90;
						x90 = x90.wrapping_add(1u32);
					}
					let t535: R<1> = R([vceqq_u32(x89[0], t12[0])]);
					let t536: R<1> = R([vandq_u32(t514[0], t535[0])]);
					if any(&t536) {
						t516 = R([vorrq_u32(t516[0], t536[0])]);
					}
					let t537: R<1> = R([vbicq_u32(vandq_u32(t514[0], live[0]), t516[0])]);
					if any(&t537) {
						let t538: R<2>;
						let t539 = bits(&t537);
						if t539.count_ones() <= 2 {
							let mut t540 = [0u32; 16];
							let mut t541 = t539;
							while t541 != 0 {
								let j = t541.trailing_zeros() as usize;
								t541 &= t541 - 1;
								let t542: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t543 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t542);
								let t544: u64 = t543 as usize as u64;
								t540[j] = t544 as u32;
								t540[8 + j] = (t544 >> 32) as u32;
							}
							t538 = core::mem::transmute::<[u32; 16], R<2>>(t540);
						} else {
							let t545: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t546 = i3263a9b19f7c8ac8(l, lid0, t537, t0.as_ptr(), t545);
							t538 = splat64(t546 as usize as u64);
						}
						x91 = ide9c5d5cdba55919(l, lid0, t537, t538, x89);
						let t547 = splat(4294967295u32);
						let t548: R<1> = R([vceqq_u32(x91[0], t547[0])]);
						let mut t549 = Z1;
						let t550: R<1> = R([vandq_u32(t537[0], t548[0])]);
						let t551: R<1> = R([vbicq_u32(t537[0], t548[0])]);
						{
							let t552 = splat(268435455u32);
							t549 = R([vbslq_u32(t550[0], t552[0], t549[0])]);
						}
						{
							t549 = R([vbslq_u32(t551[0], x91[0], t549[0])]);
						}
						x92 = t549;
						x93 = 0u32;
						let mut t553 = t537;
						loop {
							let t554 = splat(if x93 < x41 { u32::MAX } else { 0 });
							t553 = R([vandq_u32(t553[0], t554[0])]);
							if !any(&t553) { break; }
							let mut t555 = Z1;
							let t556: R<1>;
							let t557 = bits(&t553);
							if t557.count_ones() <= 2 {
								let mut t558 = [0u32; 8];
								let mut t559 = t557;
								while t559 != 0 {
									let j = t559.trailing_zeros() as usize;
									t559 &= t559 - 1;
									let t560 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39, x40);
									t558[j] = vgetq_lane_u32::<0>(t560[0]);
								}
								t556 = core::mem::transmute::<[u32; 8], R<1>>(t558);
							} else {
								t556 = i266138b07be78a8d(l, lid0, t553, x33, x36, x37, x93, x39, x40);
							}
							let t561 = splat(x88);
							let t562: R<1> = R([vcneq_u32(t556[0], t561[0])]);
							let t563: R<1> = R([vbicq_u32(t553[0], t562[0])]);
							let mut t564: R<1> = t562;
							if any(&t563) {
								let t565: R<1>;
								let t566 = bits(&t563);
								if t566.count_ones() <= 2 {
									let mut t567 = [0u32; 8];
									let mut t568 = t566;
									while t568 != 0 {
										let j = t568.trailing_zeros() as usize;
										t568 &= t568 - 1;
										let t569 = ib7d9c12d4acb7c41(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39);
										t567[j] = vgetq_lane_u32::<0>(t569[0]);
									}
									t565 = core::mem::transmute::<[u32; 8], R<1>>(t567);
								} else {
									t565 = ib7d9c12d4acb7c41(l, lid0, t563, x33, x36, x37, x93, x39);
								}
								t564 = R([vbslq_u32(t563[0], t565[0], t564[0])]);
							}
							let t570: R<1> = R([vandq_u32(t553[0], t564[0])]);
							if any(&t570) {
								t555 = R([vorrq_u32(t555[0], t570[0])]);
							}
							let t571: R<1> = R([vbicq_u32(vandq_u32(t553[0], live[0]), t555[0])]);
							if any(&t571) {
								let t572 = splat(1610612736u32);
								let t573: R<1> = R([vorrq_u32(t572[0], x92[0])]);
								let t574: R<1>;
								let t575 = bits(&t571);
								if t575.count_ones() <= 2 {
									let mut t576 = [0u32; 8];
									let mut t577 = t575;
									while t577 != 0 {
										let j = t577.trailing_zeros() as usize;
										t577 &= t577 - 1;
										let t578 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x93, 3u32);
										t576[j] = t578;
									}
									t574 = core::mem::transmute::<[u32; 8], R<1>>(t576);
								} else {
									let t579 = ida1ddee9d697f8f3(l, lid0, t571, x37, x93, 3u32);
									t574 = splat(t579);
								}
								let t580 = words1(t574);
								stj_u32(t571, t573, |j| (x37 as *mut u8).add(t580[j] as usize * 1));
								let t581 = splat(268435455u32);
								let t582: R<1> = R([vcneq_u32(x92[0], t581[0])]);
								let t583: R<1> = R([vandq_u32(t571[0], t582[0])]);
								{
									let t584 = x92;
									x92 = R([vsubq_u32(x92[0], t583[0])]);
									let t585 = x44 + splat64(1u64);
									let t586 = x44;
									x44 = R(core::array::from_fn(|r| vbslq_u32(t583[0], t585[r], x44[r])));
								}
							}
							let t587: R<1> = R([vandq_u32(t553[0], live[0])]);
							let t588 = x93;
							x93 = x93.wrapping_add(1u32);
						}
					}
					let t589: R<1> = R([vandq_u32(t514[0], live[0])]);
					let t590 = x88;
					x88 = x88.wrapping_add(1u32);
				}
				let t591 = splat64((x47.wrapping_add(344usize) as *const u64).read_unaligned()) + x44;
				let t592 = core::mem::transmute::<R<2>, [u32; 16]>(t591);
				let t593 = bits(&live);
				if t593 != 0 { let j = 31 - t593.leading_zeros() as usize; (x47.wrapping_add(344usize) as *mut u64).write_unaligned((t592[8 + j] as u64) << 32 | t592[j] as u64); }
			}
		}
	}
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5032112f81722d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i700097f23cc70065(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i2a73983932b5b5b6(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i6439ac96e9f349cf(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t46 = i51f0db7d01b7c948(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fr_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8e98bfafafbb28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `fx_capped`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c98676ea913e5a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 256);
	let t3 = splat(4u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 256);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	res = R([vandq_u32(t4[0], t8[0])]);
	return res;
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cb25a3f2e983bcf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = iaabef0ef0c82fc75(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x2);
	let t0 = iaabef0ef0c82fc75(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1: R<1> = R([vcltq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], x3[0], t2[0])]);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = R([vbslq_u32(t4[0], t5[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cb4d3eee4aa49d9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2dcb77793f8ac41e(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = i083ccc2c865f2306(l, lid0, live, x2);
	i630049af1f97ec51(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i8de5fe32e8261378(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i8de5fe32e8261378(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 8>(x0.wrapping_add(2384usize) as usize, ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t4))), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(1u32))));
	x5 = cat_w(lo(t5), Z1);
	let t6 = splat64(2u64) * x5;
	res = t6 + splat64(1u64);
	return res;
}

/// `runs_arity`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd760f636978dbc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `span_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cd9c82ced3f1e84(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `enc_stats`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce02311172e468e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11: R<1> = R([vaddq_u32(x1[0], t10[0])]);
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17: R<1> = R([vaddq_u32(x1[0], t16[0])]);
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23: R<1> = R([vaddq_u32(x1[0], t22[0])]);
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29: R<1> = R([vaddq_u32(x1[0], t28[0])]);
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35: R<1> = R([vaddq_u32(x1[0], t34[0])]);
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41: R<1> = R([vaddq_u32(x1[0], t40[0])]);
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46: R<1> = R([vaddq_u32(x1[0], t45[0])]);
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51: R<1> = R([vaddq_u32(x1[0], t50[0])]);
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57: R<1> = R([vaddq_u32(x1[0], t56[0])]);
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63: R<1> = R([vaddq_u32(x1[0], t62[0])]);
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `clif_tape_first_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce36a5e134b84ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ia73fd4b962e7c638(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i344e75501d836db0(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_doc`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cedbc39518f6ed9(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), x0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = i04f0ed898ef29e43(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `k0_relation`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cf13cb70a6a653c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut R<2>, x3: &mut R<1>) -> R<1> {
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
	x4 = i63e2123fb9d50f0d(l, lid0, live, t5, x1, 7u32);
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
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = icd45087a90455ab4(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t15);
		} else {
			t12 = ic5da7aa68a294e57(l, lid0, live, x0b, x0i, x4);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t12[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cf357adfb835b57(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(280usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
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

/// `wv_held_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dfa96545856093b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11 = [[0u8; 352]; 8];
	let mut x14: u32 = 0;
	let [mut x10, mut x12, mut x13] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x9[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		res = R([vbslq_u32(t3[0], t1[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t4 = if7e99b5d9935197d(l, lid0, live, x0, x9);
		let t5 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t5[j] != 0 { core::ptr::copy(((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
		let t6 = splat(2u32);
		let t7: R<1> = R([vcltq_u32(x10[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], x10[0], t8[0])]);
		}
		{
			t8 = R([vbslq_u32(t10[0], t6[0], t8[0])]);
		}
		let t11 = iota(0u32);
		let t12 = words1(t11);
		stj_u32(live, t8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t12[j] as usize * 352));
		let t13 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t14 = words1(t11);
		stj_u64(live, t13, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t14[j] as usize * 352));
		let t15 = Z1;
		let t16: R<1> = R([vcgtq_u32(x10[0], t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		if any(&t17) {
			let t18 = iota(x7);
			let t19 = ibc31e0c056c2255e(l, lid0, t17, x0, x1, x2, x3, x4, x5, x6, t18, x8, 0u32);
			let t20 = words1(t11);
			stj_u64(t17, t19, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t20[j] as usize * 352));
		}
		let t21 = splat(1u32);
		let t22: R<1> = R([vcgtq_u32(x10[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = iota(x7);
			let t25 = ibc31e0c056c2255e(l, lid0, t23, x0, x1, x2, x3, x4, x5, x6, t24, x8, 1u32);
			let t26 = words1(t11);
			stj_u64(t23, t25, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t26[j] as usize * 352));
		}
		x12 = ic6ab53fcbc6a6b30(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcneq_u32(x12[0], t1[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			x13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x14 = 2u32;
			let mut t29 = t27;
			loop {
				let t30 = splat(x14);
				let t31: R<1> = R([vcltq_u32(t30[0], x10[0])]);
				let t32: R<1> = R([vandq_u32(t31[0], x13[0])]);
				t29 = R([vandq_u32(t29[0], t32[0])]);
				if !any(&t29) { break; }
				let t33 = splat(x14);
				let t34 = ic1a56cf9cc48f4da(l, lid0, t29, x0, x9, x12, t33);
				let t35 = iota(x7);
				let t36 = ibc31e0c056c2255e(l, lid0, t29, x0, x1, x2, x3, x4, x5, x6, t35, x8, x14);
				let t37 = eq64(t34, t36);
				x13 = R([vbslq_u32(t29[0], t37[0], x13[0])]);
				let t38: R<1> = R([vandq_u32(t29[0], live[0])]);
				let t39 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t40: R<1> = R([vandq_u32(t27[0], x13[0])]);
			{
				res = R([vbslq_u32(t40[0], x12[0], res[0])]);
				live = R([vbicq_u32(live[0], t40[0])]);
			}
			let t41: R<1> = R([vandq_u32(t27[0], live[0])]);
			x12 = ic6ab53fcbc6a6b30(l, lid0, t41, x11.as_mut_ptr() as *const u8, 0u32);
			t27 = R([vandq_u32(t27[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t1[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e0352c6bf79f6ca(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 256);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t3, 256);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = i28af708c8d57af23(l, lid0, live, x0b, x0i, t10);
	return res;
}

/// `fx_checked_here`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e091a1103951c8c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = a1 == 4u32;
	if t0 {
		t0 = a2 == 1u32;
	}
	if t0 {
		let mut t1: bool = x2 == 1u32;
		if t1 {
			t1 = (a0.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == a3;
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

/// `rec_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e2bee9bd2254070(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 352);
	let t3 = splat(2u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 352);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `src_diff`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e6e384e8127d7f6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z1; 4];
	let mut x4_0 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i831f1dd950df02ec(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = i8608ec5963397e08(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = R([vtstq_u32(t8[0], t8[0])]);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], x3[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x3[0])]);
	{
		let t12 = splat((-1i32) as u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	if any(&t11) {
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(t11[0], x4_64[0])]);
		let t15: R<1> = R([vbicq_u32(t11[0], x4_64[0])]);
		if any(&t14) {
			let t16: R<1> = R([vsubq_u32(x2[0], x4_44[0])]);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = i1c16358baa90b734(l, lid0, t14, x4_0, t16);
			}
			t13 = R([vbslq_u32(t14[0], t17[0], t13[0])]);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = R([vbslq_u32(t15[0], t24[0], t13[0])]);
		}
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	res = t9;
	return res;
}

/// `phase_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e6fe8bab884f28e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = iota(x2i);
		let t3: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t4: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t5 = cat_w(lo(t3), lo(t4));
		let t6 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t5;
		let t7 = cat_w(lo(t6), hi(t6));
		let t8: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t9: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t10 = cat_w(t8, t9);
		let t11 = t7 + t10;
		let t12 = lda_u32(t11, t1);
		let t13: R<1> = R([vcgeq_u32(x5[0], t12[0])]);
		t1 = R([vandq_u32(t1[0], t13[0])]);
		if !any(&t1) { break; }
		let t14 = bits(&t1);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t16[j];
				let t17 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t17[j];
				let t18 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t18[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t19 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t20 = words1(x4);
				t20[j] = x4_j as u32;
				x4 = regs1(t20);
				let mut t21 = words1(x5);
				t21[j] = x5_j as u32;
				x5 = regs1(t21);
				let mut t22 = words1(x6);
				t22[j] = x6_j as u32;
				x6 = regs1(t22);
			}
			break;
		}
		let t23: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t24: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t29: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t34: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43: R<1> = R([vmulq_u32(t32[0], t42[0])]);
		let t44: R<1> = R([vaddq_u32(x6[0], t43[0])]);
		x6 = R([vbslq_u32(t1[0], t44[0], x6[0])]);
		let t45: R<1> = R([vmulq_u32(t2[0], vdupq_n_u32(280))]);
		let t46: R<1> = R([vmulhiq_u32(t2[0], vdupq_n_u32(280))]);
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t51: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55: R<1> = R([vsubq_u32(x5[0], t54[0])]);
		x5 = R([vbslq_u32(t1[0], t55[0], x5[0])]);
		let t56 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t57 = iota(x2i);
	let t58: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(280))]);
	let t59: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(280))]);
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t64: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68: R<1> = R([vmulq_u32(x5[0], t67[0])]);
	x6 = R([vaddq_u32(x6[0], t68[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(280))]);
		let t71: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(280))]);
		let t72 = cat_w(lo(t70), lo(t71));
		let t73 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t72;
		let t74 = cat_w(lo(t73), hi(t73));
		let t75: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t76: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t77 = cat_w(t75, t76);
		let t78 = t74 + t77;
		let t79 = lda_u32(t78, t69);
		let t80 = splat(x9);
		let t81: R<1> = R([vcltq_u32(t80[0], t79[0])]);
		t69 = R([vandq_u32(t69[0], t81[0])]);
		if !any(&t69) { break; }
		let t82 = bits(&t69);
		if t82.count_ones() <= 2 {
			let mut t83 = t82;
			while t83 != 0 {
				let j = t83.trailing_zeros() as usize;
				t83 &= t83 - 1;
				let t84 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t84[j];
				let t85 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t85[j];
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut x7_j: i64 = ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64;
				let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let mut x8_j: i64 = ((t87[8 + j] as u64) << 32 | t87[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut x10_j: i64 = ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64;
				let t89 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut x11_j: i64 = ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(280)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t90: i64;
					if ((x10_j) < (x7_j)) {
						t90 = x10_j;
					} else {
						t90 = x7_j;
					}
					x7_j = t90;
					let t91: i64;
					if ((x11_j) > (x8_j)) {
						t91 = x11_j;
					} else {
						t91 = x8_j;
					}
					x8_j = t91;
					let t92 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t93 = words2(x7);
				t93[j] = x7_j as u32;
				t93[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t93);
				let mut t94 = words2(x8);
				t94[j] = x8_j as u32;
				t94[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t94);
				let mut t95 = words2(x10);
				t95[j] = x10_j as u32;
				t95[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t95);
				let mut t96 = words2(x11);
				t96[j] = x11_j as u32;
				t96[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t96);
			}
			break;
		}
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 104);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 104);
		let t102 = splat(x9);
		let t103: R<1> = R([vaddq_u32(x6[0], t102[0])]);
		let t104 = splat(16u32);
		let t105: R<1> = R([vmulq_u32(t104[0], t103[0])]);
		let t106: R<1> = R([vaddq_u32(t101[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t99 + cat_w(t107, Z1);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 104);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 104);
		let t113 = splat(x9);
		let t114: R<1> = R([vaddq_u32(x6[0], t113[0])]);
		let t115: R<1> = R([vmulq_u32(t104[0], t114[0])]);
		let t116: R<1> = R([vaddq_u32(t112[0], t115[0])]);
		let t117 = splat(8u32);
		let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
		let t119: R<1> = R([t118[0]]);
		let t120 = t110 + cat_w(t119, Z1);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z2;
		let t123: R<1> = R([vandq_u32(t69[0], t121[0])]);
		let t124: R<1> = R([vbicq_u32(t69[0], t121[0])]);
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t123[0], x10[r], t122[r])));
		}
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t124[0], x7[r], t122[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t122[r], x7[r])));
		let t125 = lt64s(x8, x11);
		let mut t126 = Z2;
		let t127: R<1> = R([vandq_u32(t69[0], t125[0])]);
		let t128: R<1> = R([vbicq_u32(t69[0], t125[0])]);
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t127[0], x11[r], t126[r])));
		}
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t128[0], x8[r], t126[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t126[r], x8[r])));
		let t129: R<1> = R([vandq_u32(t69[0], live[0])]);
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(280))]);
	let t132: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(280))]);
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t137: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
	let t143 = splat64(x0 as usize as u64);
	x12 = i9b1c3f4b861184ea(l, lid0, live, t143, t142, 8u32);
	let t144 = splat(16u32);
	let t145: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t146: R<1> = R([vaddq_u32(x12[0], t145[0])]);
	let t147 = words1(t146);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t147[j] as usize * 1));
	let t148: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t149: R<1> = R([vaddq_u32(x12[0], t148[0])]);
	let t150 = splat(8u32);
	let t151: R<1> = R([vaddq_u32(t149[0], t150[0])]);
	let t152 = words1(t151);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t152[j] as usize * 1));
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

/// `ch_item_head`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e8e0a5e0a7139d8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ef80d248257e65d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6efc5e2db16a6c51(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4: &mut [R<2>; 25], x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = id0760d95519e7ff2(l, lid0, live, x0, arg2);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t1 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(32u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i242b66cb6f0cbf85(l, lid0, live, x0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = iota(0u32);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64((t12.as_ptr() as *const u8) as *const u8, t14, 168);
	(*x4)[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t15[r], (*x4)[0][r])));
	let t16 = ix_on(live, t13);
	let t17 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(8) as *const u8, t16, 168);
	(*x4)[1] = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], (*x4)[1][r])));
	let t18 = ix_on(live, t13);
	let t19 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(16) as *const u8, t18, 168);
	(*x4)[2] = R(core::array::from_fn(|r| vbslq_u32(live[0], t19[r], (*x4)[2][r])));
	let t20 = ix_on(live, t13);
	let t21 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(24) as *const u8, t20, 168);
	(*x4)[3] = R(core::array::from_fn(|r| vbslq_u32(live[0], t21[r], (*x4)[3][r])));
	let t22 = ix_on(live, t13);
	let t23 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(32) as *const u8, t22, 168);
	(*x4)[4] = R(core::array::from_fn(|r| vbslq_u32(live[0], t23[r], (*x4)[4][r])));
	let t24 = ix_on(live, t13);
	let t25 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(40) as *const u8, t24, 168);
	(*x4)[5] = R(core::array::from_fn(|r| vbslq_u32(live[0], t25[r], (*x4)[5][r])));
	let t26 = ix_on(live, t13);
	let t27 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(48) as *const u8, t26, 168);
	(*x4)[6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t27[r], (*x4)[6][r])));
	let t28 = ix_on(live, t13);
	let t29 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(56) as *const u8, t28, 168);
	(*x4)[7] = R(core::array::from_fn(|r| vbslq_u32(live[0], t29[r], (*x4)[7][r])));
	let t30 = ix_on(live, t13);
	let t31 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(64) as *const u8, t30, 168);
	(*x4)[8] = R(core::array::from_fn(|r| vbslq_u32(live[0], t31[r], (*x4)[8][r])));
	let t32 = ix_on(live, t13);
	let t33 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(72) as *const u8, t32, 168);
	(*x4)[9] = R(core::array::from_fn(|r| vbslq_u32(live[0], t33[r], (*x4)[9][r])));
	let t34 = ix_on(live, t13);
	let t35 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(80) as *const u8, t34, 168);
	(*x4)[10] = R(core::array::from_fn(|r| vbslq_u32(live[0], t35[r], (*x4)[10][r])));
	let t36 = ix_on(live, t13);
	let t37 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(88) as *const u8, t36, 168);
	(*x4)[11] = R(core::array::from_fn(|r| vbslq_u32(live[0], t37[r], (*x4)[11][r])));
	let t38 = ix_on(live, t13);
	let t39 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(96) as *const u8, t38, 168);
	(*x4)[12] = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], (*x4)[12][r])));
	let t40 = ix_on(live, t13);
	let t41 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(104) as *const u8, t40, 168);
	(*x4)[13] = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], (*x4)[13][r])));
	let t42 = ix_on(live, t13);
	let t43 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(112) as *const u8, t42, 168);
	(*x4)[14] = R(core::array::from_fn(|r| vbslq_u32(live[0], t43[r], (*x4)[14][r])));
	let t44 = ix_on(live, t13);
	let t45 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(120) as *const u8, t44, 168);
	(*x4)[15] = R(core::array::from_fn(|r| vbslq_u32(live[0], t45[r], (*x4)[15][r])));
	let t46 = ix_on(live, t13);
	let t47 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(128) as *const u8, t46, 168);
	(*x4)[16] = R(core::array::from_fn(|r| vbslq_u32(live[0], t47[r], (*x4)[16][r])));
	let t48 = ix_on(live, t13);
	let t49 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(136) as *const u8, t48, 168);
	(*x4)[17] = R(core::array::from_fn(|r| vbslq_u32(live[0], t49[r], (*x4)[17][r])));
	let t50 = ix_on(live, t13);
	let t51 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(144) as *const u8, t50, 168);
	(*x4)[18] = R(core::array::from_fn(|r| vbslq_u32(live[0], t51[r], (*x4)[18][r])));
	let t52 = ix_on(live, t13);
	let t53 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(152) as *const u8, t52, 168);
	(*x4)[19] = R(core::array::from_fn(|r| vbslq_u32(live[0], t53[r], (*x4)[19][r])));
	let t54 = ix_on(live, t13);
	let t55 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(160) as *const u8, t54, 168);
	(*x4)[20] = R(core::array::from_fn(|r| vbslq_u32(live[0], t55[r], (*x4)[20][r])));
	let t56 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	(*x4)[21] = R(core::array::from_fn(|r| vbslq_u32(live[0], t56[r], (*x4)[21][r])));
	let t57 = splat64(((x6.wrapping_add(384usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[22] = R(core::array::from_fn(|r| vbslq_u32(live[0], t57[r], (*x4)[22][r])));
	let t58 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[23] = R(core::array::from_fn(|r| vbslq_u32(live[0], t58[r], (*x4)[23][r])));
	let t59 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	(*x4)[24] = R(core::array::from_fn(|r| vbslq_u32(live[0], t59[r], (*x4)[24][r])));
	let t60 = ifaeaa7447b81b56f(l, lid0, live, x9);
	let t61 = i6874341529fc457a(l, lid0, live, x6, x9);
	let t62: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t63 = splat(1u32);
	let t64: R<1> = R([vaddq_u32(t62[0], t63[0])]);
	let t65: R<1> = R([vmulq_u32(t6[0], t64[0])]);
	let t66 = splat(t60.wrapping_add(32u32.wrapping_mul(t61)));
	let t67: R<1> = R([vaddq_u32(t66[0], t65[0])]);
	let t68 = ix_on(live, t67);
	res = ld_u32(x6 as *const u8, t68, 1);
	return res;
}

