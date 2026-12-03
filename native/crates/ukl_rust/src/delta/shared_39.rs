//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`.
pub(super) unsafe fn icb3e49be0ce4d488(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let [mut x42, mut x46, mut x48, mut x49, mut x53, mut x54, mut x55, mut x56, mut x59, mut x61, mut x63, mut x64, mut x67, mut x68, mut x70, mut x72, mut x73, mut x74, mut x76, mut x77, mut x80, mut x82, mut x83, mut x84, mut x86, mut x89, mut x91, mut x92] = [Z2; 28];
	let [mut x44, mut x51, mut x62, mut x65, mut x75] = [Z4; 5];
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x36 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x37 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x38 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x39 = (arg2 as *const u32).read_unaligned();
		x40 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x41 = ib088d4c63183690b(l, lid0, live, x37);
		let t12 = Z2;
		x42 = t12;
		let t13 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i3155d5f1660c1e67(l, lid0, live, arg1, t13, t14, 5u32, x40, 2u32);
		x44 = splat64(0u64);
		x45 = 0u32;
		loop {
			if !(x45 < x41) { break; }
			let t16 = i343a98448a0b0659(l, lid0, live, x33, x36, x37, x45, x39, x40);
			let t17 = splat(4294967295u32);
			let t18 = cne_r(t16, t17);
			let t19 = live & t18;
			let mut t20: R<2> = t18;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i14c9300c496579f2(l, lid0, splat(u32::MAX), x33, x36, x37, x45, x39);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = regs2(t23);
				} else {
					t21 = i14c9300c496579f2(l, lid0, t19, x33, x36, x37, x45, x39);
				}
				t20 = bsl_r(t19, t21, t20);
			}
			let t26 = live & t20;
			{
				let t27 = x42;
				x42 = x42 - t26;
			}
			let t28 = x45;
			x45 = x45.wrapping_add(1u32);
		}
		let t29 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = id97af64fc56f8a79(l, lid0, live, t29);
		x46 = splat(t30);
		let t31 = cgt_r(x42, t12);
		let t32 = live & t31;
		let mut t33: R<2> = t31;
		if any(&t32) {
			let t34 = x46 + x42;
			let t35 = splat(32u32);
			let t36 = t35 * t34;
			let t37 = splat(448u32);
			let t38 = t37 + t36;
			let t39 = cat_w(lo(t38), Z2);
			let t40 = i2157be426e72becd(l, lid0, t32, arg5, 14u32, t39);
			let t41 = !t40;
			t33 = bsl_r(t32, t41, t33);
		}
		let t42 = live & t33;
		{
			live = live & !t42;
		}
		if any(&live) {
			x47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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
					let mut t44 = Z2;
					let t45 = icc4d9245d95b658a(l, lid0, live, x36, x40.wrapping_mul(8u32).wrapping_add(x50));
					if !(t45) {
						t44 = t44 | live;
					}
					let t46: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t44[r])));
					if any(&t46) {
						let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x49 = bsl_r(t46, t47, x49);
						let t48: R<4>;
						let t49 = bits(&t46);
						if t49.count_ones() <= 2 {
							let mut t50 = [0u32; 16];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[8 + j] = (t54 >> 32) as u32;
							}
							t48 = regs4(t50);
						} else {
							let t55: u32 = (arg1.wrapping_add((5u32.wrapping_add(x50) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t56 = if229e26828adcf7e(l, lid0, t46, t0.as_ptr(), t55);
							t48 = splat64(t56 as usize as u64);
						}
						x51 = t48;
						let t57 = addrs_w(x51, t46);
						let t58: R<2>;
						let t59 = bits(&t46);
						if t59.count_ones() <= 2 {
							let t60 = words4(x51);
							let mut t61 = [0u32; 8];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = regs2(t61);
						} else {
							t58 = idf1bf0d3e4699a50(l, lid0, t46, x51);
						}
						let t64 = t46 & t58;
						{
							let t65 = x51 + splat64(332u64);
							let t66: [usize; 8] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
							let t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
							let t68 = x48 + t67;
							x48 = bsl_r(t64, t68, x48);
						}
					}
					let t69 = x50;
					x50 = x50.wrapping_add(1u32);
				}
				x52 = 0u32;
				let mut t70 = live;
				loop {
					let t71: R<2>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 8];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x36);
							t73[j] = t75;
						}
						t71 = regs2(t73);
					} else {
						let t76 = i5970ec8cf571d498(l, lid0, t70, x36);
						t71 = splat(t76);
					}
					let t77 = splat(x52);
					let t78 = clt_r(t77, t71);
					t70 = t70 & t78;
					if !any(&t70) { break; }
					let t79: R<2>;
					let t80 = bits(&t70);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 8];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x36, x52, 4u32);
							t81[j] = t83;
						}
						t79 = regs2(t81);
					} else {
						let t84 = i4e5e03d51a50f3d7(l, lid0, t70, x36, x52, 4u32);
						t79 = splat(t84);
					}
					x53 = t79;
					let t85 = splat(4294967295u32);
					let t86 = cne_r(x53, t85);
					let t87: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32(-3))));
					let t88 = splat(x40);
					let t89 = ceq_r(t87, t88);
					let t90 = t86 & t89;
					let t91 = t70 & t90;
					let mut t92: R<2> = t90;
					if any(&t91) {
						let t93: R<2>;
						let t94 = bits(&t91);
						if t94.count_ones() <= 2 {
							let t95 = words2(x53);
							let mut t96 = [0u32; 8];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x36, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = regs2(t96);
						} else {
							let t99 = splat64(x36 as usize as u64);
							t93 = i8012ae76150c141c(l, lid0, t91, t99, x53);
						}
						t92 = bsl_r(t91, t93, t92);
					}
					let t100 = t70 & t92;
					if any(&t100) {
						let t101: R<2>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let mut t103 = [0u32; 8];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x36, x52, 2u32);
								t103[j] = t105;
							}
							t101 = regs2(t103);
						} else {
							let t106 = i4e5e03d51a50f3d7(l, lid0, t100, x36, x52, 2u32);
							t101 = splat(t106);
						}
						let t107: R<2>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = words2(t101);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = id4f5827acb9c9941(l, lid0, splat(u32::MAX), t0.as_ptr(), t109[j]);
								t110[j] = t112;
							}
							t107 = regs2(t110);
						} else {
							t107 = idff7eb1daeb7ba93(l, lid0, t100, t0.as_ptr(), t101);
						}
						let t113 = x48 + t107;
						x48 = bsl_r(t100, t113, x48);
					}
					let t114 = t70 & live;
					let t115 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t116 = live & x49;
				if any(&t116) {
					let t117 = splat(16u32);
					x54 = t117;
					let mut t118 = t116;
					loop {
						let t119 = splat(2u32);
						let t120 = t119 * x48;
						let t121 = clt_r(x54, t120);
						t118 = t118 & t121;
						if !any(&t118) { break; }
						let t122 = bits(&t118);
						if t122.count_ones() <= 2 {
							let mut t123 = t122;
							while t123 != 0 {
								let j = t123.trailing_zeros() as usize;
								t123 &= t123 - 1;
								let t124 = words2(x48);
								let mut x48_j: u32 = t124[j];
								let t125 = words2(x54);
								let mut x54_j: u32 = t125[j];
								loop {
									if !(x54_j < 2u32.wrapping_mul(x48_j)) { break; }
									x54_j = x54_j.wrapping_mul(2u32);
								}
								let mut t126 = words2(x54);
								t126[j] = x54_j as u32;
								x54 = regs2(t126);
							}
							break;
						}
						let t127 = x54 * t119;
						x54 = bsl_r(t118, t127, x54);
					}
					x55 = t12;
					let t128: R<2>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = words2(x54);
						let mut t131 = [0u32; 8];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = regs2(t131);
					} else {
						t128 = i74cc5bcae0ac2465(l, lid0, t116, x54);
					}
					let t134 = splat(4u32);
					let t135 = t128 + t134;
					let t136 = splat(160u32);
					x56 = t135 + t136;
					x57 = (x33.wrapping_add(520usize) as *const u32).read_unaligned();
					x58 = 0u32;
					't137: loop {
						if !(x58 < x57) { break; }
						let t138: R<2>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 8];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = id0261111f972eda2(l, lid0, splat(u32::MAX), x33, 520u32, x58);
								t140[j] = t142;
							}
							t138 = regs2(t140);
						} else {
							let t143 = id0261111f972eda2(l, lid0, t116, x33, 520u32, x58);
							t138 = splat(t143);
						}
						let t144: R<2>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = words2(t138);
							let mut t147 = [0u32; 8];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x33, t146[j]);
								t147[j] = t149;
							}
							t144 = regs2(t147);
						} else {
							let t150 = splat64(x33 as usize as u64);
							t144 = i3235ebf0dfd9f4aa(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152 = t144 + t151;
						let t153 = ix_on(t116, t152);
						x59 = ld_u32(x33 as *const u8, t153, 1);
						x60 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x60);
							let t156 = clt_r(t155, x59);
							t154 = t154 & t156;
							if !any(&t154) { break; }
							let mut t157 = Z2;
							let t158: R<2>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 8];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = regs2(t160);
							} else {
								t158 = ic2b53ac4928f2e10(l, lid0, t154, x33, x36, x40, x58, x60);
							}
							x61 = t158;
							let t163 = ceq_r(x61, t12);
							let t164 = t154 & !t163;
							let mut t165: R<2> = t163;
							if any(&t164) {
								let t166: R<2>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = words2(x61);
									let mut t169 = [0u32; 8];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x33, x36, x40, x58, x60, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = regs2(t169);
								} else {
									t166 = i0d6a1372de3724cd(l, lid0, t164, x33, x36, x40, x58, x60, x61);
								}
								let t172 = !t166;
								t165 = bsl_r(t164, t172, t165);
							}
							let t173 = t154 & t165;
							if any(&t173) {
								t157 = t157 | t173;
							}
							let t174: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t154[r], live[r]), t157[r])));
							if any(&t174) {
								let t175 = splat(1u32);
								let t176 = x61 - t175;
								let t177 = splat(255u32);
								let t178 = t176 & t177;
								let t179 = splat(5u32);
								let t180 = t179 + t178;
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z2;
								let t184 = words2(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<4>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = words2(t183);
									let mut t188 = [0u32; 16];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[8 + j] = (t191 >> 32) as u32;
									}
									t185 = regs4(t188);
								} else {
									t185 = i81357dfff88ca4fe(l, lid0, t174, t0.as_ptr(), t183);
								}
								x62 = t185;
								let t192 = addrs_w(x62, t174);
								let t193: R<2>;
								let t194 = bits(&t174);
								if t194.count_ones() <= 2 {
									let t195 = words4(x62);
									let mut t196 = [0u32; 8];
									let mut t197 = t194;
									while t197 != 0 {
										let j = t197.trailing_zeros() as usize;
										t197 &= t197 - 1;
										let t198 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t195[8 + j] as u64) << 32 | t195[j] as u64) as usize as *const u8);
										t196[j] = if t198 { u32::MAX } else { 0 };
									}
									t193 = regs2(t196);
								} else {
									t193 = idf1bf0d3e4699a50(l, lid0, t174, x62);
								}
								let mut t199 = Z2;
								let t200 = t174 & t193;
								let t201 = t174 & !t193;
								{
									let t202 = x62 + splat64(332u64);
									let t203: [usize; 8] = core::array::from_fn(|j| t192[j].wrapping_add(332u64 as u64 as usize));
									let t204 = ldj_u32(|j| (t203[j] as *const u8) as *const u8);
									t199 = bsl_r(t200, t204, t199);
								}
								{
									t199 = bsl_r(t201, t12, t199);
								}
								x63 = t199;
								x64 = t117;
								let mut t205 = t174;
								loop {
									let t206 = splat(2u32);
									let t207 = t206 * x63;
									let t208 = clt_r(x64, t207);
									t205 = t205 & t208;
									if !any(&t205) { break; }
									let t209 = bits(&t205);
									if t209.count_ones() <= 2 {
										let mut t210 = t209;
										while t210 != 0 {
											let j = t210.trailing_zeros() as usize;
											t210 &= t210 - 1;
											let t211 = words2(x63);
											let mut x63_j: u32 = t211[j];
											let t212 = words2(x64);
											let mut x64_j: u32 = t212[j];
											loop {
												if !(x64_j < 2u32.wrapping_mul(x63_j)) { break; }
												x64_j = x64_j.wrapping_mul(2u32);
											}
											let mut t213 = words2(x64);
											t213[j] = x64_j as u32;
											x64 = regs2(t213);
										}
										break;
									}
									let t214 = x64 * t206;
									x64 = bsl_r(t205, t214, x64);
								}
								let t215 = x55;
								x55 = x55 - t174;
								let t216 = x64 + x63;
								let t217 = t134 * t216;
								let t218 = x56 + t217;
								x56 = bsl_r(t174, t218, x56);
							}
							let t219 = t154 & live;
							let t220 = x60;
							x60 = x60.wrapping_add(1u32);
						}
						let t221 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t222 = splat(8u32);
					let t223 = cgt_r(x55, t222);
					let t224 = t116 & t223;
					if any(&t224) {
						i7c8dbbaff806e537(l, lid0, t224, x47, arg5, 5u32);
						live = live & !t224;
					}
					let t225 = t116 & live;
					if any(&t225) {
						let t226 = cat_w(lo(x56), Z2);
						let t227 = i2157be426e72becd(l, lid0, t225, arg5, 15u32, t226);
						let t228 = !t227;
						let t229 = t225 & t228;
						{
							live = live & !t229;
						}
						let t230 = t225 & live;
						if any(&t230) {
							let t231: R<4>;
							let t232 = bits(&t230);
							if t232.count_ones() <= 2 {
								let mut t233 = [0u32; 16];
								let mut t234 = t232;
								while t234 != 0 {
									let j = t234.trailing_zeros() as usize;
									t234 &= t234 - 1;
									let t235 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t236: u64 = t235 as usize as u64;
									t233[j] = t236 as u32;
									t233[8 + j] = (t236 >> 32) as u32;
								}
								t231 = regs4(t233);
							} else {
								let t237 = if229e26828adcf7e(l, lid0, t230, t0.as_ptr(), (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t231 = splat64(t237 as usize as u64);
							}
							x65 = t231;
							let t238 = addrs_w(x65, t230);
							x66 = 0u32;
							let mut t239 = t230;
							loop {
								let t240 = splat(x66);
								let t241 = clt_r(t240, x54);
								t239 = t239 & t241;
								if !any(&t239) { break; }
								let t242 = x65 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64);
								let t243: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x66)) as u64) as u64 as usize));
								sta_u32(t242, t239, t12);
								let t244 = t239 & live;
								let t245 = x66;
								x66 = x66.wrapping_add(1u32);
							}
							let t246 = x65 + splat64(320u64);
							let t247: [usize; 8] = core::array::from_fn(|j| t238[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t246, t230, x54);
							let t248: R<2>;
							let t249 = bits(&t230);
							if t249.count_ones() <= 2 {
								let t250 = words2(x54);
								let mut t251 = [0u32; 8];
								let mut t252 = t249;
								while t252 != 0 {
									let j = t252.trailing_zeros() as usize;
									t252 &= t252 - 1;
									let t253 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t250[j]);
									t251[j] = t253;
								}
								t248 = regs2(t251);
							} else {
								t248 = i74cc5bcae0ac2465(l, lid0, t230, x54);
							}
							let t254: R<2> = lo(t248);
							let t255 = x65 + cat_w(t254, Z2);
							sta_u32(t255, t230, x55);
							x67 = t12;
							let t256: R<2>;
							let t257 = bits(&t230);
							if t257.count_ones() <= 2 {
								let t258 = words2(x54);
								let mut t259 = [0u32; 8];
								let mut t260 = t257;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t258[j]);
									t259[j] = t261;
								}
								t256 = regs2(t259);
							} else {
								t256 = i74cc5bcae0ac2465(l, lid0, t230, x54);
							}
							let t262 = t256 + t134;
							x68 = t262 + t136;
							x69 = 0u32;
							't263: loop {
								if !(x69 < x57) { break; }
								let t264: R<2>;
								let t265 = bits(&t230);
								if t265.count_ones() <= 2 {
									let mut t266 = [0u32; 8];
									let mut t267 = t265;
									while t267 != 0 {
										let j = t267.trailing_zeros() as usize;
										t267 &= t267 - 1;
										let t268 = id0261111f972eda2(l, lid0, splat(u32::MAX), x33, 520u32, x69);
										t266[j] = t268;
									}
									t264 = regs2(t266);
								} else {
									let t269 = id0261111f972eda2(l, lid0, t230, x33, 520u32, x69);
									t264 = splat(t269);
								}
								let t270: R<2>;
								let t271 = bits(&t230);
								if t271.count_ones() <= 2 {
									let t272 = words2(t264);
									let mut t273 = [0u32; 8];
									let mut t274 = t271;
									while t274 != 0 {
										let j = t274.trailing_zeros() as usize;
										t274 &= t274 - 1;
										let t275 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x33, t272[j]);
										t273[j] = t275;
									}
									t270 = regs2(t273);
								} else {
									let t276 = splat64(x33 as usize as u64);
									t270 = i3235ebf0dfd9f4aa(l, lid0, t230, t276, t264);
								}
								let t277 = splat(24u32);
								let t278 = t270 + t277;
								let t279 = ix_on(t230, t278);
								x70 = ld_u32(x33 as *const u8, t279, 1);
								x71 = 1u32;
								let mut t280 = t230;
								loop {
									let t281 = splat(x71);
									let t282 = clt_r(t281, x70);
									t280 = t280 & t282;
									if !any(&t280) { break; }
									let mut t283 = Z2;
									let t284: R<2>;
									let t285 = bits(&t280);
									if t285.count_ones() <= 2 {
										let mut t286 = [0u32; 8];
										let mut t287 = t285;
										while t287 != 0 {
											let j = t287.trailing_zeros() as usize;
											t287 &= t287 - 1;
											let t288 = ic2b53ac4928f2e10(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71);
											t286[j] = vgetq_lane_u32::<0>(t288[0]);
										}
										t284 = regs2(t286);
									} else {
										t284 = ic2b53ac4928f2e10(l, lid0, t280, x33, x36, x40, x69, x71);
									}
									x72 = t284;
									let t289 = ceq_r(x72, t12);
									let t290 = t280 & !t289;
									let mut t291: R<2> = t289;
									if any(&t290) {
										let t292: R<2>;
										let t293 = bits(&t290);
										if t293.count_ones() <= 2 {
											let t294 = words2(x72);
											let mut t295 = [0u32; 8];
											let mut t296 = t293;
											while t296 != 0 {
												let j = t296.trailing_zeros() as usize;
												t296 &= t296 - 1;
												let t297 = ifdcd743e7e9dcd35(l, lid0, splat(u32::MAX), x33, x36, x40, x69, x71, t294[j]);
												t295[j] = vgetq_lane_u32::<0>(t297[0]);
											}
											t292 = regs2(t295);
										} else {
											t292 = i0d6a1372de3724cd(l, lid0, t290, x33, x36, x40, x69, x71, x72);
										}
										let t298 = !t292;
										t291 = bsl_r(t290, t298, t291);
									}
									let t299 = t280 & t291;
									if any(&t299) {
										t283 = t283 | t299;
									}
									let t300: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t280[r], live[r]), t283[r])));
									if any(&t300) {
										let t301 = splat(1u32);
										let t302 = x72 - t301;
										let t303 = splat(255u32);
										x73 = t302 & t303;
										let t304: R<2>;
										let t305 = bits(&t300);
										if t305.count_ones() <= 2 {
											let t306 = words2(x54);
											let mut t307 = [0u32; 8];
											let mut t308 = t305;
											while t308 != 0 {
												let j = t308.trailing_zeros() as usize;
												t308 &= t308 - 1;
												let t309 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t306[j]);
												t307[j] = t309;
											}
											t304 = regs2(t307);
										} else {
											t304 = i74cc5bcae0ac2465(l, lid0, t300, x54);
										}
										let t310 = t304 + t134;
										let t311 = splat(20u32);
										let t312 = t311 * x67;
										x74 = t310 + t312;
										let t313 = splat(5u32);
										let t314 = t313 + x73;
										let t315 = ix_on(t300, t314);
										let t316 = arg1 as *const u32;
										let mut t317 = Z2;
										let t318 = words2(t315);
										t317 = ldj_u32(|j| t316.add(t318[j] as usize) as *const u8);
										let t319: R<4>;
										let t320 = bits(&t300);
										if t320.count_ones() <= 2 {
											let t321 = words2(t317);
											let mut t322 = [0u32; 16];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t321[j]);
												let t325: u64 = t324 as usize as u64;
												t322[j] = t325 as u32;
												t322[8 + j] = (t325 >> 32) as u32;
											}
											t319 = regs4(t322);
										} else {
											t319 = i81357dfff88ca4fe(l, lid0, t300, t0.as_ptr(), t317);
										}
										x75 = t319;
										let t326 = addrs_w(x75, t300);
										let t327: R<2>;
										let t328 = bits(&t300);
										if t328.count_ones() <= 2 {
											let t329 = words4(x75);
											let mut t330 = [0u32; 8];
											let mut t331 = t328;
											while t331 != 0 {
												let j = t331.trailing_zeros() as usize;
												t331 &= t331 - 1;
												let t332 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8);
												t330[j] = if t332 { u32::MAX } else { 0 };
											}
											t327 = regs2(t330);
										} else {
											t327 = idf1bf0d3e4699a50(l, lid0, t300, x75);
										}
										let mut t333 = Z2;
										let t334 = t300 & t327;
										let t335 = t300 & !t327;
										{
											let t336 = x75 + splat64(332u64);
											let t337: [usize; 8] = core::array::from_fn(|j| t326[j].wrapping_add(332u64 as u64 as usize));
											let t338 = ldj_u32(|j| (t337[j] as *const u8) as *const u8);
											t333 = bsl_r(t334, t338, t333);
										}
										{
											t333 = bsl_r(t335, t12, t333);
										}
										x76 = t333;
										x77 = t117;
										let mut t339 = t300;
										loop {
											let t340 = splat(2u32);
											let t341 = t340 * x76;
											let t342 = clt_r(x77, t341);
											t339 = t339 & t342;
											if !any(&t339) { break; }
											let t343 = bits(&t339);
											if t343.count_ones() <= 2 {
												let mut t344 = t343;
												while t344 != 0 {
													let j = t344.trailing_zeros() as usize;
													t344 &= t344 - 1;
													let t345 = words2(x76);
													let mut x76_j: u32 = t345[j];
													let t346 = words2(x77);
													let mut x77_j: u32 = t346[j];
													loop {
														if !(x77_j < 2u32.wrapping_mul(x76_j)) { break; }
														x77_j = x77_j.wrapping_mul(2u32);
													}
													let mut t347 = words2(x77);
													t347[j] = x77_j as u32;
													x77 = regs2(t347);
												}
												break;
											}
											let t348 = x77 * t340;
											x77 = bsl_r(t339, t348, x77);
										}
										let t349 = x74 + t12;
										let t350: R<2> = lo(t349);
										let t351 = x65 + cat_w(t350, Z2);
										sta_u32(t351, t300, x73);
										let t352 = x72 - t301;
										let t353: R<2> = R(core::array::from_fn(|r| vshlq_u32(t352[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t354 = x74 + t134;
										let t355: R<2> = lo(t354);
										let t356 = x65 + cat_w(t355, Z2);
										sta_u32(t356, t300, t353);
										let t357 = x74 + t222;
										let t358: R<2> = lo(t357);
										let t359 = x65 + cat_w(t358, Z2);
										sta_u32(t359, t300, x77);
										let t360 = splat(12u32);
										let t361 = x74 + t360;
										let t362: R<2> = lo(t361);
										let t363 = x65 + cat_w(t362, Z2);
										sta_u32(t363, t300, x68);
										let t364 = t134 * x77;
										let t365 = x68 + t364;
										let t366 = x74 + t117;
										let t367: R<2> = lo(t366);
										let t368 = x65 + cat_w(t367, Z2);
										sta_u32(t368, t300, t365);
										x78 = 0u32;
										let mut t369 = t300;
										loop {
											let t370 = splat(x78);
											let t371 = clt_r(t370, x77);
											t369 = t369 & t371;
											if !any(&t369) { break; }
											let t372 = splat(4u32.wrapping_mul(x78));
											let t373 = x68 + t372;
											let t374: R<2> = lo(t373);
											let t375 = x65 + cat_w(t374, Z2);
											sta_u32(t375, t369, t12);
											let t376 = t369 & live;
											let t377 = x78;
											x78 = x78.wrapping_add(1u32);
										}
										let t378 = x77 + x76;
										let t379 = t134 * t378;
										let t380 = x68 + t379;
										x68 = bsl_r(t300, t380, x68);
										let t381 = x67;
										x67 = x67 - t300;
									}
									let t382 = t280 & live;
									let t383 = x71;
									x71 = x71.wrapping_add(1u32);
								}
								let t384 = x69;
								x69 = x69.wrapping_add(1u32);
							}
							let t385 = bits(&t230);
							if t385 != 0 {
							    let j = 31 - t385.leading_zeros() as usize;
							    (x47.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x54)[j]);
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
					t386 = t386 & t387;
					if !any(&t386) { break; }
					let mut t388 = Z2;
					x80 = t12;
					x81 = 0u32;
					loop {
						if !(x81 < x41) { break; }
						x82 = i913fa17d40e40f26(l, lid0, t386, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x81, x39, x40);
						let t389 = splat(4294967295u32);
						let t390 = cne_r(x82, t389);
						let t391 = t386 & t390;
						let mut t392: R<2> = t390;
						if any(&t391) {
							let t393: R<2>;
							let t394 = bits(&t391);
							if t394.count_ones() <= 2 {
								let mut t395 = [0u32; 8];
								let mut t396 = t394;
								while t396 != 0 {
									let j = t396.trailing_zeros() as usize;
									t396 &= t396 - 1;
									let t397 = i4f1824996f726e50(l, lid0, splat(u32::MAX), x33, x36, x37, x81, x39);
									t395[j] = vgetq_lane_u32::<0>(t397[0]);
								}
								t393 = regs2(t395);
							} else {
								t393 = i4f1824996f726e50(l, lid0, t391, x33, x36, x37, x81, x39);
							}
							let t398 = splat(x79);
							let t399 = ceq_r(t393, t398);
							t392 = bsl_r(t391, t399, t392);
						}
						let t400 = t386 & t392;
						if any(&t400) {
							let t401: R<2>;
							let t402 = bits(&t400);
							if t402.count_ones() <= 2 {
								let t403 = words2(x82);
								let mut t404 = [0u32; 8];
								let mut t405 = t402;
								while t405 != 0 {
									let j = t405.trailing_zeros() as usize;
									t405 &= t405 - 1;
									let t406 = i6549bc509e090438(l, lid0, splat(u32::MAX), x38, t403[j]);
									t404[j] = t406;
								}
								t401 = regs2(t404);
							} else {
								t401 = i0fa3f854973ec0ad(l, lid0, t400, x38, x82);
							}
							let t407 = x80 + t401;
							x80 = bsl_r(t400, t407, x80);
						}
						let t408 = x81;
						x81 = x81.wrapping_add(1u32);
					}
					let t409 = ceq_r(x80, t12);
					let t410 = t386 & t409;
					if any(&t410) {
						t388 = t388 | t410;
					}
					let t411: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t386[r], live[r]), t388[r])));
					if any(&t411) {
						let t412: R<4>;
						let t413 = bits(&t411);
						if t413.count_ones() <= 2 {
							let mut t414 = [0u32; 16];
							let mut t415 = t413;
							while t415 != 0 {
								let j = t415.trailing_zeros() as usize;
								t415 &= t415 - 1;
								let t416: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t417 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t416);
								let t418: u64 = t417 as usize as u64;
								t414[j] = t418 as u32;
								t414[8 + j] = (t418 >> 32) as u32;
							}
							t412 = regs4(t414);
						} else {
							let t419: u32 = (arg1.wrapping_add((5u32.wrapping_add(x79) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t420 = if229e26828adcf7e(l, lid0, t411, t0.as_ptr(), t419);
							t412 = splat64(t420 as usize as u64);
						}
						x83 = i40237ba8c1f6ecbd(l, lid0, t411, t412, x80);
						let t421 = splat(4294967295u32);
						let t422 = ceq_r(x83, t421);
						let mut t423 = Z2;
						let t424 = t411 & t422;
						let t425 = t411 & !t422;
						{
							let t426 = splat(268435455u32);
							t423 = bsl_r(t424, t426, t423);
						}
						{
							t423 = bsl_r(t425, x83, t423);
						}
						x84 = t423;
						x85 = 0u32;
						let mut t427 = t411;
						loop {
							let t428 = splat(if x85 < x41 { u32::MAX } else { 0 });
							t427 = t427 & t428;
							if !any(&t427) { break; }
							let mut t429 = Z2;
							x86 = i913fa17d40e40f26(l, lid0, t427, t0.as_ptr(), x33, x34, x35, x36, t15.as_ptr(), x37, x38, x85, x39, x40);
							let t430 = ceq_r(x86, t421);
							let t431 = t427 & !t430;
							let mut t432: R<2> = t430;
							if any(&t431) {
								let t433: R<2>;
								let t434 = bits(&t431);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 8];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i4f1824996f726e50(l, lid0, splat(u32::MAX), x33, x36, x37, x85, x39);
										t435[j] = vgetq_lane_u32::<0>(t437[0]);
									}
									t433 = regs2(t435);
								} else {
									t433 = i4f1824996f726e50(l, lid0, t431, x33, x36, x37, x85, x39);
								}
								let t438 = splat(x79);
								let t439 = cne_r(t433, t438);
								t432 = bsl_r(t431, t439, t432);
							}
							let t440 = t427 & !t432;
							let mut t441: R<2> = t432;
							if any(&t440) {
								let t442: R<2>;
								let t443 = bits(&t440);
								if t443.count_ones() <= 2 {
									let t444 = words2(x86);
									let mut t445 = [0u32; 8];
									let mut t446 = t443;
									while t446 != 0 {
										let j = t446.trailing_zeros() as usize;
										t446 &= t446 - 1;
										let t447 = i6549bc509e090438(l, lid0, splat(u32::MAX), x38, t444[j]);
										t445[j] = t447;
									}
									t442 = regs2(t445);
								} else {
									t442 = i0fa3f854973ec0ad(l, lid0, t440, x38, x86);
								}
								let t448 = ceq_r(t442, t12);
								t441 = bsl_r(t440, t448, t441);
							}
							let t449 = t427 & t441;
							if any(&t449) {
								t429 = t429 | t449;
							}
							let t450: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t427[r], live[r]), t429[r])));
							if any(&t450) {
								let t451 = splat(4u32);
								let t452 = t451 * x86;
								let t453 = splat(3u32);
								let t454 = t452 + t453;
								let t455 = t451 * t454;
								let t456 = splat(384u32);
								let t457 = t456 + t455;
								let t458 = words2(t457);
								stj_u32(t450, x84, |j| (x38 as *mut u8).add(t458[j] as usize * 1));
								let t459 = splat(268435455u32);
								let t460 = cne_r(x84, t459);
								let t461 = t450 & t460;
								if any(&t461) {
									let t462: R<2>;
									let t463 = bits(&t461);
									if t463.count_ones() <= 2 {
										let t464 = words2(x86);
										let mut t465 = [0u32; 8];
										let mut t466 = t463;
										while t466 != 0 {
											let j = t466.trailing_zeros() as usize;
											t466 &= t466 - 1;
											let t467 = i6549bc509e090438(l, lid0, splat(u32::MAX), x38, t464[j]);
											t465[j] = t467;
										}
										t462 = regs2(t465);
									} else {
										t462 = i0fa3f854973ec0ad(l, lid0, t461, x38, x86);
									}
									let t468 = x84 + t462;
									x84 = bsl_r(t461, t468, x84);
									let t469: R<2>;
									let t470 = bits(&t461);
									if t470.count_ones() <= 2 {
										let t471 = words2(x86);
										let mut t472 = [0u32; 8];
										let mut t473 = t470;
										while t473 != 0 {
											let j = t473.trailing_zeros() as usize;
											t473 &= t473 - 1;
											let t474 = i6549bc509e090438(l, lid0, splat(u32::MAX), x38, t471[j]);
											t472[j] = t474;
										}
										t469 = regs2(t472);
									} else {
										t469 = i0fa3f854973ec0ad(l, lid0, t461, x38, x86);
									}
									let t475: R<2> = lo(t469);
									let t476 = x44 + cat_w(t475, Z2);
									x44 = bsl_w(t461, t476, x44);
								}
							}
							let t477 = t427 & live;
							let t478 = x85;
							x85 = x85.wrapping_add(1u32);
						}
					}
					let t479 = t386 & live;
					let t480 = x79;
					x79 = x79.wrapping_add(1u32);
				}
				x87 = 0u32;
				let mut t481 = live;
				loop {
					let t482 = splat(if x87 < x41 { u32::MAX } else { 0 });
					t481 = t481 & t482;
					if !any(&t481) { break; }
					let mut t483 = Z2;
					let t484: R<2>;
					let t485 = bits(&t481);
					if t485.count_ones() <= 2 {
						let mut t486 = [0u32; 8];
						let mut t487 = t485;
						while t487 != 0 {
							let j = t487.trailing_zeros() as usize;
							t487 &= t487 - 1;
							let t488 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39, x40);
							t486[j] = vgetq_lane_u32::<0>(t488[0]);
						}
						t484 = regs2(t486);
					} else {
						t484 = i343a98448a0b0659(l, lid0, t481, x33, x36, x37, x87, x39, x40);
					}
					let t489 = splat(4294967295u32);
					let t490 = ceq_r(t484, t489);
					let t491 = t481 & !t490;
					let mut t492: R<2> = t490;
					if any(&t491) {
						let t493: R<2>;
						let t494 = bits(&t491);
						if t494.count_ones() <= 2 {
							let mut t495 = [0u32; 8];
							let mut t496 = t494;
							while t496 != 0 {
								let j = t496.trailing_zeros() as usize;
								t496 &= t496 - 1;
								let t497 = i14c9300c496579f2(l, lid0, splat(u32::MAX), x33, x36, x37, x87, x39);
								t495[j] = vgetq_lane_u32::<0>(t497[0]);
							}
							t493 = regs2(t495);
						} else {
							t493 = i14c9300c496579f2(l, lid0, t491, x33, x36, x37, x87, x39);
						}
						let t498 = !t493;
						t492 = bsl_r(t491, t498, t492);
					}
					let t499 = t481 & t492;
					if any(&t499) {
						t483 = t483 | t499;
					}
					let t500: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t481[r], live[r]), t483[r])));
					if any(&t500) {
						let t501 = splat(1610612736u32);
						let t502 = t501 | x46;
						let t503: R<2>;
						let t504 = bits(&t500);
						if t504.count_ones() <= 2 {
							let mut t505 = [0u32; 8];
							let mut t506 = t504;
							while t506 != 0 {
								let j = t506.trailing_zeros() as usize;
								t506 &= t506 - 1;
								let t507 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x87, 3u32);
								t505[j] = t507;
							}
							t503 = regs2(t505);
						} else {
							let t508 = i42df9b8a8d868343(l, lid0, t500, x37, x87, 3u32);
							t503 = splat(t508);
						}
						let t509 = words2(t503);
						stj_u32(t500, t502, |j| (x37 as *mut u8).add(t509[j] as usize * 1));
						let t510 = x46;
						x46 = x46 - t500;
					}
					let t511 = t481 & live;
					let t512 = x87;
					x87 = x87.wrapping_add(1u32);
				}
				let t513 = bits(&live);
				if t513 != 0 {
				    let j = 31 - t513.leading_zeros() as usize;
				    (x47.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x46)[j]);
				}
				x88 = 0u32;
				let mut t514 = live;
				loop {
					let t515 = splat(if x88 < 8u32 { u32::MAX } else { 0 });
					t514 = t514 & t515;
					if !any(&t514) { break; }
					let mut t516 = Z2;
					x89 = t12;
					x90 = 0u32;
					loop {
						if !(x90 < x41) { break; }
						let t517: R<2>;
						let t518 = bits(&t514);
						if t518.count_ones() <= 2 {
							let mut t519 = [0u32; 8];
							let mut t520 = t518;
							while t520 != 0 {
								let j = t520.trailing_zeros() as usize;
								t520 &= t520 - 1;
								let t521 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39, x40);
								t519[j] = vgetq_lane_u32::<0>(t521[0]);
							}
							t517 = regs2(t519);
						} else {
							t517 = i343a98448a0b0659(l, lid0, t514, x33, x36, x37, x90, x39, x40);
						}
						let t522 = splat(x88);
						let t523 = ceq_r(t517, t522);
						let t524 = t514 & t523;
						let mut t525: R<2> = t523;
						if any(&t524) {
							let t526: R<2>;
							let t527 = bits(&t524);
							if t527.count_ones() <= 2 {
								let mut t528 = [0u32; 8];
								let mut t529 = t527;
								while t529 != 0 {
									let j = t529.trailing_zeros() as usize;
									t529 &= t529 - 1;
									let t530 = i14c9300c496579f2(l, lid0, splat(u32::MAX), x33, x36, x37, x90, x39);
									t528[j] = vgetq_lane_u32::<0>(t530[0]);
								}
								t526 = regs2(t528);
							} else {
								t526 = i14c9300c496579f2(l, lid0, t524, x33, x36, x37, x90, x39);
							}
							let t531 = !t526;
							t525 = bsl_r(t524, t531, t525);
						}
						let t532 = t514 & t525;
						{
							let t533 = x89;
							x89 = x89 - t532;
						}
						let t534 = x90;
						x90 = x90.wrapping_add(1u32);
					}
					let t535 = ceq_r(x89, t12);
					let t536 = t514 & t535;
					if any(&t536) {
						t516 = t516 | t536;
					}
					let t537: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t514[r], live[r]), t516[r])));
					if any(&t537) {
						let t538: R<4>;
						let t539 = bits(&t537);
						if t539.count_ones() <= 2 {
							let mut t540 = [0u32; 16];
							let mut t541 = t539;
							while t541 != 0 {
								let j = t541.trailing_zeros() as usize;
								t541 &= t541 - 1;
								let t542: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t543 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), t542);
								let t544: u64 = t543 as usize as u64;
								t540[j] = t544 as u32;
								t540[8 + j] = (t544 >> 32) as u32;
							}
							t538 = regs4(t540);
						} else {
							let t545: u32 = (arg1.wrapping_add((5u32.wrapping_add(x88) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t546 = if229e26828adcf7e(l, lid0, t537, t0.as_ptr(), t545);
							t538 = splat64(t546 as usize as u64);
						}
						x91 = i40237ba8c1f6ecbd(l, lid0, t537, t538, x89);
						let t547 = splat(4294967295u32);
						let t548 = ceq_r(x91, t547);
						let mut t549 = Z2;
						let t550 = t537 & t548;
						let t551 = t537 & !t548;
						{
							let t552 = splat(268435455u32);
							t549 = bsl_r(t550, t552, t549);
						}
						{
							t549 = bsl_r(t551, x91, t549);
						}
						x92 = t549;
						x93 = 0u32;
						let mut t553 = t537;
						loop {
							let t554 = splat(if x93 < x41 { u32::MAX } else { 0 });
							t553 = t553 & t554;
							if !any(&t553) { break; }
							let mut t555 = Z2;
							let t556: R<2>;
							let t557 = bits(&t553);
							if t557.count_ones() <= 2 {
								let mut t558 = [0u32; 8];
								let mut t559 = t557;
								while t559 != 0 {
									let j = t559.trailing_zeros() as usize;
									t559 &= t559 - 1;
									let t560 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39, x40);
									t558[j] = vgetq_lane_u32::<0>(t560[0]);
								}
								t556 = regs2(t558);
							} else {
								t556 = i343a98448a0b0659(l, lid0, t553, x33, x36, x37, x93, x39, x40);
							}
							let t561 = splat(x88);
							let t562 = cne_r(t556, t561);
							let t563 = t553 & !t562;
							let mut t564: R<2> = t562;
							if any(&t563) {
								let t565: R<2>;
								let t566 = bits(&t563);
								if t566.count_ones() <= 2 {
									let mut t567 = [0u32; 8];
									let mut t568 = t566;
									while t568 != 0 {
										let j = t568.trailing_zeros() as usize;
										t568 &= t568 - 1;
										let t569 = i14c9300c496579f2(l, lid0, splat(u32::MAX), x33, x36, x37, x93, x39);
										t567[j] = vgetq_lane_u32::<0>(t569[0]);
									}
									t565 = regs2(t567);
								} else {
									t565 = i14c9300c496579f2(l, lid0, t563, x33, x36, x37, x93, x39);
								}
								t564 = bsl_r(t563, t565, t564);
							}
							let t570 = t553 & t564;
							if any(&t570) {
								t555 = t555 | t570;
							}
							let t571: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t553[r], live[r]), t555[r])));
							if any(&t571) {
								let t572 = splat(1610612736u32);
								let t573 = t572 | x92;
								let t574: R<2>;
								let t575 = bits(&t571);
								if t575.count_ones() <= 2 {
									let mut t576 = [0u32; 8];
									let mut t577 = t575;
									while t577 != 0 {
										let j = t577.trailing_zeros() as usize;
										t577 &= t577 - 1;
										let t578 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x37, x93, 3u32);
										t576[j] = t578;
									}
									t574 = regs2(t576);
								} else {
									let t579 = i42df9b8a8d868343(l, lid0, t571, x37, x93, 3u32);
									t574 = splat(t579);
								}
								let t580 = words2(t574);
								stj_u32(t571, t573, |j| (x37 as *mut u8).add(t580[j] as usize * 1));
								let t581 = splat(268435455u32);
								let t582 = cne_r(x92, t581);
								let t583 = t571 & t582;
								{
									let t584 = x92;
									x92 = x92 - t583;
									let t585 = x44 + splat64(1u64);
									let t586 = x44;
									x44 = bsl_w(t583, t585, x44);
								}
							}
							let t587 = t553 & live;
							let t588 = x93;
							x93 = x93.wrapping_add(1u32);
						}
					}
					let t589 = t514 & live;
					let t590 = x88;
					x88 = x88.wrapping_add(1u32);
				}
				let t591 = splat64((x47.wrapping_add(344usize) as *const u64).read_unaligned()) + x44;
				let t592 = words4(t591);
				let t593 = bits(&live);
				if t593 != 0 { let j = 31 - t593.leading_zeros() as usize; (x47.wrapping_add(344usize) as *mut u64).write_unaligned((t592[8 + j] as u64) << 32 | t592[j] as u64); }
			}
		}
	}
}

