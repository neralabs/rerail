//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0269320138a0c3e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
			let t16 = i5e0933b11dac0683(l, lid0, live, x33, x36, x37, x45, x39, x40);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x45, x39);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t21 = i2ca9c3b6b7cd0d51(l, lid0, t19, x33, x36, x37, x45, x39);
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
			let t40 = ia3080672d13df3c3(l, lid0, t32, arg5, 14u32, t39);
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
							let mut t50 = [0u32; 32];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[16 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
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
							let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x51);
							let mut t61 = [0u32; 16];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = core::mem::transmute::<[u32; 16], R<1>>(t61);
						} else {
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x51);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x51 + splat64(332u64);
							let t66: [usize; 16] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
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
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x36);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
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
						let mut t81 = [0u32; 16];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t81);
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
							let t95 = core::mem::transmute::<R<1>, [u32; 16]>(x53);
							let mut t96 = [0u32; 16];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x36, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 16], R<1>>(t96);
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
							let mut t103 = [0u32; 16];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x36, x52, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x36, x52, 2u32);
							t101 = splat(t106);
						}
						let t107: R<1>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
							let mut t110 = [0u32; 16];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = ieaeec7616aa14f91(l, lid0, splat(u32::MAX), t0.as_ptr(), t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							t107 = i2f431b0ea667ecb8(l, lid0, t100, t0.as_ptr(), t101);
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
								let t124 = core::mem::transmute::<R<1>, [u32; 16]>(x48);
								let mut x48_j: u32 = t124[j];
								let t125 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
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
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
						let mut t131 = [0u32; 16];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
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
							let mut t140 = [0u32; 16];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x58);
								t140[j] = t142;
							}
							t138 = core::mem::transmute::<[u32; 16], R<1>>(t140);
						} else {
							let t143 = if0fc942ef121545b(l, lid0, t116, x33, 520u32, x58);
							t138 = splat(t143);
						}
						let t144: R<1>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 16]>(t138);
							let mut t147 = [0u32; 16];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t146[j]);
								t147[j] = t149;
							}
							t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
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
								let mut t160 = [0u32; 16];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
							} else {
								t158 = i096ef74dacac9ace(l, lid0, t154, x33, x36, x40, x58, x60);
							}
							x61 = t158;
							let t163: R<1> = R([vceqq_u32(x61[0], t12[0])]);
							let t164: R<1> = R([vbicq_u32(t154[0], t163[0])]);
							let mut t165: R<1> = t163;
							if any(&t164) {
								let t166: R<1>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x61);
									let mut t169 = [0u32; 16];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
								} else {
									t166 = idb18e8f67e48f0a9(l, lid0, t164, x33, x36, x40, x58, x60, x61);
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
									let t187 = core::mem::transmute::<R<1>, [u32; 16]>(t183);
									let mut t188 = [0u32; 32];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[16 + j] = (t191 >> 32) as u32;
									}
									t185 = core::mem::transmute::<[u32; 32], R<2>>(t188);
								} else {
									t185 = iede743ebd9b24640(l, lid0, t174, t0.as_ptr(), t183);
								}
								x62 = t185;
								let t192 = addrs_w(x62, t174);
								let t193: R<1>;
								let t194 = bits(&t174);
								if t194.count_ones() <= 2 {
									let t195 = core::mem::transmute::<R<2>, [u32; 32]>(x62);
									let mut t196 = [0u32; 16];
									let mut t197 = t194;
									while t197 != 0 {
										let j = t197.trailing_zeros() as usize;
										t197 &= t197 - 1;
										let t198 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t195[16 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
										t196[j] = if t198 { u32::MAX } else { 0 };
									}
									t193 = core::mem::transmute::<[u32; 16], R<1>>(t196);
								} else {
									t193 = i4b7806d9e7fd4f05(l, lid0, t174, x62);
								}
								let mut t199 = Z1;
								let t200: R<1> = R([vandq_u32(t174[0], t193[0])]);
								let t201: R<1> = R([vbicq_u32(t174[0], t193[0])]);
								{
									let t202 = x62 + splat64(332u64);
									let t203: [usize; 16] = core::array::from_fn(|j| t192[j].wrapping_add(332u64 as u64 as usize));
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
											let t211 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
											let mut x63_j: u32 = t211[j];
											let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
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
						i62f18beddb83bb58(l, lid0, t224, x47, arg5, 5u32);
						live = R([vbicq_u32(live[0], t224[0])]);
					}
					let t225: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t225) {
						let t226 = cat_w(lo(x56), Z1);
						let t227 = ia3080672d13df3c3(l, lid0, t225, arg5, 15u32, t226);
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
								let mut t233 = [0u32; 32];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t236: u64 = t235 as usize as u64;
									t233[j] = t236 as u32;
									t233[16 + j] = (t236 >> 32) as u32;
								}
								t231 = core::mem::transmute::<[u32; 32], R<2>>(t233);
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
								let t243: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64) as u64 as usize));
								sta_u32(t242, t239, t12);
								let t244: R<1> = R([vandq_u32(t239[0], live[0])]);
								let t245 = x66;
								x66 = x66.wrapping_add(1u32);
							}
							let t246 = x65 + splat64(320u64);
							let t247: [usize; 16] = core::array::from_fn(|j| t238[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t246, t230, x54);
							let t248: R<1>;
							let t249 = bits(&t230);
							if t249.count_ones() <= 2 {
								let t250 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
								let mut t251 = [0u32; 16];
								let mut t252 = t249;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t250[j]);
									t251[j] = t253;
								}
								t248 = core::mem::transmute::<[u32; 16], R<1>>(t251);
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
								let t258 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
								let mut t259 = [0u32; 16];
								let mut t260 = t257;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t258[j]);
									t259[j] = t261;
								}
								t256 = core::mem::transmute::<[u32; 16], R<1>>(t259);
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
									let mut t266 = [0u32; 16];
									let mut t267 = t265;
									while t267 != 0 {
										let j = t267.trailing_zeros() as usize;
										t267 &= t267 - 1;
										let t268 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x33, 520u32, x69);
										t266[j] = t268;
									}
									t264 = core::mem::transmute::<[u32; 16], R<1>>(t266);
								} else {
									let t269 = if0fc942ef121545b(l, lid0, t230, x33, 520u32, x69);
									t264 = splat(t269);
								}
								let t270: R<1>;
								let t271 = bits(&t230);
								if t271.count_ones() <= 2 {
									let t272 = core::mem::transmute::<R<1>, [u32; 16]>(t264);
									let mut t273 = [0u32; 16];
									let mut t274 = t271;
									while t274 != 0 {
										let j = t274.trailing_zeros() as usize;
										t274 &= t274 - 1;
										let t275 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x33, t272[j]);
										t273[j] = t275;
									}
									t270 = core::mem::transmute::<[u32; 16], R<1>>(t273);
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
										let mut t286 = [0u32; 16];
										let mut t287 = t285;
										while t287 != 0 {
											let j = t287.trailing_zeros() as usize;
											t287 &= t287 - 1;
											let t288 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71);
											t286[j] = vgetq_lane_u32::<0>(t288[0]);
										}
										t284 = core::mem::transmute::<[u32; 16], R<1>>(t286);
									} else {
										t284 = i096ef74dacac9ace(l, lid0, t280, x33, x36, x40, x69, x71);
									}
									x72 = t284;
									let t289: R<1> = R([vceqq_u32(x72[0], t12[0])]);
									let t290: R<1> = R([vbicq_u32(t280[0], t289[0])]);
									let mut t291: R<1> = t289;
									if any(&t290) {
										let t292: R<1>;
										let t293 = bits(&t290);
										if t293.count_ones() <= 2 {
											let t294 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
											let mut t295 = [0u32; 16];
											let mut t296 = t293;
											while t296 != 0 {
												let j = t296.trailing_zeros() as usize;
												t296 &= t296 - 1;
												let t297 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71, t294[j]);
												t295[j] = vgetq_lane_u32::<0>(t297[0]);
											}
											t292 = core::mem::transmute::<[u32; 16], R<1>>(t295);
										} else {
											t292 = idb18e8f67e48f0a9(l, lid0, t290, x33, x36, x40, x69, x71, x72);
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
											let t306 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
											let mut t307 = [0u32; 16];
											let mut t308 = t305;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t306[j]);
												t307[j] = t309;
											}
											t304 = core::mem::transmute::<[u32; 16], R<1>>(t307);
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
											let t321 = core::mem::transmute::<R<1>, [u32; 16]>(t317);
											let mut t322 = [0u32; 32];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t321[j]);
												let t325: u64 = t324 as usize as u64;
												t322[j] = t325 as u32;
												t322[16 + j] = (t325 >> 32) as u32;
											}
											t319 = core::mem::transmute::<[u32; 32], R<2>>(t322);
										} else {
											t319 = iede743ebd9b24640(l, lid0, t300, t0.as_ptr(), t317);
										}
										x75 = t319;
										let t326 = addrs_w(x75, t300);
										let t327: R<1>;
										let t328 = bits(&t300);
										if t328.count_ones() <= 2 {
											let t329 = core::mem::transmute::<R<2>, [u32; 32]>(x75);
											let mut t330 = [0u32; 16];
											let mut t331 = t328;
											while t331 != 0 {
												let j = t331.trailing_zeros() as usize;
												t331 &= t331 - 1;
												let t332 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t329[16 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8);
												t330[j] = if t332 { u32::MAX } else { 0 };
											}
											t327 = core::mem::transmute::<[u32; 16], R<1>>(t330);
										} else {
											t327 = i4b7806d9e7fd4f05(l, lid0, t300, x75);
										}
										let mut t333 = Z1;
										let t334: R<1> = R([vandq_u32(t300[0], t327[0])]);
										let t335: R<1> = R([vbicq_u32(t300[0], t327[0])]);
										{
											let t336 = x75 + splat64(332u64);
											let t337: [usize; 16] = core::array::from_fn(|j| t326[j].wrapping_add(332u64 as u64 as usize));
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
													let t345 = core::mem::transmute::<R<1>, [u32; 16]>(x76);
													let mut x76_j: u32 = t345[j];
													let t346 = core::mem::transmute::<R<1>, [u32; 16]>(x77);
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
							    (x47.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x54)[j]);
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
						x82 = i663808a723efaf04(l, lid0, t386, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x81, x39, x40);
						let t389 = splat(4294967295u32);
						let t390: R<1> = R([vcneq_u32(x82[0], t389[0])]);
						let t391: R<1> = R([vandq_u32(t386[0], t390[0])]);
						let mut t392: R<1> = t390;
						if any(&t391) {
							let t393: R<1>;
							let t394 = bits(&t391);
							if t394.count_ones() <= 2 {
								let mut t395 = [0u32; 16];
								let mut t396 = t394;
								while t396 != 0 {
									let j = t396.trailing_zeros() as usize;
									t396 &= t396 - 1;
									let t397 = i78cacfbb2dfc687f(l, lid0, splat(u32::MAX), x33, x36, x37, x81, x39);
									t395[j] = vgetq_lane_u32::<0>(t397[0]);
								}
								t393 = core::mem::transmute::<[u32; 16], R<1>>(t395);
							} else {
								t393 = i78cacfbb2dfc687f(l, lid0, t391, x33, x36, x37, x81, x39);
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
								let t403 = core::mem::transmute::<R<1>, [u32; 16]>(x82);
								let mut t404 = [0u32; 16];
								let mut t405 = t402;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t403[j]);
									t404[j] = t406;
								}
								t401 = core::mem::transmute::<[u32; 16], R<1>>(t404);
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
							let mut t414 = [0u32; 32];
							let mut t415 = t413;
							while t415 != 0 {
								let j = t415.trailing_zeros() as usize;
								t415 &= t415 - 1;
								let t416: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t417 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t416);
								let t418: u64 = t417 as usize as u64;
								t414[j] = t418 as u32;
								t414[16 + j] = (t418 >> 32) as u32;
							}
							t412 = core::mem::transmute::<[u32; 32], R<2>>(t414);
						} else {
							let t419: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t420 = i3263a9b19f7c8ac8(l, lid0, t411, t0.as_ptr(), t419);
							t412 = splat64(t420 as usize as u64);
						}
						x83 = i315b9df1566aeb43(l, lid0, t411, t412, x80);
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
							x86 = i663808a723efaf04(l, lid0, t427, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x85, x39, x40);
							let t430: R<1> = R([vceqq_u32(x86[0], t421[0])]);
							let t431: R<1> = R([vbicq_u32(t427[0], t430[0])]);
							let mut t432: R<1> = t430;
							if any(&t431) {
								let t433: R<1>;
								let t434 = bits(&t431);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 16];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i78cacfbb2dfc687f(l, lid0, splat(u32::MAX), x33, x36, x37, x85, x39);
										t435[j] = vgetq_lane_u32::<0>(t437[0]);
									}
									t433 = core::mem::transmute::<[u32; 16], R<1>>(t435);
								} else {
									t433 = i78cacfbb2dfc687f(l, lid0, t431, x33, x36, x37, x85, x39);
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
									let t444 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
									let mut t445 = [0u32; 16];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t444[j]);
										t445[j] = t447;
									}
									t442 = core::mem::transmute::<[u32; 16], R<1>>(t445);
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
										let t464 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
										let mut t465 = [0u32; 16];
										let mut t466 = t463;
										while t466 != 0 {
											let j = t466.trailing_zeros() as usize;
											t466 &= t466 - 1;
											let t467 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t464[j]);
											t465[j] = t467;
										}
										t462 = core::mem::transmute::<[u32; 16], R<1>>(t465);
									} else {
										t462 = i13a2fef9f00fbee4(l, lid0, t461, x38, x86);
									}
									let t468: R<1> = R([vaddq_u32(x84[0], t462[0])]);
									x84 = R([vbslq_u32(t461[0], t468[0], x84[0])]);
									let t469: R<1>;
									let t470 = bits(&t461);
									if t470.count_ones() <= 2 {
										let t471 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
										let mut t472 = [0u32; 16];
										let mut t473 = t470;
										while t473 != 0 {
											let j = t473.trailing_zeros() as usize;
											t473 &= t473 - 1;
											let t474 = i99d65954ff583573(l, lid0, splat(u32::MAX), x38, t471[j]);
											t472[j] = t474;
										}
										t469 = core::mem::transmute::<[u32; 16], R<1>>(t472);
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
						let mut t486 = [0u32; 16];
						let mut t487 = t485;
						while t487 != 0 {
							let j = t487.trailing_zeros() as usize;
							t487 &= t487 - 1;
							let t488 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39, x40);
							t486[j] = vgetq_lane_u32::<0>(t488[0]);
						}
						t484 = core::mem::transmute::<[u32; 16], R<1>>(t486);
					} else {
						t484 = i5e0933b11dac0683(l, lid0, t481, x33, x36, x37, x87, x39, x40);
					}
					let t489 = splat(4294967295u32);
					let t490: R<1> = R([vceqq_u32(t484[0], t489[0])]);
					let t491: R<1> = R([vbicq_u32(t481[0], t490[0])]);
					let mut t492: R<1> = t490;
					if any(&t491) {
						let t493: R<1>;
						let t494 = bits(&t491);
						if t494.count_ones() <= 2 {
							let mut t495 = [0u32; 16];
							let mut t496 = t494;
							while t496 != 0 {
								let j = t496.trailing_zeros() as usize;
								t496 &= t496 - 1;
								let t497 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39);
								t495[j] = vgetq_lane_u32::<0>(t497[0]);
							}
							t493 = core::mem::transmute::<[u32; 16], R<1>>(t495);
						} else {
							t493 = i2ca9c3b6b7cd0d51(l, lid0, t491, x33, x36, x37, x87, x39);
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
							let mut t505 = [0u32; 16];
							let mut t506 = t504;
							while t506 != 0 {
								let j = t506.trailing_zeros() as usize;
								t506 &= t506 - 1;
								let t507 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x87, 3u32);
								t505[j] = t507;
							}
							t503 = core::mem::transmute::<[u32; 16], R<1>>(t505);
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
				    (x47.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x46)[j]);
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
							let mut t519 = [0u32; 16];
							let mut t520 = t518;
							while t520 != 0 {
								let j = t520.trailing_zeros() as usize;
								t520 &= t520 - 1;
								let t521 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39, x40);
								t519[j] = vgetq_lane_u32::<0>(t521[0]);
							}
							t517 = core::mem::transmute::<[u32; 16], R<1>>(t519);
						} else {
							t517 = i5e0933b11dac0683(l, lid0, t514, x33, x36, x37, x90, x39, x40);
						}
						let t522 = splat(x88);
						let t523: R<1> = R([vceqq_u32(t517[0], t522[0])]);
						let t524: R<1> = R([vandq_u32(t514[0], t523[0])]);
						let mut t525: R<1> = t523;
						if any(&t524) {
							let t526: R<1>;
							let t527 = bits(&t524);
							if t527.count_ones() <= 2 {
								let mut t528 = [0u32; 16];
								let mut t529 = t527;
								while t529 != 0 {
									let j = t529.trailing_zeros() as usize;
									t529 &= t529 - 1;
									let t530 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39);
									t528[j] = vgetq_lane_u32::<0>(t530[0]);
								}
								t526 = core::mem::transmute::<[u32; 16], R<1>>(t528);
							} else {
								t526 = i2ca9c3b6b7cd0d51(l, lid0, t524, x33, x36, x37, x90, x39);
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
							let mut t540 = [0u32; 32];
							let mut t541 = t539;
							while t541 != 0 {
								let j = t541.trailing_zeros() as usize;
								t541 &= t541 - 1;
								let t542: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t543 = i3263a9b19f7c8ac8(l, lid0, splat(u32::MAX), t0.as_ptr(), t542);
								let t544: u64 = t543 as usize as u64;
								t540[j] = t544 as u32;
								t540[16 + j] = (t544 >> 32) as u32;
							}
							t538 = core::mem::transmute::<[u32; 32], R<2>>(t540);
						} else {
							let t545: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t546 = i3263a9b19f7c8ac8(l, lid0, t537, t0.as_ptr(), t545);
							t538 = splat64(t546 as usize as u64);
						}
						x91 = i315b9df1566aeb43(l, lid0, t537, t538, x89);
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
								let mut t558 = [0u32; 16];
								let mut t559 = t557;
								while t559 != 0 {
									let j = t559.trailing_zeros() as usize;
									t559 &= t559 - 1;
									let t560 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39, x40);
									t558[j] = vgetq_lane_u32::<0>(t560[0]);
								}
								t556 = core::mem::transmute::<[u32; 16], R<1>>(t558);
							} else {
								t556 = i5e0933b11dac0683(l, lid0, t553, x33, x36, x37, x93, x39, x40);
							}
							let t561 = splat(x88);
							let t562: R<1> = R([vcneq_u32(t556[0], t561[0])]);
							let t563: R<1> = R([vbicq_u32(t553[0], t562[0])]);
							let mut t564: R<1> = t562;
							if any(&t563) {
								let t565: R<1>;
								let t566 = bits(&t563);
								if t566.count_ones() <= 2 {
									let mut t567 = [0u32; 16];
									let mut t568 = t566;
									while t568 != 0 {
										let j = t568.trailing_zeros() as usize;
										t568 &= t568 - 1;
										let t569 = i2ca9c3b6b7cd0d51(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39);
										t567[j] = vgetq_lane_u32::<0>(t569[0]);
									}
									t565 = core::mem::transmute::<[u32; 16], R<1>>(t567);
								} else {
									t565 = i2ca9c3b6b7cd0d51(l, lid0, t563, x33, x36, x37, x93, x39);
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
									let mut t576 = [0u32; 16];
									let mut t577 = t575;
									while t577 != 0 {
										let j = t577.trailing_zeros() as usize;
										t577 &= t577 - 1;
										let t578 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x37, x93, 3u32);
										t576[j] = t578;
									}
									t574 = core::mem::transmute::<[u32; 16], R<1>>(t576);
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
				let t592 = core::mem::transmute::<R<2>, [u32; 32]>(t591);
				let t593 = bits(&live);
				if t593 != 0 { let j = 31 - t593.leading_zeros() as usize; (x47.wrapping_add(344usize) as *mut u64).write_unaligned((t592[16 + j] as u64) << 32 | t592[j] as u64); }
			}
		}
	}
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id03f4d44820d4c38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = id1782c886322f0ba(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `wv_known`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id042711a209e12bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 2u32;
	if !t0 {
		t0 = x2 == 4u32;
	}
	let mut t1: bool = t0;
	if !t1 {
		t1 = x2 == 5u32;
	}
	res = t1;
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id06970c81a381e79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2b: *const u8, x2i: u32) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i76bfe2cf3a42919c(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t15[0], t16[0], x8[0])]);
		let t17: R<1> = R([vcneq_u32(t16[0], t0[0])]);
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vcneq_u32(x8[0], t18[0])]);
		let t20: R<1> = R([vandq_u32(t17[0], t19[0])]);
		t15 = R([vandq_u32(t15[0], t20[0])]);
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23: R<1> = R([vcltq_u32(t22[0], x8[0])]);
			t21 = R([vandq_u32(t21[0], t23[0])]);
			if !any(&t21) { break; }
			let t24: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vaddq_u32(t25[0], x4[0])]);
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t30 = splat(255u32);
			let t31: R<1> = R([vandq_u32(t29[0], t30[0])]);
			let t32: R<1> = R([vcneq_u32(t28[0], t31[0])]);
			let t33: R<1> = R([vorrq_u32(t24[0], t32[0])]);
			let t34: R<1> = R([vandq_u32(t21[0], t33[0])]);
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t34[0], t35[0], res[0])]);
				live = R([vbicq_u32(live[0], t34[0])]);
			}
			let t36: R<1> = R([vandq_u32(t21[0], live[0])]);
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = R([vsubq_u32(x4[0], t36[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		t15 = R([vandq_u32(t15[0], live[0])]);
	}
	if any(&live) {
		let t39: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t40: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_count_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id06fe57ca2fd9096(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: R<1>) -> R<2> {
	let [mut x10, mut x11] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x4 as usize as u64);
	x10 = i5fc9e3d704c246fd(l, lid0, live, t0, x9, 2u32);
	x11 = i32919e217b8ac52a(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x7, x8, x10);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(x11[0], t1[0])]);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat64(0i64 as u64);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t3[r])));
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = i6b371e870e33c626(l, lid0, t5, t13, x8);
		}
		let t14 = i1c165f4b51a4f777(l, lid0, t5, x0, x10, x11, t7);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t14[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `enc_row`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id074261748cb1de5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
    let a0: *const u8 = (x0.wrapping_add(240usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(240usize).wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(240usize).wrapping_add(64usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add((a1.wrapping_add(4u32.wrapping_mul(a2.wrapping_add(x1).wrapping_mul(a3).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned().checked_rem(a3).unwrap_or(0);
	return res;
}

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0760d95519e7ff2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `wave_retract_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0aeb04cde01260e(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let mut x42: bool = false;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x49: u32 = 0;
	let [mut x47, mut x48] = [Z1; 2];
	let mut x43 = Z2;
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
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x36 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x37 = i95883d5f5c3defea(l, lid0, live, x34);
		if ((x36) == (4u32)) {
			let mut t12: bool = (x34.wrapping_add(352usize) as *const u32).read_unaligned() == 0u32;
			if !t12 {
				t12 = (x34.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
			}
			if t12 {
				return;
			}
			x38 = (x34.wrapping_add(364usize) as *const u32).read_unaligned();
			x39 = (x34.wrapping_add(368usize) as *const u32).read_unaligned();
			x40 = 0u32;
			loop {
				if !(x40 < x37) { break; }
				x41 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *const u32).read_unaligned();
				x42 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				let mut t13: bool = x38 == 1u32;
				if t13 {
					t13 = x41 == 1u32;
				}
				let mut t14: bool = t13;
				if t14 {
					t14 = (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(4u32))) as u64) as usize) as *const u32).read_unaligned() == x39;
				}
				if t14 {
					let t15: u32;
					if x42 {
						t15 = 2u32;
					} else {
						t15 = 5u32;
					}
					(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(t15);
				} else {
					let mut t16: bool = x38 == 2u32;
					if t16 {
						t16 = x41 == 3u32;
					}
					let mut t17: bool = t16;
					if t17 {
						t17 = x42;
					}
					if t17 {
						(x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x40).wrapping_add(5u32))) as u64) as usize) as *mut u32).write_unaligned(6u32);
					}
				}
				let t18 = x40;
				x40 = x40.wrapping_add(1u32);
			}
		}
		x43 = splat64(0u64);
		x44 = 0u32;
		't19: loop {
			if !(x44 < 8u32) { break; }
			't20: {
				x45 = 0u32;
				x46 = 0u32;
				loop {
					if !(x46 < x37) { break; }
					let t21 = ic9750fd86458a92d(l, lid0, live, x33, x34, x46, x35, x36);
					if ((t21) == (x44)) {
						let t22 = x45;
						x45 = x45.wrapping_add(1u32);
					}
					let t23 = x46;
					x46 = x46.wrapping_add(1u32);
				}
				if ((x45) == (0u32)) {
					break 't20;
				}
				let t24: u32 = (arg1.wrapping_add((2u32.wrapping_add(x44) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				let t25 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), t24);
				x47 = ie0722db03522c4d4(l, lid0, live, t25, x45);
				let t26 = splat(4294967295u32);
				let t27: R<1> = R([vceqq_u32(x47[0], t26[0])]);
				let mut t28 = Z1;
				let t29: R<1> = R([vandq_u32(live[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(live[0], t27[0])]);
				{
					let t31 = splat(268435455u32);
					t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
				}
				{
					t28 = R([vbslq_u32(t30[0], x47[0], t28[0])]);
				}
				x48 = t28;
				x49 = 0u32;
				't32: loop {
					if !(x49 < x37) { break; }
					't33: {
						let t34 = ic9750fd86458a92d(l, lid0, live, x33, x34, x49, x35, x36);
						if ((t34) != (x44)) {
							break 't33;
						}
						let t35 = bits(&live);
						if t35 != 0 {
						    let j = 31 - t35.leading_zeros() as usize;
						    (x34.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x49).wrapping_add(3u32))) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x48)[j]);
						}
						let t36 = splat(268435455u32);
						let t37: R<1> = R([vcneq_u32(x48[0], t36[0])]);
						let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
						{
							let t39 = x48;
							x48 = R([vsubq_u32(x48[0], t38[0])]);
							let t40 = x43 + splat64(1u64);
							let t41 = x43;
							x43 = R(core::array::from_fn(|r| vbslq_u32(t38[0], t40[r], x43[r])));
						}
					}
					let t42 = x49;
					x49 = x49.wrapping_add(1u32);
				}
			}
			let t43 = x44;
			x44 = x44.wrapping_add(1u32);
		}
		let t44 = splat64((x34.wrapping_add(344usize) as *const u64).read_unaligned()) + x43;
		let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
		let t46 = bits(&live);
		if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; (x34.wrapping_add(344usize) as *mut u64).write_unaligned((t45[16 + j] as u64) << 32 | t45[j] as u64); }
	}
}

/// `phase_seal`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0bb95b3f79a5303(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(200usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(176usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i5078e54ba99591d7(l, lid0, live, x0, x2);
		x5 = i089732c819d78a5d(l, lid0, live, t0.as_ptr());
		let t1 = i5f24ed675e925d7d(l, lid0, live, x2);
		x6 = iae1f517d99912b43(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x2);
		let t3 = iae1f517d99912b43(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = i3263a9b19f7c8ac8(l, lid0, live, x0, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i31094903b6b44f74(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = iedee0d3deb05e4c3(l, lid0, live, x0, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = idb16c44b2d552bb4(l, lid0, live, a2);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `consolidate_ranks_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0c17d14f64d8708(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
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
							let t25 = iea4cd7ba1c99c4e8(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iea4cd7ba1c99c4e8(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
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

/// `sk_decode_cleared`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id108aef39f1876cd(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	x4 = iabc73413a0e093b6(l, lid0, x0, x1, x2, x3, 1i32 != 0);
	if !(x4) {
		iea1a89895a6ffe6b(l, lid0, x0);
	}
	res = x4;
	return res;
}

/// `k0_is_statement`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id11f8d3a283c7a17(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z1;
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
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
				let t9 = i0218fc55887bb133(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(j as u32));
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
		} else {
			let t10 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			let t11 = splat64(x0.wrapping_add(32usize) as usize as u64);
			let t12 = splat64((x0.wrapping_add(8usize) as *const *const u8).read_unaligned() as usize as u64);
			t5 = iec64986a8c1cdf97(l, lid0, t3, t10, t11, t12, t0);
		}
		let t13: R<1> = R([vceqq_u32(t5[0], t1[0])]);
		t4 = R([vbslq_u32(t3[0], t13[0], t4[0])]);
	}
	let t14: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t15: R<1> = t4;
	if any(&t14) {
		let t16: R<1>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = id48890db236436d1(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(j as u32));
				t18[j] = vgetq_lane_u32::<0>(t20[0]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t16 = i7195e297aa751e0d(l, lid0, t14, t21, t0);
		}
		t15 = R([vbslq_u32(t14[0], t16[0], t15[0])]);
	}
	res = t15;
	return res;
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id16b9ea3d5bf994a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 280);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 280);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t12 = [0u32; 32];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i7f8f3c5b407f6c16(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 280);
			let t22 = idddae1fd1fc42fb7(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t22[r], t17[r])));
		}
		if any(&t19) {
			let t23 = i6f65989250b28feb(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t23[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1782c886322f0ba(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7d67aec9254d7816(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], t0[0])]);
	let t3 = splat(336u32);
	let t4: R<1> = R([vaddq_u32(t3[0], t2[0])]);
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1a44b96b028ed27(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i0811a12302195364(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = id6d10e6e1b432ac2(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	i5c05dbb613faea48(l, lid0, live, x0);
	x3 = id6d10e6e1b432ac2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1db265a9d65487c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = if9d96bdcd169dfc8(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1f8bbe4306628bb(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = ix_on(live, t14);
		let t24 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t23, 104);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t25, 104);
		x37 = i869658fcd4733343(l, lid0, live, t22, 32u32, t24, t26);
		let t27 = ix_on(live, t14);
		let t28 = ld_u64((t12.as_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t27, 208);
		let t29 = i74984a7de449e320(l, lid0, live, t28);
		let t30 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t1[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i10e20b43aee6eb82(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35);
			if610ec03765b4c45(l, lid0, t33, t12.as_ptr() as *const u8, 0u32, x35, t34.as_ptr() as *const u8, 0u32, x32);
		}
		let t35 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t36: R<1> = R([vcltq_u32(t1[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			ib24a067230825bee(l, lid0, t37, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x35, x32);
		}
		let t38 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t39 = ix_on(live, t14);
		let t40 = ld_u32((t38.as_ptr() as *const u8) as *const u8, t39, 216);
		let t41 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t42 = ix_on(live, t14);
		let t43 = ld_u32((t41.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t42, 216);
		let t44: R<1> = R([vaddq_u32(t40[0], t43[0])]);
		let t45 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46: R<1> = R([vmulq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vcltq_u32(t1[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(live[0], t47[0])]);
		if any(&t48) {
			let t49 = i10e20b43aee6eb82(l, lid0, t48, t12.as_ptr() as *const u8, 0u32, x35);
			i3c469bd0ecb45a05(l, lid0, t48, x35, t20.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x37, x32);
		}
		let t50 = ic85aaf6ebadab4d8(l, lid0, live, t12.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 216);
		let t53 = i10e20b43aee6eb82(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x35);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t54, 472);
		let t56 = splat(1u32);
		let t57: R<1> = R([vaddq_u32(t55[0], t56[0])]);
		let t58: R<1> = R([vmulq_u32(t52[0], t57[0])]);
		let t59: R<1> = R([vcltq_u32(t1[0], t58[0])]);
		let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
		if any(&t60) {
			let t61 = i10e20b43aee6eb82(l, lid0, t60, t12.as_ptr() as *const u8, 0u32, x35);
			let t62 = bits(&t60);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x37);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					let t65: *const u8 = ((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t66: *const u8 = ((t61.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(472));
					ie8b46ff15853b96b(l, lid0, x35, t65, t66, t63[j], x32.wrapping_add(j as u32));
				}
			} else {
				i63a84d8afbe4f447(l, lid0, t60, x35, t20.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x37, x32);
			}
		}
	}
}

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1fd659833815771(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i6d4dcf74a42e8bc3(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `rel_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id264b52d28a95918(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg5: *const u8, x2: u32, x3: R<1>, x4: u32, x5: bool) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2 = ix_on(live, t1);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	let t3 = splat(1u32);
	let t4: R<1> = R([vcgtq_u32(x6[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		t5 = R([vbslq_u32(t6[0], x6[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x7 = t5;
	let t8: u32;
	if ((x4) > (16u32)) {
		t8 = x4;
	} else {
		t8 = 16u32;
	}
	x8 = t8;
	let t9 = splat(16u32);
	let t10: R<1> = R([vmulq_u32(t9[0], x7[0])]);
	let t11 = splat(8u32);
	x9 = i3e6e9b964ce93391(l, lid0, live, arg5, x2, t10, t11);
	x10 = i54a9183b7f36eda7(l, lid0, live, arg5, x2, 120u32.wrapping_mul(x8), 8u32);
	let t12 = splat(4294967295u32);
	let t13: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t14: R<1> = R([vceqq_u32(x10[0], t12[0])]);
	let t15: R<1> = R([vorrq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([vandq_u32(live[0], t15[0])]);
	{
		let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t16[0], t17[0], res[0])]);
		live = R([vbicq_u32(live[0], t16[0])]);
	}
	if any(&live) {
		x11 = 0u32;
		let mut t18 = live;
		loop {
			let t19 = splat(x11);
			let t20: R<1> = R([vcltq_u32(t19[0], x6[0])]);
			t18 = R([vandq_u32(t18[0], t20[0])]);
			if !any(&t18) { break; }
			let t21 = splat(16u32.wrapping_mul(x11));
			let t22: R<1> = R([vaddq_u32(x9[0], t21[0])]);
			let t23 = splat64(9223372036854775807i64 as u64);
			let t24 = words1(t22);
			stj_u64(t18, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
			let t25 = splat(16u32.wrapping_mul(x11));
			let t26: R<1> = R([vaddq_u32(x9[0], t25[0])]);
			let t27: R<1> = R([vaddq_u32(t26[0], t11[0])]);
			let t28 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			let t29 = words1(t27);
			stj_u64(t18, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
			let t30: R<1> = R([vandq_u32(t18[0], live[0])]);
			let t31 = x11;
			x11 = x11.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 120u32.wrapping_mul(x8)) { break; }
			let t32 = splat(x12);
			let t33: R<1> = R([vaddq_u32(x10[0], t32[0])]);
			let t34 = splat64(0u64);
			let t35 = words1(t33);
			stj_u64(live, t34, |j| (x0 as *mut u8).add(t35[j] as usize * 1));
			x12 = x12.wrapping_add(8u32);
		}
		let t36 = splat(120u32);
		let t37: R<1> = R([vaddq_u32(x3[0], t36[0])]);
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t39[j], t40[j], t41[j], 8u32);
			}
		} else {
			ie9bd61efa50485c8(l, lid0, live, x0, t37, x9, x6, 8u32);
		}
		let t43 = splat(112u32);
		let t44: R<1> = R([vaddq_u32(x3[0], t43[0])]);
		let t45 = bits(&live);
		if t45.count_ones() <= 2 {
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
			let t47 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t46[j], t47[j], x8, 8u32);
			}
		} else {
			let t49 = splat(x8);
			ie9bd61efa50485c8(l, lid0, live, x0, t44, x10, t49, 8u32);
		}
		if x5 {
			let t50: R<1> = R([vmulq_u32(t11[0], x7[0])]);
			x13 = i3e6e9b964ce93391(l, lid0, live, arg5, x2, t50, t11);
			let t51: R<1> = R([vceqq_u32(x13[0], t12[0])]);
			let t52: R<1> = R([vandq_u32(live[0], t51[0])]);
			{
				let t53 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			if any(&live) {
				x14 = 0u32;
				let mut t54 = live;
				loop {
					let t55 = splat(x14);
					let t56: R<1> = R([vcltq_u32(t55[0], x7[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = splat(8u32.wrapping_mul(x14));
					let t58: R<1> = R([vaddq_u32(x13[0], t57[0])]);
					let t59 = splat64(0u64);
					let t60 = words1(t58);
					stj_u64(t54, t59, |j| (x0 as *mut u8).add(t60[j] as usize * 1));
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t63 = splat(216u32);
				let t64: R<1> = R([vaddq_u32(x3[0], t63[0])]);
				let t65: R<1> = R([vmulq_u32(t11[0], x6[0])]);
				let t66 = bits(&live);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<1>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
					let t69 = core::mem::transmute::<R<1>, [u32; 16]>(t65);
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t67[j], t68[j], t69[j], 1u32);
					}
				} else {
					ie9bd61efa50485c8(l, lid0, live, x0, t64, x13, t65, 1u32);
				}
			}
		}
		if any(&live) {
			let t71 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t71[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