/// `rr_kind`.
#[inline]
pub(super) unsafe fn icb4d0604e86c9b86(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib76ba3500ddd1a57(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = t0 & t1;
	return res;
}

/// `wave_source_write_inner`.
pub(super) unsafe fn icb4d3459699832ed(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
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
	let [mut x35, mut x37] = [Z2; 2];
	let mut x39 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
	let t3 = cge_r(t1, t2);
	let t4 = !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = regs2(t8);
		} else {
			let t11 = ia64281cdbdba3f28(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = bsl_r(t4, t6, t5);
	}
	{
		live = live & !t5;
	}
	if any(&live) {
		x33 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = splat64(x34 as usize as u64);
		let t13 = splat(3u32);
		let t14 = i3440cf059c1b5924(l, lid0, live, t12, t1, t13);
		let t15 = ix_on(live, t14);
		x35 = ld_u32(x34 as *const u8, t15, 1);
		x36 = (arg2 as *const u32).read_unaligned();
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x35[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = cne_r(t16, t17);
		let t19 = live & t18;
		{
			live = live & !t19;
		}
		if any(&live) {
			let t20 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x37 = i6e2333e4d98b90e2(l, lid0, live, x33, t20, x34, x32, x36, 1u32);
			let t21 = splat(4294967295u32);
			let t22 = ceq_r(x37, t21);
			let t23 = live & t22;
			{
				live = live & !t23;
			}
			if any(&live) {
				let t24 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = i3155d5f1660c1e67(l, lid0, live, arg1, t24, t25, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
				let t27 = ifeb5f9410ca8fe92(l, lid0, live, x33, x34, x32, x36);
				let mut t28 = Z4;
				let t29 = live & t27;
				let t30 = live & !t27;
				if any(&t29) {
					let t31: R<4>;
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 16];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t36: u64 = t35 as usize as u64;
							t33[j] = t36 as u32;
							t33[8 + j] = (t36 >> 32) as u32;
						}
						t31 = regs4(t33);
					} else {
						let t37 = if229e26828adcf7e(l, lid0, t29, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t31 = splat64(t37 as usize as u64);
					}
					t28 = bsl_w(t29, t31, t28);
				}
				if any(&t30) {
					let t38: R<4>;
					let t39 = bits(&t30);
					if t39.count_ones() <= 2 {
						let mut t40 = [0u32; 16];
						let mut t41 = t39;
						while t41 != 0 {
							let j = t41.trailing_zeros() as usize;
							t41 &= t41 - 1;
							let t42 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t43: u64 = t42 as usize as u64;
							t40[j] = t43 as u32;
							t40[8 + j] = (t43 >> 32) as u32;
						}
						t38 = regs4(t40);
					} else {
						let t44 = if229e26828adcf7e(l, lid0, t30, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t38 = splat64(t44 as usize as u64);
					}
					t28 = bsl_w(t30, t38, t28);
				}
				x39 = t28;
				let t45 = addrs_w(x39, live);
				let t46 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if229e26828adcf7e(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t50 = splat(268435455u32);
				let t51 = x35 & t50;
				let t52 = i53d34ed800d7d3b9(l, lid0, live, t0.as_ptr(), x33, t46, t47, t48, t49, t26.as_ptr(), x34, x32, x37, 1u32, x39, t51);
			}
		}
	}
}

/// `rr_text`.
pub(super) unsafe fn icb758ebc6c42adf3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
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
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	x2_8 = i90f42f751b201633(l, lid0, live, t6, t7, t11, x1);
	let t12 = x0 + splat64(8u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t14 = ldj_u64(|j| (t13[j] as *const u8) as *const u8);
	let t15 = x0 + splat64(32u64);
	let t16: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(32u64 as u64 as usize));
	let t17 = x0 + splat64(8u64);
	let t18: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t19 = ldj_u64(|j| (t18[j] as *const u8) as *const u8);
	x2_12 = i530db00bece45f47(l, lid0, live, t14, t15, t19, x1);
	x2_16 = 0i32 != 0;
	let mut t20 = [[0u8; 24]; 8];
	let t21 = words4(x2_0);
	let t22 = words2(x2_8);
	let t23 = words2(x2_12);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8); (t20[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t20[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t20[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t20[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t20[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t20[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `st_arity`.
pub(super) unsafe fn icbe997ebadc373c4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u32(t3, live);
	return res;
}

/// `rr_string`.
pub(super) unsafe fn icc38ce688d6811bb(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = i60daf4c4ed15a183(l, lid0, splat(u32::MAX), x0, x1);
	let t1 = iota(0u32);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t1, 24);
	let t2 = addrs_w(x3_0, splat(u32::MAX));
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t1, 24);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t1, 24);
	let t3 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), x0, x1);
	let t4 = splat(46u32);
	let t5 = cne_r(t3, t4);
	let t6 = x3_12 - x3_8;
	let t7 = splat(2u32);
	let t8 = clt_r(t6, t7);
	let t9 = t5 | t8;
	let t10: R<2> = lo(x3_8);
	let t11 = x3_0 + cat_w(t10, Z2);
	let t12 = lda_u8(t11, splat(u32::MAX));
	let t13 = splat(34i32 as u32);
	let t14 = cne_r(t12, t13);
	let t15 = t9 | t14;
	let t16 = splat(1u32);
	let t17 = x3_12 - t16;
	let t18: R<2> = lo(t17);
	let t19 = x3_0 + cat_w(t18, Z2);
	let t20 = lda_u8(t19, splat(u32::MAX));
	let t21 = cne_r(t20, t13);
	let t22 = t15 | t21;
	{
		let t23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t22, t23, res);
		live = live & !t22;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t24 = addrs_w(x4_0, live);
		let t25 = Z2;
		x4_8 = t25;
		x4_12 = t25;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t26 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t16;
		x4_12 = x3_12 - t16;
		x4_16 = 1i32 != 0;
		let t27 = words4(x4_0);
		let t28 = bits(&live);
		if t28 != 0 { let j = 31 - t28.leading_zeros() as usize; (x2 as *mut *const u8).write_unaligned(((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8); }
		let t29 = bits(&live);
		if t29 != 0 {
		    let j = 31 - t29.leading_zeros() as usize;
		    (x2.wrapping_add(8) as *mut u32).write_unaligned(words2(x4_8)[j]);
		}
		let t30 = bits(&live);
		if t30 != 0 {
		    let j = 31 - t30.leading_zeros() as usize;
		    (x2.wrapping_add(12) as *mut u32).write_unaligned(words2(x4_12)[j]);
		}
		if any(&live) { (x2.wrapping_add(16) as *mut bool).write_unaligned(x4_16); }
		if any(&live) { (x2.wrapping_add(17) as *mut u8).write_unaligned(x4_17); }
		if any(&live) { (x2.wrapping_add(18) as *mut u16).write_unaligned(x4_18); }
		if any(&live) { (x2.wrapping_add(20) as *mut u32).write_unaligned(x4_20); }
		let mut t31 = [[0u8; 24]; 8];
		let t32 = words4(x4_0);
		let t33 = words2(x4_8);
		let t34 = words2(x4_12);
		for j in 0..8 { (t31[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8); (t31[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t31[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t31[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t31[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t31[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t31[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let mut t37 = [0u32; 8];
			let mut t38 = t36;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39: *const u8 = ((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t40 = i27b3db16f66a4b2f(l, lid0, splat(u32::MAX), t39);
				t37[j] = vgetq_lane_u32::<0>(t40[0]);
			}
			t35 = regs2(t37);
		} else {
			t35 = if2bedaee70eec559(l, lid0, live, t31.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `wv_xprobe`.
pub(super) unsafe fn icc47befa2b9f8aaf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 352]; 8] {
	let mut x12 = [[0u8; 352]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10, mut x11] = [Z2; 5];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = t0;
	let t1 = splat64(0i64 as u64);
	x7 = t1;
	x8 = t1;
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t4, 256);
		let t6: R<2>;
		let t7 = bits(&t2);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t7;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
				t10[j] = t12;
			}
			t6 = regs2(t10);
		} else {
			t6 = icbe997ebadc373c4(l, lid0, t2, t5, x1);
		}
		let t13 = splat(x9);
		let t14 = clt_r(t13, t6);
		let t15 = splat(2u32);
		let t16 = clt_r(x4, t15);
		let t17 = t14 & t16;
		t2 = t2 & t17;
		if !any(&t2) { break; }
		let mut t18 = Z2;
		let t19: R<2>;
		let t20 = bits(&t2);
		if t20.count_ones() <= 2 {
			let t21 = words2(x1);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i810d499c41928af9(l, lid0, splat(u32::MAX), t21[j], x9);
				t22[j] = t24;
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat(x9);
			t19 = ia1359a0fdae0f49b(l, lid0, t2, x1, t25);
		}
		x10 = t19;
		let t26 = ix_on(t2, t3);
		let t27 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t26, 256);
		let t28: R<2>;
		let t29 = bits(&t2);
		if t29.count_ones() <= 2 {
			let t30 = words4(t27);
			let t31 = words2(x2);
			let mut t32 = [0u32; 8];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x9);
				t32[j] = t34;
			}
			t28 = regs2(t32);
		} else {
			let t35 = splat(x9);
			t28 = i193d88961943e24a(l, lid0, t2, t27, x2, t35);
		}
		x11 = t28;
		let t36 = splat(4294967295u32);
		let t37 = ceq_r(x11, t36);
		let t38 = t2 & !t37;
		let mut t39: R<2> = t37;
		if any(&t38) {
			let t40 = ix_on(t38, t3);
			let t41 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t40, 256);
			let t42: R<2>;
			let t43 = bits(&t38);
			if t43.count_ones() <= 2 {
				let t44 = words4(t41);
				let t45 = words2(x10);
				let mut t46 = [0u32; 8];
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t42 = regs2(t46);
			} else {
				t42 = i6fc59f1b4ef46230(l, lid0, t38, t41, x10);
			}
			let t49 = !t42;
			t39 = bsl_r(t38, t49, t39);
		}
		let t50 = t2 & t39;
		if any(&t50) {
			t18 = t18 | t50;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t51) {
			let t52 = ceq_r(x4, t0);
			let t53 = t51 & t52;
			if any(&t53) {
				x5 = bsl_r(t53, x11, x5);
				let t54 = ie52f37ce569ac964(l, lid0, t53, x0b, x0i, x10);
				x7 = bsl_w(t53, t54, x7);
			}
			let t55 = t51 & !t52;
			if any(&t55) {
				x6 = bsl_r(t55, x11, x6);
				let t56 = ie52f37ce569ac964(l, lid0, t55, x0b, x0i, x10);
				x8 = bsl_w(t55, t56, x8);
			}
			let t57 = x4;
			x4 = x4 - t51;
		}
		let t58 = t2 & live;
		let t59 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t60 = ie75c1d7bbd14542e(l, lid0, live, x0b, x0i, x3);
	let t61 = words2(live);
	for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t62 = iota(0u32);
	let t63 = words2(t62);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t63[j] as usize * 352));
	let t64: R<2> = lo(x6);
	let t65 = shl64(cat_w(t64, Z2), 4u64 as u32);
	let t66: R<2> = lo(x5);
	let t67 = cat_w(t66, Z2) | t65;
	let t68 = words2(t62);
	stj_u64(live, t67, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t68[j] as usize * 352));
	let t69 = words2(t62);
	stj_u64(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t69[j] as usize * 352));
	let t70 = words2(t62);
	stj_u64(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(272u64 as usize) as *mut u8).add(t70[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `wv_levelled`.
#[inline]
pub(super) unsafe fn icc4d9245d95b658a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `clif_f17_field`.
#[inline]
pub(super) unsafe fn icc8941f011b8f63a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add(x3.wrapping_mul((x1.wrapping_add((40u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	return res;
}

/// `own_len`.
pub(super) unsafe fn icc95846fb722cca6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 280);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 280);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 280);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 280);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `text_utf8`.
pub(super) unsafe fn iccbc0c3bac0a0114(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = live & t1;
	if any(&t2) {
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t2, x0, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = splat(2048u32);
		let t5 = clt_r(x0, t4);
		let t6 = live & t5;
		if any(&t6) {
			let t7: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
			let t8 = splat(192u32);
			let t9 = t8 | t7;
			let t10 = splat(63u32);
			let t11 = x0 & t10;
			let t12 = t0 | t11;
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(t12[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t14 = t9 | t13;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t6, t14, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t15 = splat(2u32);
			res = bsl_r(t6, t15, res);
			live = live & !t6;
		}
		if any(&live) {
			let t16 = splat(65536u32);
			let t17 = clt_r(x0, t16);
			let t18 = live & t17;
			if any(&t18) {
				let t19: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t20 = splat(224u32);
				let t21 = t20 | t19;
				let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t23 = splat(63u32);
				let t24 = t22 & t23;
				let t25 = t0 | t24;
				let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(t25[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t27 = t21 | t26;
				let t28 = x0 & t23;
				let t29 = t0 | t28;
				let t30: R<2> = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t31 = t27 | t30;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t18, t31, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t32 = splat(3u32);
				res = bsl_r(t18, t32, res);
				live = live & !t18;
			}
			if any(&live) {
				let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((18u32 & 31) as i32)))));
				let t34 = splat(240u32);
				let t35 = t34 | t33;
				let t36: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
				let t37 = splat(63u32);
				let t38 = t36 & t37;
				let t39 = t0 | t38;
				let t40: R<2> = R(core::array::from_fn(|r| vshlq_u32(t39[r], vdupq_n_s32((8u32 & 31) as i32))));
				let t41 = t35 | t40;
				let t42: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((6u32 & 31) as i32)))));
				let t43 = t42 & t37;
				let t44 = t0 | t43;
				let t45: R<2> = R(core::array::from_fn(|r| vshlq_u32(t44[r], vdupq_n_s32((16u32 & 31) as i32))));
				let t46 = t41 | t45;
				let t47 = x0 & t37;
				let t48 = t0 | t47;
				let t49: R<2> = R(core::array::from_fn(|r| vshlq_u32(t48[r], vdupq_n_s32((24u32 & 31) as i32))));
				let t50 = t46 | t49;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t50, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t51 = splat(4u32);
				res = bsl_r(live, t51, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `consolidate_stats_inner`.
pub(super) unsafe fn iccd51d17e20eb1ef(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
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
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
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
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = i8b7ca0d1cd88d51d(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = iota(0u32);
	let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t18, 208);
	let t20 = ia57580007c500a69(l, lid0, splat(u32::MAX), t17, t19);
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t22 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t20.as_ptr() as *const u8, 0u32);
	let t23 = i5935b28153691759(l, lid0, splat(u32::MAX), t21, t16.as_ptr() as *const u8, 0u32, t22);
	let t24 = id47dd5d0d398f947(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32, x39);
	i34c3345c089ffc39(l, lid0, x39, t23.as_ptr() as *const u8, 0u32, t24.as_ptr() as *const u8, 0u32, x35, x30, x31, shared_x28);
}

/// `wave_head_claim_items_inner`.
pub(super) unsafe fn iccefed19f0643faa(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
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
							let t25 = iac6d425001a84325(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iac6d425001a84325(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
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

/// `i128_min`.
#[inline]
pub(super) unsafe fn icd06b74128c6fbb7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x1, x0);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `merge_ranks_items_n`.
pub(super) unsafe fn icd35317fa3ea0696(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i77d0fa05e70b412e(l, lid0, live, t6, t5);
		let t8 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t9 = if17a590662572542(l, lid0, live, t0.as_ptr());
		let t10 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i77d0fa05e70b412e(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `scan_marked`.
pub(super) unsafe fn icd652ada8d801c58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, mut x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1 = x2 + t0;
	let t2 = clt_r(x3, t1);
	let t3 = live & t2;
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = x2 + t0;
		x3 = x3 - t5;
		let t6: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-1))));
		let t7: R<4>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i615bbdcd81715c06(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[8 + j] = (t13 >> 32) as u32;
			}
			t7 = regs4(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = icfb064eb423a1332(l, lid0, live, t14, t6);
		}
		let t15: R<2> = lo(t7);
		let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t17 = splat(4u32);
		let t18 = t17 * t16;
		let t19 = t15 + t18;
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(1u32))));
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = splat(4294967295u32);
			let t28 = ceq_r(x4, t27);
			let t29: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r])));
			t24 = bsl_r(t25, t29, t24);
		}
		{
			let t30 = splat(4294967295u32);
			let t31 = ceq_r(x4, t30);
			let t32 = splat(4294967294u32);
			let t33 = ceq_r(x4, t32);
			let t34 = t31 | t33;
			let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r])));
			t24 = bsl_r(t26, t35, t24);
		}
		let t36 = tst_r(t24, t24);
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `wave_head_scan_items_n`.
#[inline]
pub(super) unsafe fn icddbd400b99d1ea9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_step`.
pub(super) unsafe fn ice037572c33bfb1c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i62155d9512bf46fa(l, lid0, live, x0, x1);
	x4 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x3.wrapping_add(48u32);
	x6 = 0u32;
	loop {
		let mut t0: bool = x6 < x2;
		if t0 {
			t0 = x6 < x4;
		}
		if !t0 { break; }
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t1 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn ice2ec0769c6f4f4a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shr64(x0, 8u64 as u32);
	let t1 = splat(255u32);
	res = lo(t0) & t1;
	return res;
}

/// `fx_runs`.
#[inline]
pub(super) unsafe fn ice4b29b35e9a9851(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = if229e26828adcf7e(l, lid0, live, x0, t0);
	return res;
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn ice59b9c68fba87dd(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x0 | t0;
	let t2 = splat(x2.wrapping_shl(16u32 as u32));
	res = t1 | t2;
	return res;
}

/// `delta_sort_from`.
pub(super) unsafe fn ice860f928a9372d0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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

/// `src_item`.
pub(super) unsafe fn ice9c84465b39e323(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 472);
	let t3 = i41a30226bf167d58(l, lid0, live, x0b, x0i, t2);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = t9 - t11;
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = ieecd9ab7ae8a9fe1(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = regs2(t14);
		} else {
			t12 = idb6fef0efbaffe0b(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18 = x6 + x7;
		let t19 = clt_r(x1, t18);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 472);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23 = ceq_r(t22, t21);
		let t24 = t19 | t23;
		let t25 = t5 & t24;
		if any(&t25) {
			let t26 = cge_r(x1, x6);
			(*x3) = bsl_r(t25, t26, *x3);
			let mut t27 = Z2;
			let t28 = t25 & (*x3);
			let t29 = t25 & !(*x3);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<2>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = words4(t33);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = regs2(t37);
				} else {
					t34 = ied1a1717c6a5b3c8(l, lid0, t28, t33);
				}
				let t40 = t34 + x1;
				let t41 = t40 - x6;
				let t42: R<4>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = words4(t31);
					let t45 = words2(t41);
					let mut t46 = [0u32; 16];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = i437f47d9818a894f(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[8 + j] = (t49 >> 32) as u32;
					}
					t42 = regs4(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i70f3ea17705bc53e(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<2> = lo(t42);
				t27 = bsl_r(t28, t51, t27);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54 = t53 + x1;
				t27 = bsl_r(t29, t54, t27);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t25, t27, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t55 = words2(t25);
			for j in 0..8 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t25;
		}
		let t56 = t5 & live;
		if any(&t56) {
			let t57 = x6 + x7;
			x1 = x1 - t57;
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i41a30226bf167d58(l, lid0, t56, x0b, x0i, t59);
			let t61 = words2(t56);
			for j in 0..8 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62 = t5 & live;
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = t5 & live;
	}
	res
}

/// `sk_group_steps`.
pub(super) unsafe fn icea440b8b343527c(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, shared: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i08707481dad114a8(l, lid0, t13, x5, x6, shared);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = ie04de57c446abec7(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = ie04de57c446abec7(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t24, x5, x6, shared);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `wv_index`.
pub(super) unsafe fn iceec65d8e458f02f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x4 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	x3 = splat64(0i64 as u64);
	x4 = i9142ab85f1120b5d(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x4, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		let t4 = ceq_r(x4, x2);
		let t5 = t0 & t4;
		if any(&t5) {
			t1 = t1 | t5;
		}
		let t6: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t6) {
			let t7: R<2>;
			let t8 = bits(&t6);
			if t8.count_ones() <= 2 {
				let t9 = words4(x0);
				let t10 = words2(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t8;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i129c2c408ae6394c(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t7 = regs2(t11);
			} else {
				t7 = i78558de92f6b1376(l, lid0, t6, x0, x4);
			}
			let t14 = t6 & t7;
			{
				let t15 = x3 + splat64(1i64 as u64);
				let t16 = x3;
				x3 = bsl_w(t14, t15, x3);
			}
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		let t18: R<2>;
		let t19 = bits(&t17);
		if t19.count_ones() <= 2 {
			let t20 = words4(x0);
			let t21 = words2(x1);
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t19;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i2d899b1a706b6969(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], t22[j]);
				t23[j] = vgetq_lane_u32::<0>(t25[0]);
			}
			t18 = regs2(t23);
		} else {
			t18 = i61228f1b7dbd0f92(l, lid0, t17, x0, x1, x4);
		}
		x4 = t18;
	}
	res = x3;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn icf041cc2ed59ef20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i0302ff7628a26946(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z2);
		i4e4124b10841d564(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i88ed7cbc582e2161(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = regs2(t13);
		} else {
			let t16: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(200))));
			let t17: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(200))));
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = icf90c48144062e11(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22 = ceq_r(x9, t21);
		let mut t23 = Z2;
		let t24 = live & t22;
		let t25 = live & !t22;
		{
			t23 = bsl_r(t24, t21, t23);
		}
		if any(&t25) {
			let t26 = i3165fdc272a4cfcd(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = bsl_r(t25, t26, t23);
		}
		res = bsl_r(live, t23, res);
		live = live & !live;
	}
	res
}

/// `chunks_hold`.
#[inline]
pub(super) unsafe fn icf1c6ce9c599e276(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x2 = x0.checked_div(4u32).unwrap_or(0);
	let t0 = iee58707c3c356a0e(l, lid0, live, x0, x1);
	res = 1u64.wrapping_shl((x2 as u64) as u32).wrapping_sub(1u64).wrapping_shl((x1 as u64) as u32).wrapping_add((x0.checked_rem(4u32).unwrap_or(0) as u64).wrapping_mul(t0));
	return res;
}

/// `src_get`.
pub(super) unsafe fn icf42319eb68de945(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 208);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 208);
		let t7: R<4>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let t11 = words2(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = regs4(t12);
		} else {
			t7 = i1c5ec8f209decd30(l, lid0, t4, t6, x1, x2);
		}
		res = bsl_w(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t16 = ibc1ab10d93776997(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 208);
			let t22 = i738c6775d4bb70a2(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `ch_view_node_col`.
pub(super) unsafe fn icf4397005e52595b(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (2u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (3u32)) {
			t1 = 2u32;
		} else {
			let t2: u32;
			if ((x0) == (6u32)) {
				t2 = 4294967295u32;
			} else {
				t2 = 1u32;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `intern_scan_items_inner`.
pub(super) unsafe fn icf6237a0867626c5(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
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
							let t25 = i46df28a0fb9497f9(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i46df28a0fb9497f9(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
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

/// `pcol_whole`.
pub(super) unsafe fn icf7fba870d0e9c63(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x2 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i1f97cc149e811899(l, lid0, live, t1, x1);
	let t2 = Z2;
	let t3 = ceq_r(x2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_w(t5, x3, t4);
	}
	if any(&t6) {
		let t7: R<2> = lo(x2);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<4>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = regs4(t14);
		} else {
			t10 = i1f97cc149e811899(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = bsl_w(t6, t18, t4);
	}
	res = t4;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn icf90c48144062e11(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i9142ab85f1120b5d(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i32e2c8b767796e8d(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = regs2(t7);
		} else {
			t3 = i34579723de235c53(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words2(x1);
			let t18 = words2(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d899b1a706b6969(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = regs2(t19);
		} else {
			t14 = i61228f1b7dbd0f92(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn icf9220b70f8c87cb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	let t0 = i14645152b884716e(l, lid0, live, x0, x1, x2);
	let t1 = i3ac54fd00e500502(l, lid0, live, x0, t0);
	res = ie4c31f520d199311(l, lid0, live, t1.as_ptr(), x2, x3);
	return res;
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn icfb064eb423a1332(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(328u32);
	let t3 = t2 + t1;
	res = cat_w(lo(t3), Z2);
	return res;
}

