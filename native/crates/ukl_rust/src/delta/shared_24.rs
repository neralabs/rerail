//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
pub(super) unsafe fn i70d2cf52a745f2c1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<2>; 6] = [Z2; 6];
	let mut x69: [R<2>; 6] = [Z2; 6];
	let mut x74: [R<2>; 6] = [Z2; 6];
	let mut x79: [R<2>; 6] = [Z2; 6];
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
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x31: u32 = 0;
	let mut x33: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x62: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let mut x73: u32 = 0;
	let mut x78: u32 = 0;
	let [mut x21, mut x26, mut x27, mut x29, mut x30, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x44, mut x45, mut x48, mut x49, mut x51, mut x53, mut x54, mut x55, mut x57, mut x58, mut x61, mut x63, mut x64, mut x65, mut x67, mut x70, mut x72, mut x75, mut x76, mut x77, mut x80, mut x81, mut x82] = [Z2; 35];
	let [mut x23, mut x32, mut x43, mut x46, mut x56] = [Z4; 5];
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x20 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x21 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ibd9704073a446717(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x23 = splat64(0u64);
		x24 = 0u32;
		loop {
			if !(x24 < x20) { break; }
			let t16 = i1865cebf6b1e8bf7(l, lid0, live, x11, x14, x15, x24, x17, x18);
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
						let t25 = i2e9773cdb0b650b1(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = regs2(t23);
				} else {
					t21 = i2e9773cdb0b650b1(l, lid0, t19, x11, x14, x15, x24, x17);
				}
				t20 = bsl_r(t19, t21, t20);
			}
			let t26 = live & t20;
			{
				let t27 = x21;
				x21 = x21 - t26;
			}
			let t28 = splat(x24);
			let t29 = t15.as_ptr();
			x26 = ib964870a4703469c(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
			let t30 = cne_r(x26, t17);
			let t31 = live & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words2(x26);
					let t36 = words2(x25[1]);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie0112162f73f8e47(l, lid0, x16, t35[j], t36[j], x19);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = regs2(t37);
				} else {
					t33 = i488a5356ac379b52(l, lid0, t31, x16, x26, x25[1], x19);
				}
				t32 = bsl_r(t31, t33, t32);
			}
			let t40 = live & t32;
			{
				let t41 = x21;
				x21 = x21 - t40;
			}
			let t42 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t44 = id97af64fc56f8a79(l, lid0, live, t43);
		x27 = splat(t44);
		let t45 = cgt_r(x21, t11);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48 = x27 + x21;
			let t49 = splat(32u32);
			let t50 = t49 * t48;
			let t51 = splat(480u32);
			let t52 = t51 + t50;
			let t53 = cat_w(lo(t52), Z2);
			let t54 = i232d6db3e563b71e(l, lid0, t46, arg5, 14u32, t53);
			let t55 = !t54;
			t47 = bsl_r(t46, t55, t47);
		}
		let t56 = live & t47;
		{
			live = live & !t56;
		}
		if any(&live) {
			x28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t57: bool = (x28.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t57 {
				t57 = (x28.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t57 {
				x29 = t11;
				x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x31 = 0u32;
				loop {
					if !(x31 < 8u32) { break; }
					let mut t58 = Z2;
					let t59 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x31));
					if !(t59) {
						t58 = t58 | live;
					}
					let t60: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t58[r])));
					if any(&t60) {
						let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x30 = bsl_r(t60, t61, x30);
						let t62: R<4>;
						let t63 = bits(&t60);
						if t63.count_ones() <= 2 {
							let mut t64 = [0u32; 16];
							let mut t65 = t63;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t67 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t66);
								let t68: u64 = t67 as usize as u64;
								t64[j] = t68 as u32;
								t64[8 + j] = (t68 >> 32) as u32;
							}
							t62 = regs4(t64);
						} else {
							let t69: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t70 = if760e5411abc21d8(l, lid0, t60, arg0, t69);
							t62 = splat64(t70 as usize as u64);
						}
						x32 = t62;
						let t71 = addrs_w(x32, t60);
						let t72: R<2>;
						let t73 = bits(&t60);
						if t73.count_ones() <= 2 {
							let t74 = words4(x32);
							let mut t75 = [0u32; 8];
							let mut t76 = t73;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8);
								t75[j] = if t77 { u32::MAX } else { 0 };
							}
							t72 = regs2(t75);
						} else {
							t72 = idf1bf0d3e4699a50(l, lid0, t60, x32);
						}
						let t78 = t60 & t72;
						{
							let t79 = x32 + splat64(332u64);
							let t80: [usize; 8] = core::array::from_fn(|j| t71[j].wrapping_add(332u64 as u64 as usize));
							let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
							let t82 = x29 + t81;
							x29 = bsl_r(t78, t82, x29);
						}
					}
					let t83 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				x33 = 0u32;
				let mut t84 = live;
				loop {
					let t85: R<2>;
					let t86 = bits(&t84);
					if t86.count_ones() <= 2 {
						let mut t87 = [0u32; 8];
						let mut t88 = t86;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i5970ec8cf571d498(l, lid0, splat(u32::MAX), x14);
							t87[j] = t89;
						}
						t85 = regs2(t87);
					} else {
						let t90 = i5970ec8cf571d498(l, lid0, t84, x14);
						t85 = splat(t90);
					}
					let t91 = splat(x33);
					let t92 = clt_r(t91, t85);
					t84 = t84 & t92;
					if !any(&t84) { break; }
					let t93: R<2>;
					let t94 = bits(&t84);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 8];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x33, 4u32);
							t95[j] = t97;
						}
						t93 = regs2(t95);
					} else {
						let t98 = i4e5e03d51a50f3d7(l, lid0, t84, x14, x33, 4u32);
						t93 = splat(t98);
					}
					x34 = t93;
					let t99 = splat(4294967295u32);
					let t100 = cne_r(x34, t99);
					let t101: R<2> = R(core::array::from_fn(|r| vshlq_u32(x34[r], vdupq_n_s32(-3))));
					let t102 = splat(x18);
					let t103 = ceq_r(t101, t102);
					let t104 = t100 & t103;
					let t105 = t84 & t104;
					let mut t106: R<2> = t104;
					if any(&t105) {
						let t107: R<2>;
						let t108 = bits(&t105);
						if t108.count_ones() <= 2 {
							let t109 = words2(x34);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x14, t109[j]);
								t110[j] = if t112 { u32::MAX } else { 0 };
							}
							t107 = regs2(t110);
						} else {
							let t113 = splat64(x14 as usize as u64);
							t107 = i8012ae76150c141c(l, lid0, t105, t113, x34);
						}
						t106 = bsl_r(t105, t107, t106);
					}
					let t114 = t84 & t106;
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x14, x33, 2u32);
								t117[j] = t119;
							}
							t115 = regs2(t117);
						} else {
							let t120 = i4e5e03d51a50f3d7(l, lid0, t114, x14, x33, 2u32);
							t115 = splat(t120);
						}
						let t121: R<2>;
						let t122 = bits(&t114);
						if t122.count_ones() <= 2 {
							let t123 = words2(t115);
							let mut t124 = [0u32; 8];
							let mut t125 = t122;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = ifdbc22b1ff5e4746(l, lid0, splat(u32::MAX), arg0, t123[j]);
								t124[j] = t126;
							}
							t121 = regs2(t124);
						} else {
							let t127 = splat64(arg0 as usize as u64);
							t121 = if026991bc18d4f25(l, lid0, t114, t127, t115);
						}
						let t128 = x29 + t121;
						x29 = bsl_r(t114, t128, x29);
					}
					let t129 = t84 & live;
					let t130 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				let t131 = live & x30;
				if any(&t131) {
					let t132 = splat(16u32);
					x35 = t132;
					let mut t133 = t131;
					loop {
						let t134 = bits(&t133);
						if t134.count_ones() <= 2 {
							let mut t135 = t134;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = words2(x29);
								let mut x29_j: u32 = t136[j];
								let t137 = words2(x35);
								let mut x35_j: u32 = t137[j];
								loop {
									if !(x35_j < 2u32.wrapping_mul(x29_j)) { break; }
									x35_j = x35_j.wrapping_mul(2u32);
								}
								let mut t138 = words2(x35);
								t138[j] = x35_j as u32;
								x35 = regs2(t138);
							}
							break;
						}
						let t139 = splat(2u32);
						let t140 = t139 * x29;
						let t141 = clt_r(x35, t140);
						t133 = t133 & t141;
						if !any(&t133) { break; }
						let t142 = x35 * t139;
						x35 = bsl_r(t133, t142, x35);
					}
					x36 = t11;
					let t143: R<2>;
					let t144 = bits(&t131);
					if t144.count_ones() <= 2 {
						let t145 = words2(x35);
						let mut t146 = [0u32; 8];
						let mut t147 = t144;
						while t147 != 0 {
							let j = t147.trailing_zeros() as usize;
							t147 &= t147 - 1;
							let t148 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t145[j]);
							t146[j] = t148;
						}
						t143 = regs2(t146);
					} else {
						t143 = i74cc5bcae0ac2465(l, lid0, t131, x35);
					}
					let t149 = splat(4u32);
					let t150 = t143 + t149;
					let t151 = splat(160u32);
					x37 = t150 + t151;
					let t152: R<2>;
					let t153 = bits(&t131);
					if t153.count_ones() <= 2 {
						let mut t154 = [0u32; 8];
						let mut t155 = t153;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156 = ib846f7897e457be9(l, lid0, splat(u32::MAX), x11);
							t154[j] = t156;
						}
						t152 = regs2(t154);
					} else {
						let t157 = ib846f7897e457be9(l, lid0, t131, x11);
						t152 = splat(t157);
					}
					x38 = t152;
					x39 = 0u32;
					let mut t158 = t131;
					loop {
						let t159 = splat(x39);
						let t160 = clt_r(t159, x38);
						t158 = t158 & t160;
						if !any(&t158) { break; }
						let mut t161 = Z2;
						let t162: R<2>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let mut t164 = [0u32; 8];
							let mut t165 = t163;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x11, x39);
								t164[j] = t166;
							}
							t162 = regs2(t164);
						} else {
							let t167 = i41c38be3e37bfd23(l, lid0, t158, x11, x39);
							t162 = splat(t167);
						}
						let t168: R<2>;
						let t169 = bits(&t158);
						if t169.count_ones() <= 2 {
							let t170 = words2(t162);
							let mut t171 = [0u32; 8];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x11, t170[j]);
								t171[j] = t173;
							}
							t168 = regs2(t171);
						} else {
							let t174 = splat64(x11 as usize as u64);
							t168 = ic4722b9aa74024dd(l, lid0, t158, t174, t162);
						}
						let t175 = splat(24u32);
						let t176 = t168 + t175;
						let t177 = ix_on(t158, t176);
						x40 = ld_u32(x11 as *const u8, t177, 1);
						x41 = 1u32;
						let mut t178 = t158;
						loop {
							let t179 = splat(x41);
							let t180 = clt_r(t179, x40);
							t178 = t178 & t180;
							if !any(&t178) { break; }
							let mut t181 = Z2;
							let t182: R<2>;
							let t183 = bits(&t178);
							if t183.count_ones() <= 2 {
								let mut t184 = [0u32; 8];
								let mut t185 = t183;
								while t185 != 0 {
									let j = t185.trailing_zeros() as usize;
									t185 &= t185 - 1;
									let t186 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41);
									t184[j] = vgetq_lane_u32::<0>(t186[0]);
								}
								t182 = regs2(t184);
							} else {
								t182 = i4fbac0142d7a0b01(l, lid0, t178, x11, x14, x18, x39, x41);
							}
							x42 = t182;
							let t187 = ceq_r(x42, t11);
							let t188 = t178 & !t187;
							let mut t189: R<2> = t187;
							if any(&t188) {
								let t190: R<2>;
								let t191 = bits(&t188);
								if t191.count_ones() <= 2 {
									let t192 = words2(x42);
									let mut t193 = [0u32; 8];
									let mut t194 = t191;
									while t194 != 0 {
										let j = t194.trailing_zeros() as usize;
										t194 &= t194 - 1;
										let t195 = i82fab63c310d2a14(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41, t192[j]);
										t193[j] = vgetq_lane_u32::<0>(t195[0]);
									}
									t190 = regs2(t193);
								} else {
									t190 = i0b855fea1ad32faa(l, lid0, t188, x11, x14, x18, x39, x41, x42);
								}
								let t196 = !t190;
								t189 = bsl_r(t188, t196, t189);
							}
							let t197 = t178 & t189;
							if any(&t197) {
								t181 = t181 | t197;
							}
							let t198: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t178[r], live[r]), t181[r])));
							if any(&t198) {
								let t199 = splat(1u32);
								let t200 = x42 - t199;
								let t201 = splat(255u32);
								let t202 = t200 & t201;
								let t203 = splat(5u32);
								let t204 = t203 + t202;
								let t205 = ix_on(t198, t204);
								let t206 = arg1 as *const u32;
								let mut t207 = Z2;
								let t208 = words2(t205);
								t207 = ldj_u32(|j| t206.add(t208[j] as usize) as *const u8);
								let t209: R<4>;
								let t210 = bits(&t198);
								if t210.count_ones() <= 2 {
									let t211 = words2(t207);
									let mut t212 = [0u32; 16];
									let mut t213 = t210;
									while t213 != 0 {
										let j = t213.trailing_zeros() as usize;
										t213 &= t213 - 1;
										let t214 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t211[j]);
										let t215: u64 = t214 as usize as u64;
										t212[j] = t215 as u32;
										t212[8 + j] = (t215 >> 32) as u32;
									}
									t209 = regs4(t212);
								} else {
									let t216 = splat64(arg0 as usize as u64);
									t209 = i09ae6b003498f218(l, lid0, t198, t216, t207);
								}
								x43 = t209;
								let t217 = addrs_w(x43, t198);
								let t218: R<2>;
								let t219 = bits(&t198);
								if t219.count_ones() <= 2 {
									let t220 = words4(x43);
									let mut t221 = [0u32; 8];
									let mut t222 = t219;
									while t222 != 0 {
										let j = t222.trailing_zeros() as usize;
										t222 &= t222 - 1;
										let t223 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t220[8 + j] as u64) << 32 | t220[j] as u64) as usize as *const u8);
										t221[j] = if t223 { u32::MAX } else { 0 };
									}
									t218 = regs2(t221);
								} else {
									t218 = idf1bf0d3e4699a50(l, lid0, t198, x43);
								}
								let mut t224 = Z2;
								let t225 = t198 & t218;
								let t226 = t198 & !t218;
								{
									let t227 = x43 + splat64(332u64);
									let t228: [usize; 8] = core::array::from_fn(|j| t217[j].wrapping_add(332u64 as u64 as usize));
									let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
									t224 = bsl_r(t225, t229, t224);
								}
								{
									t224 = bsl_r(t226, t11, t224);
								}
								x44 = t224;
								x45 = t132;
								let mut t230 = t198;
								loop {
									let t231 = bits(&t230);
									if t231.count_ones() <= 2 {
										let mut t232 = t231;
										while t232 != 0 {
											let j = t232.trailing_zeros() as usize;
											t232 &= t232 - 1;
											let t233 = words2(x44);
											let mut x44_j: u32 = t233[j];
											let t234 = words2(x45);
											let mut x45_j: u32 = t234[j];
											loop {
												if !(x45_j < 2u32.wrapping_mul(x44_j)) { break; }
												x45_j = x45_j.wrapping_mul(2u32);
											}
											let mut t235 = words2(x45);
											t235[j] = x45_j as u32;
											x45 = regs2(t235);
										}
										break;
									}
									let t236 = splat(2u32);
									let t237 = t236 * x44;
									let t238 = clt_r(x45, t237);
									t230 = t230 & t238;
									if !any(&t230) { break; }
									let t239 = x45 * t236;
									x45 = bsl_r(t230, t239, x45);
								}
								let t240 = x36;
								x36 = x36 - t198;
								let t241 = x45 + x44;
								let t242 = t149 * t241;
								let t243 = x37 + t242;
								x37 = bsl_r(t198, t243, x37);
							}
							let t244 = t178 & live;
							let t245 = x41;
							x41 = x41.wrapping_add(1u32);
						}
						let t246 = t158 & live;
						let t247 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t248 = splat(8u32);
					let t249 = cgt_r(x36, t248);
					let t250 = t131 & t249;
					if any(&t250) {
						ie156a8186161e7b1(l, lid0, t250, x28, arg5, 5u32);
						live = live & !t250;
					}
					let t251 = t131 & live;
					if any(&t251) {
						let t252 = cat_w(lo(x37), Z2);
						let t253 = i232d6db3e563b71e(l, lid0, t251, arg5, 15u32, t252);
						let t254 = !t253;
						let t255 = t251 & t254;
						{
							live = live & !t255;
						}
						let t256 = t251 & live;
						if any(&t256) {
							let t257: R<4>;
							let t258 = bits(&t256);
							if t258.count_ones() <= 2 {
								let mut t259 = [0u32; 16];
								let mut t260 = t258;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t262: u64 = t261 as usize as u64;
									t259[j] = t262 as u32;
									t259[8 + j] = (t262 >> 32) as u32;
								}
								t257 = regs4(t259);
							} else {
								let t263 = if760e5411abc21d8(l, lid0, t256, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t257 = splat64(t263 as usize as u64);
							}
							x46 = t257;
							let t264 = addrs_w(x46, t256);
							x47 = 0u32;
							let mut t265 = t256;
							loop {
								let t266 = splat(x47);
								let t267 = clt_r(t266, x35);
								t265 = t265 & t267;
								if !any(&t265) { break; }
								let t268 = x46 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64);
								let t269: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64) as u64 as usize));
								sta_u32(t268, t265, t11);
								let t270 = t265 & live;
								let t271 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t272 = x46 + splat64(320u64);
							let t273: [usize; 8] = core::array::from_fn(|j| t264[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t272, t256, x35);
							let t274: R<2>;
							let t275 = bits(&t256);
							if t275.count_ones() <= 2 {
								let t276 = words2(x35);
								let mut t277 = [0u32; 8];
								let mut t278 = t275;
								while t278 != 0 {
									let j = t278.trailing_zeros() as usize;
									t278 &= t278 - 1;
									let t279 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t276[j]);
									t277[j] = t279;
								}
								t274 = regs2(t277);
							} else {
								t274 = i74cc5bcae0ac2465(l, lid0, t256, x35);
							}
							let t280: R<2> = lo(t274);
							let t281 = x46 + cat_w(t280, Z2);
							sta_u32(t281, t256, x36);
							x48 = t11;
							let t282: R<2>;
							let t283 = bits(&t256);
							if t283.count_ones() <= 2 {
								let t284 = words2(x35);
								let mut t285 = [0u32; 8];
								let mut t286 = t283;
								while t286 != 0 {
									let j = t286.trailing_zeros() as usize;
									t286 &= t286 - 1;
									let t287 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t284[j]);
									t285[j] = t287;
								}
								t282 = regs2(t285);
							} else {
								t282 = i74cc5bcae0ac2465(l, lid0, t256, x35);
							}
							let t288 = t282 + t149;
							x49 = t288 + t151;
							x50 = 0u32;
							let mut t289 = t256;
							loop {
								let t290 = splat(x50);
								let t291 = clt_r(t290, x38);
								t289 = t289 & t291;
								if !any(&t289) { break; }
								let mut t292 = Z2;
								let t293: R<2>;
								let t294 = bits(&t289);
								if t294.count_ones() <= 2 {
									let mut t295 = [0u32; 8];
									let mut t296 = t294;
									while t296 != 0 {
										let j = t296.trailing_zeros() as usize;
										t296 &= t296 - 1;
										let t297 = i41c38be3e37bfd23(l, lid0, splat(u32::MAX), x11, x50);
										t295[j] = t297;
									}
									t293 = regs2(t295);
								} else {
									let t298 = i41c38be3e37bfd23(l, lid0, t289, x11, x50);
									t293 = splat(t298);
								}
								let t299: R<2>;
								let t300 = bits(&t289);
								if t300.count_ones() <= 2 {
									let t301 = words2(t293);
									let mut t302 = [0u32; 8];
									let mut t303 = t300;
									while t303 != 0 {
										let j = t303.trailing_zeros() as usize;
										t303 &= t303 - 1;
										let t304 = i5360d3009e6c665d(l, lid0, splat(u32::MAX), x11, t301[j]);
										t302[j] = t304;
									}
									t299 = regs2(t302);
								} else {
									let t305 = splat64(x11 as usize as u64);
									t299 = ic4722b9aa74024dd(l, lid0, t289, t305, t293);
								}
								let t306 = splat(24u32);
								let t307 = t299 + t306;
								let t308 = ix_on(t289, t307);
								x51 = ld_u32(x11 as *const u8, t308, 1);
								x52 = 1u32;
								let mut t309 = t289;
								loop {
									let t310 = splat(x52);
									let t311 = clt_r(t310, x51);
									t309 = t309 & t311;
									if !any(&t309) { break; }
									let mut t312 = Z2;
									let t313: R<2>;
									let t314 = bits(&t309);
									if t314.count_ones() <= 2 {
										let mut t315 = [0u32; 8];
										let mut t316 = t314;
										while t316 != 0 {
											let j = t316.trailing_zeros() as usize;
											t316 &= t316 - 1;
											let t317 = i4fbac0142d7a0b01(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52);
											t315[j] = vgetq_lane_u32::<0>(t317[0]);
										}
										t313 = regs2(t315);
									} else {
										t313 = i4fbac0142d7a0b01(l, lid0, t309, x11, x14, x18, x50, x52);
									}
									x53 = t313;
									let t318 = ceq_r(x53, t11);
									let t319 = t309 & !t318;
									let mut t320: R<2> = t318;
									if any(&t319) {
										let t321: R<2>;
										let t322 = bits(&t319);
										if t322.count_ones() <= 2 {
											let t323 = words2(x53);
											let mut t324 = [0u32; 8];
											let mut t325 = t322;
											while t325 != 0 {
												let j = t325.trailing_zeros() as usize;
												t325 &= t325 - 1;
												let t326 = i82fab63c310d2a14(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52, t323[j]);
												t324[j] = vgetq_lane_u32::<0>(t326[0]);
											}
											t321 = regs2(t324);
										} else {
											t321 = i0b855fea1ad32faa(l, lid0, t319, x11, x14, x18, x50, x52, x53);
										}
										let t327 = !t321;
										t320 = bsl_r(t319, t327, t320);
									}
									let t328 = t309 & t320;
									if any(&t328) {
										t312 = t312 | t328;
									}
									let t329: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t309[r], live[r]), t312[r])));
									if any(&t329) {
										let t330 = splat(1u32);
										let t331 = x53 - t330;
										let t332 = splat(255u32);
										x54 = t331 & t332;
										let t333: R<2>;
										let t334 = bits(&t329);
										if t334.count_ones() <= 2 {
											let t335 = words2(x35);
											let mut t336 = [0u32; 8];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t335[j]);
												t336[j] = t338;
											}
											t333 = regs2(t336);
										} else {
											t333 = i74cc5bcae0ac2465(l, lid0, t329, x35);
										}
										let t339 = t333 + t149;
										let t340 = splat(20u32);
										let t341 = t340 * x48;
										x55 = t339 + t341;
										let t342 = splat(5u32);
										let t343 = t342 + x54;
										let t344 = ix_on(t329, t343);
										let t345 = arg1 as *const u32;
										let mut t346 = Z2;
										let t347 = words2(t344);
										t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
										let t348: R<4>;
										let t349 = bits(&t329);
										if t349.count_ones() <= 2 {
											let t350 = words2(t346);
											let mut t351 = [0u32; 16];
											let mut t352 = t349;
											while t352 != 0 {
												let j = t352.trailing_zeros() as usize;
												t352 &= t352 - 1;
												let t353 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t350[j]);
												let t354: u64 = t353 as usize as u64;
												t351[j] = t354 as u32;
												t351[8 + j] = (t354 >> 32) as u32;
											}
											t348 = regs4(t351);
										} else {
											let t355 = splat64(arg0 as usize as u64);
											t348 = i09ae6b003498f218(l, lid0, t329, t355, t346);
										}
										x56 = t348;
										let t356 = addrs_w(x56, t329);
										let t357: R<2>;
										let t358 = bits(&t329);
										if t358.count_ones() <= 2 {
											let t359 = words4(x56);
											let mut t360 = [0u32; 8];
											let mut t361 = t358;
											while t361 != 0 {
												let j = t361.trailing_zeros() as usize;
												t361 &= t361 - 1;
												let t362 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8);
												t360[j] = if t362 { u32::MAX } else { 0 };
											}
											t357 = regs2(t360);
										} else {
											t357 = idf1bf0d3e4699a50(l, lid0, t329, x56);
										}
										let mut t363 = Z2;
										let t364 = t329 & t357;
										let t365 = t329 & !t357;
										{
											let t366 = x56 + splat64(332u64);
											let t367: [usize; 8] = core::array::from_fn(|j| t356[j].wrapping_add(332u64 as u64 as usize));
											let t368 = ldj_u32(|j| (t367[j] as *const u8) as *const u8);
											t363 = bsl_r(t364, t368, t363);
										}
										{
											t363 = bsl_r(t365, t11, t363);
										}
										x57 = t363;
										x58 = t132;
										let mut t369 = t329;
										loop {
											let t370 = bits(&t369);
											if t370.count_ones() <= 2 {
												let mut t371 = t370;
												while t371 != 0 {
													let j = t371.trailing_zeros() as usize;
													t371 &= t371 - 1;
													let t372 = words2(x57);
													let mut x57_j: u32 = t372[j];
													let t373 = words2(x58);
													let mut x58_j: u32 = t373[j];
													loop {
														if !(x58_j < 2u32.wrapping_mul(x57_j)) { break; }
														x58_j = x58_j.wrapping_mul(2u32);
													}
													let mut t374 = words2(x58);
													t374[j] = x58_j as u32;
													x58 = regs2(t374);
												}
												break;
											}
											let t375 = splat(2u32);
											let t376 = t375 * x57;
											let t377 = clt_r(x58, t376);
											t369 = t369 & t377;
											if !any(&t369) { break; }
											let t378 = x58 * t375;
											x58 = bsl_r(t369, t378, x58);
										}
										let t379 = x55 + t11;
										let t380: R<2> = lo(t379);
										let t381 = x46 + cat_w(t380, Z2);
										sta_u32(t381, t329, x54);
										let t382 = x53 - t330;
										let t383: R<2> = R(core::array::from_fn(|r| vshlq_u32(t382[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
										let t384 = x55 + t149;
										let t385: R<2> = lo(t384);
										let t386 = x46 + cat_w(t385, Z2);
										sta_u32(t386, t329, t383);
										let t387 = x55 + t248;
										let t388: R<2> = lo(t387);
										let t389 = x46 + cat_w(t388, Z2);
										sta_u32(t389, t329, x58);
										let t390 = splat(12u32);
										let t391 = x55 + t390;
										let t392: R<2> = lo(t391);
										let t393 = x46 + cat_w(t392, Z2);
										sta_u32(t393, t329, x49);
										let t394 = t149 * x58;
										let t395 = x49 + t394;
										let t396 = x55 + t132;
										let t397: R<2> = lo(t396);
										let t398 = x46 + cat_w(t397, Z2);
										sta_u32(t398, t329, t395);
										x59 = 0u32;
										let mut t399 = t329;
										loop {
											let t400 = splat(x59);
											let t401 = clt_r(t400, x58);
											t399 = t399 & t401;
											if !any(&t399) { break; }
											let t402 = splat(4u32.wrapping_mul(x59));
											let t403 = x49 + t402;
											let t404: R<2> = lo(t403);
											let t405 = x46 + cat_w(t404, Z2);
											sta_u32(t405, t399, t11);
											let t406 = t399 & live;
											let t407 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t408 = x58 + x57;
										let t409 = t149 * t408;
										let t410 = x49 + t409;
										x49 = bsl_r(t329, t410, x49);
										let t411 = x48;
										x48 = x48 - t329;
									}
									let t412 = t309 & live;
									let t413 = x52;
									x52 = x52.wrapping_add(1u32);
								}
								let t414 = t289 & live;
								let t415 = x50;
								x50 = x50.wrapping_add(1u32);
							}
							let t416 = bits(&t256);
							if t416 != 0 {
							    let j = 31 - t416.leading_zeros() as usize;
							    (x28.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x35)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x60 = 0u32;
				let mut t417 = live;
				loop {
					let t418 = splat(if x60 < 8u32 { u32::MAX } else { 0 });
					t417 = t417 & t418;
					if !any(&t417) { break; }
					let mut t419 = Z2;
					x61 = t11;
					x62 = 0u32;
					loop {
						if !(x62 < x20) { break; }
						x63 = i41b3bf4523846e6f(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
						let t420 = splat(4294967295u32);
						let t421 = cne_r(x63, t420);
						let t422 = t417 & t421;
						let mut t423: R<2> = t421;
						if any(&t422) {
							let t424: R<2>;
							let t425 = bits(&t422);
							if t425.count_ones() <= 2 {
								let mut t426 = [0u32; 8];
								let mut t427 = t425;
								while t427 != 0 {
									let j = t427.trailing_zeros() as usize;
									t427 &= t427 - 1;
									let t428 = i25db060e9b5c4921(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = regs2(t426);
							} else {
								t424 = i25db060e9b5c4921(l, lid0, t422, x11, x14, x15, x62, x17);
							}
							let t429 = splat(x60);
							let t430 = ceq_r(t424, t429);
							t423 = bsl_r(t422, t430, t423);
						}
						let t431 = t417 & t423;
						if any(&t431) {
							let t432: R<2>;
							let t433 = bits(&t431);
							if t433.count_ones() <= 2 {
								let t434 = words2(x63);
								let mut t435 = [0u32; 8];
								let mut t436 = t433;
								while t436 != 0 {
									let j = t436.trailing_zeros() as usize;
									t436 &= t436 - 1;
									let t437 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t434[j]);
									t435[j] = t437;
								}
								t432 = regs2(t435);
							} else {
								t432 = i0fa3f854973ec0ad(l, lid0, t431, x16, x63);
							}
							let t438 = x61 + t432;
							x61 = bsl_r(t431, t438, x61);
						}
						let t439 = x62;
						x62 = x62.wrapping_add(1u32);
					}
					let t440 = ceq_r(x61, t11);
					let t441 = t417 & t440;
					if any(&t441) {
						t419 = t419 | t441;
					}
					let t442: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t417[r], live[r]), t419[r])));
					if any(&t442) {
						let t443: R<4>;
						let t444 = bits(&t442);
						if t444.count_ones() <= 2 {
							let mut t445 = [0u32; 16];
							let mut t446 = t444;
							while t446 != 0 {
								let j = t446.trailing_zeros() as usize;
								t446 &= t446 - 1;
								let t447: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t448 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t447);
								let t449: u64 = t448 as usize as u64;
								t445[j] = t449 as u32;
								t445[8 + j] = (t449 >> 32) as u32;
							}
							t443 = regs4(t445);
						} else {
							let t450: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t451 = if760e5411abc21d8(l, lid0, t442, arg0, t450);
							t443 = splat64(t451 as usize as u64);
						}
						x64 = ifdd8b38b53c3bef1(l, lid0, t442, t443, x61);
						let t452 = splat(4294967295u32);
						let t453 = ceq_r(x64, t452);
						let mut t454 = Z2;
						let t455 = t442 & t453;
						let t456 = t442 & !t453;
						{
							let t457 = splat(268435455u32);
							t454 = bsl_r(t455, t457, t454);
						}
						{
							t454 = bsl_r(t456, x64, t454);
						}
						x65 = t454;
						x66 = 0u32;
						let mut t458 = t442;
						loop {
							let t459 = splat(if x66 < x20 { u32::MAX } else { 0 });
							t458 = t458 & t459;
							if !any(&t458) { break; }
							let mut t460 = Z2;
							x67 = i41b3bf4523846e6f(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
							let t461 = ceq_r(x67, t452);
							let t462 = t458 & !t461;
							let mut t463: R<2> = t461;
							if any(&t462) {
								let t464: R<2>;
								let t465 = bits(&t462);
								if t465.count_ones() <= 2 {
									let mut t466 = [0u32; 8];
									let mut t467 = t465;
									while t467 != 0 {
										let j = t467.trailing_zeros() as usize;
										t467 &= t467 - 1;
										let t468 = i25db060e9b5c4921(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = regs2(t466);
								} else {
									t464 = i25db060e9b5c4921(l, lid0, t462, x11, x14, x15, x66, x17);
								}
								let t469 = splat(x60);
								let t470 = cne_r(t464, t469);
								t463 = bsl_r(t462, t470, t463);
							}
							let t471 = t458 & !t463;
							let mut t472: R<2> = t463;
							if any(&t471) {
								let t473: R<2>;
								let t474 = bits(&t471);
								if t474.count_ones() <= 2 {
									let t475 = words2(x67);
									let mut t476 = [0u32; 8];
									let mut t477 = t474;
									while t477 != 0 {
										let j = t477.trailing_zeros() as usize;
										t477 &= t477 - 1;
										let t478 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t475[j]);
										t476[j] = t478;
									}
									t473 = regs2(t476);
								} else {
									t473 = i0fa3f854973ec0ad(l, lid0, t471, x16, x67);
								}
								let t479 = ceq_r(t473, t11);
								t472 = bsl_r(t471, t479, t472);
							}
							let t480 = t458 & t472;
							if any(&t480) {
								t460 = t460 | t480;
							}
							let t481: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t458[r], live[r]), t460[r])));
							if any(&t481) {
								let t482 = splat(4u32);
								let t483 = t482 * x67;
								let t484 = splat(3u32);
								let t485 = t483 + t484;
								let t486 = t482 * t485;
								let t487 = splat(384u32);
								let t488 = t487 + t486;
								let t489 = words2(t488);
								stj_u32(t481, x65, |j| (x16 as *mut u8).add(t489[j] as usize * 1));
								let t490 = splat(268435455u32);
								let t491 = cne_r(x65, t490);
								let t492 = t481 & t491;
								if any(&t492) {
									let t493: R<2>;
									let t494 = bits(&t492);
									if t494.count_ones() <= 2 {
										let t495 = words2(x67);
										let mut t496 = [0u32; 8];
										let mut t497 = t494;
										while t497 != 0 {
											let j = t497.trailing_zeros() as usize;
											t497 &= t497 - 1;
											let t498 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t495[j]);
											t496[j] = t498;
										}
										t493 = regs2(t496);
									} else {
										t493 = i0fa3f854973ec0ad(l, lid0, t492, x16, x67);
									}
									let t499 = x65 + t493;
									x65 = bsl_r(t492, t499, x65);
									let t500: R<2>;
									let t501 = bits(&t492);
									if t501.count_ones() <= 2 {
										let t502 = words2(x67);
										let mut t503 = [0u32; 8];
										let mut t504 = t501;
										while t504 != 0 {
											let j = t504.trailing_zeros() as usize;
											t504 &= t504 - 1;
											let t505 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t502[j]);
											t503[j] = t505;
										}
										t500 = regs2(t503);
									} else {
										t500 = i0fa3f854973ec0ad(l, lid0, t492, x16, x67);
									}
									let t506: R<2> = lo(t500);
									let t507 = x23 + cat_w(t506, Z2);
									x23 = bsl_w(t492, t507, x23);
								}
							}
							let t508 = t458 & live;
							let t509 = x66;
							x66 = x66.wrapping_add(1u32);
						}
					}
					let t510 = t417 & live;
					let t511 = x60;
					x60 = x60.wrapping_add(1u32);
				}
				x68 = 0u32;
				let mut t512 = live;
				loop {
					let t513 = splat(if x68 < x20 { u32::MAX } else { 0 });
					t512 = t512 & t513;
					if !any(&t512) { break; }
					let mut t514 = Z2;
					let t515: R<2>;
					let t516 = bits(&t512);
					if t516.count_ones() <= 2 {
						let mut t517 = [0u32; 8];
						let mut t518 = t516;
						while t518 != 0 {
							let j = t518.trailing_zeros() as usize;
							t518 &= t518 - 1;
							let t519 = i1865cebf6b1e8bf7(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = regs2(t517);
					} else {
						t515 = i1865cebf6b1e8bf7(l, lid0, t512, x11, x14, x15, x68, x17, x18);
					}
					let t520 = splat(4294967295u32);
					let t521 = cne_r(t515, t520);
					let t522 = t512 & t521;
					let mut t523: R<2> = t521;
					if any(&t522) {
						let t524: R<2>;
						let t525 = bits(&t522);
						if t525.count_ones() <= 2 {
							let mut t526 = [0u32; 8];
							let mut t527 = t525;
							while t527 != 0 {
								let j = t527.trailing_zeros() as usize;
								t527 &= t527 - 1;
								let t528 = i2e9773cdb0b650b1(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = regs2(t526);
						} else {
							t524 = i2e9773cdb0b650b1(l, lid0, t522, x11, x14, x15, x68, x17);
						}
						t523 = bsl_r(t522, t524, t523);
					}
					let t529 = t512 & t523;
					{
						let t530 = splat(1610612736u32);
						let t531 = t530 | x27;
						let t532: R<2>;
						let t533 = bits(&t529);
						if t533.count_ones() <= 2 {
							let mut t534 = [0u32; 8];
							let mut t535 = t533;
							while t535 != 0 {
								let j = t535.trailing_zeros() as usize;
								t535 &= t535 - 1;
								let t536 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x68, 3u32);
								t534[j] = t536;
							}
							t532 = regs2(t534);
						} else {
							let t537 = i42df9b8a8d868343(l, lid0, t529, x15, x68, 3u32);
							t532 = splat(t537);
						}
						let t538 = words2(t532);
						stj_u32(t529, t531, |j| (x15 as *mut u8).add(t538[j] as usize * 1));
						let t539 = x27;
						x27 = x27 - t529;
					}
					let t540 = splat(x68);
					let t541 = t15.as_ptr();
					x70 = ib964870a4703469c(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
					let t542 = ceq_r(x70, t520);
					let t543 = t512 & t542;
					if any(&t543) {
						t514 = t514 | t543;
					}
					let t544: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t512[r], live[r]), t514[r])));
					if any(&t544) {
						let t545: R<2>;
						let t546 = bits(&t544);
						if t546.count_ones() <= 2 {
							let t547 = words2(x70);
							let mut t548 = [0u32; 8];
							let mut t549 = t546;
							while t549 != 0 {
								let j = t549.trailing_zeros() as usize;
								t549 &= t549 - 1;
								let t550 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t547[j]);
								t548[j] = t550;
							}
							t545 = regs2(t548);
						} else {
							t545 = i5b5f1786a106057f(l, lid0, t544, x16, x70);
						}
						let t551 = splat(9u32);
						let t552 = x69[1] + t551;
						let t553 = splat(8u32);
						let t554 = t553 * t552;
						let t555 = t545 + t554;
						let t556 = splat64(268435455i64 as u64);
						let t557 = words2(t555);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t557[j] as usize * 1));
						let t558: R<2>;
						let t559 = bits(&t544);
						if t559.count_ones() <= 2 {
							let t560 = words2(x70);
							let mut t561 = [0u32; 8];
							let mut t562 = t559;
							while t562 != 0 {
								let j = t562.trailing_zeros() as usize;
								t562 &= t562 - 1;
								let t563 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t560[j]);
								t561[j] = t563;
							}
							t558 = regs2(t561);
						} else {
							t558 = i5b5f1786a106057f(l, lid0, t544, x16, x70);
						}
						let t564 = splat(10u32);
						let t565 = x69[1] + t564;
						let t566 = t553 * t565;
						let t567 = t558 + t566;
						let t568 = words2(t567);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t568[j] as usize * 1));
						let t569: R<2>;
						let t570 = bits(&t544);
						if t570.count_ones() <= 2 {
							let t571 = words2(x70);
							let t572 = words2(x69[1]);
							let mut t573 = [0u32; 8];
							let mut t574 = t570;
							while t574 != 0 {
								let j = t574.trailing_zeros() as usize;
								t574 &= t574 - 1;
								let t575 = ie0112162f73f8e47(l, lid0, x16, t571[j], t572[j], x19);
								t573[j] = vgetq_lane_u32::<0>(t575[0]);
							}
							t569 = regs2(t573);
						} else {
							t569 = i488a5356ac379b52(l, lid0, t544, x16, x70, x69[1], x19);
						}
						let t576 = t544 & t569;
						{
							let t577: R<2>;
							let t578 = bits(&t576);
							if t578.count_ones() <= 2 {
								let t579 = words2(x70);
								let mut t580 = [0u32; 8];
								let mut t581 = t578;
								while t581 != 0 {
									let j = t581.trailing_zeros() as usize;
									t581 &= t581 - 1;
									let t582 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t579[j]);
									t580[j] = t582;
								}
								t577 = regs2(t580);
							} else {
								t577 = i5b5f1786a106057f(l, lid0, t576, x16, x70);
							}
							let t583 = x69[1] + t564;
							let t584 = t553 * t583;
							let t585 = t577 + t584;
							let t586 = cat_w(lo(x27), Z2);
							let t587 = words2(t585);
							stj_u64(t576, t586, |j| (x16 as *mut u8).add(t587[j] as usize * 1));
							let t588 = x27;
							x27 = x27 - t576;
						}
					}
					let t589 = t512 & live;
					let t590 = x68;
					x68 = x68.wrapping_add(1u32);
				}
				let t591 = bits(&live);
				if t591 != 0 {
				    let j = 31 - t591.leading_zeros() as usize;
				    (x28.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x27)[j]);
				}
				x71 = 0u32;
				let mut t592 = live;
				loop {
					let t593 = splat(if x71 < 8u32 { u32::MAX } else { 0 });
					t592 = t592 & t593;
					if !any(&t592) { break; }
					let mut t594 = Z2;
					x72 = t11;
					x73 = 0u32;
					loop {
						if !(x73 < x20) { break; }
						let t595 = splat(x73);
						let t596 = t15.as_ptr();
						x75 = ib964870a4703469c(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
						let t597 = splat(4294967295u32);
						let t598 = cne_r(x75, t597);
						let t599 = splat(x71);
						let t600 = ceq_r(x74[4], t599);
						let t601 = t598 & t600;
						let t602 = t592 & t601;
						if any(&t602) {
							let t603: R<2>;
							let t604 = bits(&t602);
							if t604.count_ones() <= 2 {
								let t605 = words2(x75);
								let t606 = words2(x74[1]);
								let mut t607 = [0u32; 8];
								let mut t608 = t604;
								while t608 != 0 {
									let j = t608.trailing_zeros() as usize;
									t608 &= t608 - 1;
									let t609 = i34b49ad040341e56(l, lid0, x16, t605[j], t606[j], x19);
									t607[j] = vgetq_lane_u32::<0>(t609[0]);
								}
								t603 = regs2(t607);
							} else {
								t603 = i56c1a16f25921126(l, lid0, t602, x16, x75, x74[1], x19);
							}
							let t610 = x72 + t603;
							x72 = bsl_r(t602, t610, x72);
						}
						let t611: R<2>;
						let t612 = bits(&t592);
						if t612.count_ones() <= 2 {
							let mut t613 = [0u32; 8];
							let mut t614 = t612;
							while t614 != 0 {
								let j = t614.trailing_zeros() as usize;
								t614 &= t614 - 1;
								let t615 = i1865cebf6b1e8bf7(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = regs2(t613);
						} else {
							t611 = i1865cebf6b1e8bf7(l, lid0, t592, x11, x14, x15, x73, x17, x18);
						}
						let t616 = splat(x71);
						let t617 = ceq_r(t611, t616);
						let t618 = t592 & t617;
						let mut t619: R<2> = t617;
						if any(&t618) {
							let t620: R<2>;
							let t621 = bits(&t618);
							if t621.count_ones() <= 2 {
								let mut t622 = [0u32; 8];
								let mut t623 = t621;
								while t623 != 0 {
									let j = t623.trailing_zeros() as usize;
									t623 &= t623 - 1;
									let t624 = i2e9773cdb0b650b1(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = regs2(t622);
							} else {
								t620 = i2e9773cdb0b650b1(l, lid0, t618, x11, x14, x15, x73, x17);
							}
							let t625 = !t620;
							t619 = bsl_r(t618, t625, t619);
						}
						let t626 = t592 & t619;
						{
							let t627 = x72;
							x72 = x72 - t626;
						}
						let t628 = t592 & !t619;
						if any(&t628) {
							let t629: R<2>;
							let t630 = bits(&t628);
							if t630.count_ones() <= 2 {
								let mut t631 = [0u32; 8];
								let mut t632 = t630;
								while t632 != 0 {
									let j = t632.trailing_zeros() as usize;
									t632 &= t632 - 1;
									let t633 = i27ac4a79cc27db1a(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = regs2(t631);
							} else {
								t629 = i27ac4a79cc27db1a(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635 = ceq_r(t629, t634);
							let t636 = t628 & t635;
							if any(&t636) {
								let t637 = i5d07f68b02ca991e(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
								let t638: R<2>;
								let t639 = bits(&t636);
								if t639.count_ones() <= 2 {
									let mut t640 = [0u32; 8];
									let mut t641 = t639;
									while t641 != 0 {
										let j = t641.trailing_zeros() as usize;
										t641 &= t641 - 1;
										let t642 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x73, 0u32);
										t640[j] = t642;
									}
									t638 = regs2(t640);
								} else {
									let t643 = i42df9b8a8d868343(l, lid0, t636, x15, x73, 0u32);
									t638 = splat(t643);
								}
								let t644 = ix_on(t636, t638);
								let t645 = ld_u32(x15 as *const u8, t644, 1);
								let t646: R<2>;
								let t647 = bits(&t636);
								if t647.count_ones() <= 2 {
									let t648 = words2(t645);
									let mut t649 = [0u32; 8];
									let mut t650 = t647;
									while t650 != 0 {
										let j = t650.trailing_zeros() as usize;
										t650 &= t650 - 1;
										let t651 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x11, t648[j], x17);
										t649[j] = t651;
									}
									t646 = regs2(t649);
								} else {
									let t652 = splat64(x11 as usize as u64);
									let t653 = splat(x17);
									t646 = iff65a2ae1240dfca(l, lid0, t636, t652, t645, t653);
								}
								let t654: R<2>;
								let t655 = bits(&t636);
								if t655.count_ones() <= 2 {
									let t656 = words2(t646);
									let mut t657 = [0u32; 8];
									let mut t658 = t655;
									while t658 != 0 {
										let j = t658.trailing_zeros() as usize;
										t658 &= t658 - 1;
										let t659 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t656[j]);
										t657[j] = t659;
									}
									t654 = regs2(t657);
								} else {
									t654 = i6ef72e7722b16952(l, lid0, t636, x11, t646);
								}
								let t660: R<2>;
								let t661 = bits(&t636);
								if t661.count_ones() <= 2 {
									let t662 = words2(t637);
									let t663 = words2(t654);
									let mut t664 = [0u32; 8];
									let mut t665 = t661;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = i8a21d8c924a8c7ea(l, lid0, splat(u32::MAX), x16, x15, x73, t662[j], t663[j]);
										t664[j] = t666;
									}
									t660 = regs2(t664);
								} else {
									t660 = i40733bf6d3066234(l, lid0, t636, x16, x15, x73, t637, t654);
								}
								let t667 = x72 + t660;
								x72 = bsl_r(t636, t667, x72);
							}
						}
						let t668 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t669 = ceq_r(x72, t11);
					let t670 = t592 & t669;
					if any(&t670) {
						t594 = t594 | t670;
					}
					let t671: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t592[r], live[r]), t594[r])));
					if any(&t671) {
						let t672: R<4>;
						let t673 = bits(&t671);
						if t673.count_ones() <= 2 {
							let mut t674 = [0u32; 16];
							let mut t675 = t673;
							while t675 != 0 {
								let j = t675.trailing_zeros() as usize;
								t675 &= t675 - 1;
								let t676: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t677 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t676);
								let t678: u64 = t677 as usize as u64;
								t674[j] = t678 as u32;
								t674[8 + j] = (t678 >> 32) as u32;
							}
							t672 = regs4(t674);
						} else {
							let t679: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t680 = if760e5411abc21d8(l, lid0, t671, arg0, t679);
							t672 = splat64(t680 as usize as u64);
						}
						x76 = ifdd8b38b53c3bef1(l, lid0, t671, t672, x72);
						let t681 = splat(4294967295u32);
						let t682 = ceq_r(x76, t681);
						let mut t683 = Z2;
						let t684 = t671 & t682;
						let t685 = t671 & !t682;
						{
							let t686 = splat(268435455u32);
							t683 = bsl_r(t684, t686, t683);
						}
						{
							t683 = bsl_r(t685, x76, t683);
						}
						x77 = t683;
						x78 = 0u32;
						let mut t687 = t671;
						loop {
							let t688 = splat(if x78 < x20 { u32::MAX } else { 0 });
							t687 = t687 & t688;
							if !any(&t687) { break; }
							let mut t689 = Z2;
							let t690 = splat(x78);
							let t691 = t15.as_ptr();
							x80 = ib964870a4703469c(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
							let t692 = cne_r(x80, t681);
							let t693 = t687 & t692;
							if any(&t693) {
								let t694 = splat(x71);
								let t695 = ceq_r(x79[4], t694);
								let mut t696 = Z2;
								let t697 = t693 & t695;
								let t698 = t693 & !t695;
								if any(&t697) {
									let t699: R<2>;
									let t700 = bits(&t697);
									if t700.count_ones() <= 2 {
										let t701 = words2(x80);
										let t702 = words2(x79[1]);
										let mut t703 = [0u32; 8];
										let mut t704 = t700;
										while t704 != 0 {
											let j = t704.trailing_zeros() as usize;
											t704 &= t704 - 1;
											let t705 = i34b49ad040341e56(l, lid0, x16, t701[j], t702[j], x19);
											t703[j] = vgetq_lane_u32::<0>(t705[0]);
										}
										t699 = regs2(t703);
									} else {
										t699 = i56c1a16f25921126(l, lid0, t697, x16, x80, x79[1], x19);
									}
									t696 = bsl_r(t697, t699, t696);
								}
								{
									t696 = bsl_r(t698, t11, t696);
								}
								x81 = t696;
								let t706 = cgt_r(x81, t11);
								let t707 = t693 & t706;
								{
									let t708: R<2>;
									let t709 = bits(&t707);
									if t709.count_ones() <= 2 {
										let t710 = words2(x80);
										let mut t711 = [0u32; 8];
										let mut t712 = t709;
										while t712 != 0 {
											let j = t712.trailing_zeros() as usize;
											t712 &= t712 - 1;
											let t713 = i6691f9f0efe81a7f(l, lid0, splat(u32::MAX), x16, t710[j]);
											t711[j] = t713;
										}
										t708 = regs2(t711);
									} else {
										t708 = i5b5f1786a106057f(l, lid0, t707, x16, x80);
									}
									let t714 = splat(9u32);
									let t715 = x79[1] + t714;
									let t716 = splat(8u32);
									let t717 = t716 * t715;
									let t718 = t708 + t717;
									let t719 = cat_w(lo(x77), Z2);
									let t720 = words2(t718);
									stj_u64(t707, t719, |j| (x16 as *mut u8).add(t720[j] as usize * 1));
									let t721 = splat(268435455u32);
									let t722 = cne_r(x77, t721);
									let t723 = t707 & t722;
									{
										let t724 = x77 + x81;
										x77 = bsl_r(t723, t724, x77);
										let t725: R<2> = lo(x81);
										let t726 = x23 + cat_w(t725, Z2);
										x23 = bsl_w(t723, t726, x23);
									}
								}
								t689 = t689 | t693;
							}
							let t727: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t687[r], live[r]), t689[r])));
							if any(&t727) {
								let t728: R<2>;
								let t729 = bits(&t727);
								if t729.count_ones() <= 2 {
									let mut t730 = [0u32; 8];
									let mut t731 = t729;
									while t731 != 0 {
										let j = t731.trailing_zeros() as usize;
										t731 &= t731 - 1;
										let t732 = i27ac4a79cc27db1a(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = regs2(t730);
								} else {
									t728 = i27ac4a79cc27db1a(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734 = ceq_r(t728, t733);
								let mut t735 = Z2;
								let t736 = t727 & t734;
								let t737 = t727 & !t734;
								if any(&t736) {
									let t738 = i5d07f68b02ca991e(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
									let t739: R<2>;
									let t740 = bits(&t736);
									if t740.count_ones() <= 2 {
										let mut t741 = [0u32; 8];
										let mut t742 = t740;
										while t742 != 0 {
											let j = t742.trailing_zeros() as usize;
											t742 &= t742 - 1;
											let t743 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 0u32);
											t741[j] = t743;
										}
										t739 = regs2(t741);
									} else {
										let t744 = i42df9b8a8d868343(l, lid0, t736, x15, x78, 0u32);
										t739 = splat(t744);
									}
									let t745 = ix_on(t736, t739);
									let t746 = ld_u32(x15 as *const u8, t745, 1);
									let t747: R<2>;
									let t748 = bits(&t736);
									if t748.count_ones() <= 2 {
										let t749 = words2(t746);
										let mut t750 = [0u32; 8];
										let mut t751 = t748;
										while t751 != 0 {
											let j = t751.trailing_zeros() as usize;
											t751 &= t751 - 1;
											let t752 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x11, t749[j], x17);
											t750[j] = t752;
										}
										t747 = regs2(t750);
									} else {
										let t753 = splat64(x11 as usize as u64);
										let t754 = splat(x17);
										t747 = iff65a2ae1240dfca(l, lid0, t736, t753, t746, t754);
									}
									let t755: R<2>;
									let t756 = bits(&t736);
									if t756.count_ones() <= 2 {
										let t757 = words2(t747);
										let mut t758 = [0u32; 8];
										let mut t759 = t756;
										while t759 != 0 {
											let j = t759.trailing_zeros() as usize;
											t759 &= t759 - 1;
											let t760 = i77d7cf80b0d45d07(l, lid0, splat(u32::MAX), x11, t757[j]);
											t758[j] = t760;
										}
										t755 = regs2(t758);
									} else {
										t755 = i6ef72e7722b16952(l, lid0, t736, x11, t747);
									}
									let t761: R<2>;
									let t762 = bits(&t736);
									if t762.count_ones() <= 2 {
										let t763 = words2(t738);
										let t764 = words2(t755);
										let mut t765 = [0u32; 8];
										let mut t766 = t762;
										while t766 != 0 {
											let j = t766.trailing_zeros() as usize;
											t766 &= t766 - 1;
											let t767 = i8a21d8c924a8c7ea(l, lid0, splat(u32::MAX), x16, x15, x78, t763[j], t764[j]);
											t765[j] = t767;
										}
										t761 = regs2(t765);
									} else {
										t761 = i40733bf6d3066234(l, lid0, t736, x16, x15, x78, t738, t755);
									}
									t735 = bsl_r(t736, t761, t735);
								}
								{
									t735 = bsl_r(t737, t11, t735);
								}
								x82 = t735;
								let t768 = cgt_r(x82, t11);
								let t769 = t727 & t768;
								if any(&t769) {
									let t770 = splat(1610612736u32);
									let t771 = t770 | x77;
									let t772: R<2>;
									let t773 = bits(&t769);
									if t773.count_ones() <= 2 {
										let mut t774 = [0u32; 8];
										let mut t775 = t773;
										while t775 != 0 {
											let j = t775.trailing_zeros() as usize;
											t775 &= t775 - 1;
											let t776 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 3u32);
											t774[j] = t776;
										}
										t772 = regs2(t774);
									} else {
										let t777 = i42df9b8a8d868343(l, lid0, t769, x15, x78, 3u32);
										t772 = splat(t777);
									}
									let t778 = words2(t772);
									stj_u32(t769, t771, |j| (x15 as *mut u8).add(t778[j] as usize * 1));
									let t779 = splat(268435455u32);
									let t780 = cne_r(x77, t779);
									let t781 = t769 & t780;
									{
										let t782 = x77 + x82;
										x77 = bsl_r(t781, t782, x77);
										let t783: R<2> = lo(x82);
										let t784 = x23 + cat_w(t783, Z2);
										x23 = bsl_w(t781, t784, x23);
									}
									t689 = t689 | t769;
								}
								let t785: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t727[r], live[r]), t689[r])));
								if any(&t785) {
									let t786: R<2>;
									let t787 = bits(&t785);
									if t787.count_ones() <= 2 {
										let mut t788 = [0u32; 8];
										let mut t789 = t787;
										while t789 != 0 {
											let j = t789.trailing_zeros() as usize;
											t789 &= t789 - 1;
											let t790 = i1865cebf6b1e8bf7(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = regs2(t788);
									} else {
										t786 = i1865cebf6b1e8bf7(l, lid0, t785, x11, x14, x15, x78, x17, x18);
									}
									let t791 = splat(x71);
									let t792 = cne_r(t786, t791);
									let t793 = t785 & !t792;
									let mut t794: R<2> = t792;
									if any(&t793) {
										let t795: R<2>;
										let t796 = bits(&t793);
										if t796.count_ones() <= 2 {
											let mut t797 = [0u32; 8];
											let mut t798 = t796;
											while t798 != 0 {
												let j = t798.trailing_zeros() as usize;
												t798 &= t798 - 1;
												let t799 = i2e9773cdb0b650b1(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = regs2(t797);
										} else {
											t795 = i2e9773cdb0b650b1(l, lid0, t793, x11, x14, x15, x78, x17);
										}
										t794 = bsl_r(t793, t795, t794);
									}
									let t800 = t785 & t794;
									if any(&t800) {
										t689 = t689 | t800;
									}
									let t801: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t785[r], live[r]), t689[r])));
									if any(&t801) {
										let t802 = splat(1610612736u32);
										let t803 = t802 | x77;
										let t804: R<2>;
										let t805 = bits(&t801);
										if t805.count_ones() <= 2 {
											let mut t806 = [0u32; 8];
											let mut t807 = t805;
											while t807 != 0 {
												let j = t807.trailing_zeros() as usize;
												t807 &= t807 - 1;
												let t808 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x78, 3u32);
												t806[j] = t808;
											}
											t804 = regs2(t806);
										} else {
											let t809 = i42df9b8a8d868343(l, lid0, t801, x15, x78, 3u32);
											t804 = splat(t809);
										}
										let t810 = words2(t804);
										stj_u32(t801, t803, |j| (x15 as *mut u8).add(t810[j] as usize * 1));
										let t811 = splat(268435455u32);
										let t812 = cne_r(x77, t811);
										let t813 = t801 & t812;
										{
											let t814 = x77;
											x77 = x77 - t813;
											let t815 = x23 + splat64(1u64);
											let t816 = x23;
											x23 = bsl_w(t813, t815, x23);
										}
									}
								}
							}
							let t817 = t687 & live;
							let t818 = x78;
							x78 = x78.wrapping_add(1u32);
						}
					}
					let t819 = t592 & live;
					let t820 = x71;
					x71 = x71.wrapping_add(1u32);
				}
				let t821 = splat64((x28.wrapping_add(344usize) as *const u64).read_unaligned()) + x23;
				let t822 = words4(t821);
				let t823 = bits(&live);
				if t823 != 0 { let j = 31 - t823.leading_zeros() as usize; (x28.wrapping_add(344usize) as *mut u64).write_unaligned((t822[8 + j] as u64) << 32 | t822[j] as u64); }
			}
		}
	}
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i70eaec09a0f80a70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xval`.
pub(super) unsafe fn i71642875a6c5ea05(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<2> = lo(x1);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = ceq_r(t5, t6);
	let mut t8 = Z4;
	let t9 = live & t7;
	let t10 = live & !t7;
	if any(&t9) {
		let t11 = ix_on(t9, t0);
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 144);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = i2c2215fea931ca17(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 144);
		let t21: R<4>;
		let t22 = bits(&t10);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x1);
			let mut t25 = [0u32; 16];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
				let t28: u64 = t27 as u64;
				t25[j] = t28 as u32;
				t25[8 + j] = (t28 >> 32) as u32;
			}
			t21 = regs4(t25);
		} else {
			t21 = i4cd05dd80ba711de(l, lid0, t10, t20, x1);
		}
		t8 = bsl_w(t10, t21, t8);
	}
	res = t8;
	return res;
}

/// `layer_serves`.
pub(super) unsafe fn i716590d17d40a01a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = cle_r(x2, t5);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = words4(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = words2(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = words2(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16 = clt_r(t15, x2);
		let t17 = t16 & x3;
		t6 = t6 & t17;
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<2> = lo(t22);
		let t24 = splat(15u32);
		let t25 = t23 & t24;
		let t26 = ceq_r(t21, t25);
		x3 = bsl_r(t6, t26, x3);
		let t27 = t6 & live;
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29 = live & x3;
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t29, t30, res);
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32 = ceq_r(x2, t31);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36 = t32 & t35;
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40 = cne_r(t38, t39);
		let t41 = t36 & t40;
		let t42 = live & t41;
		let mut t43: R<2> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<2> = lo(x1);
			let t47 = splat(15u32);
			let t48 = t46 & t47;
			let t49: R<4>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = words4(t45);
				let t52 = words2(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t49 = regs4(t53);
			} else {
				t49 = i36d67f34075042e9(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = bsl_r(t42, t57, t43);
		}
		let t58 = live & t43;
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t58, t59, res);
			live = live & !t58;
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<2>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				t60 = if0d8b5b59f0be40f(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67 = clt_r(t66, x6);
				t65 = t65 & t67;
				if !any(&t65) { break; }
				let t68: R<4>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 16];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[8 + j] = (t73 >> 32) as u32;
					}
					t68 = regs4(t70);
				} else {
					t68 = ia40b53429d39a233(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79 = ceq_r(x9, t39);
				let t80 = splat(3u32);
				let t81 = ceq_r(x9, t80);
				let t82 = t79 | t81;
				let mut t83 = Z2;
				let t84 = t65 & t82;
				let t85 = t65 & !t82;
				{
					let t86 = cge_r(x8, x2);
					let t87: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t86[r])));
					t83 = bsl_r(t84, t87, t83);
				}
				{
					let t88 = ceq_r(x9, t0);
					let t89 = ceq_r(x8, x2);
					let t90 = t88 & t89;
					let t91: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t90[r])));
					t83 = bsl_r(t85, t91, t83);
				}
				x10 = tst_r(t83, t83);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94 = clt_r(t93, x2);
					let t95 = t94 & x10;
					t92 = t92 & t95;
					if !any(&t92) { break; }
					let t96: R<2>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = words4(x7);
						let mut t99 = [0u32; 8];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = regs2(t99);
					} else {
						let t102 = splat(x11);
						t96 = ifb0d6a70d95b3f3a(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<2> = lo(t103);
					let t105 = splat(15u32);
					let t106 = t104 & t105;
					let t107 = ceq_r(t96, t106);
					x10 = bsl_r(t92, t107, x10);
					let t108 = t92 & live;
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110 = t65 & x10;
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t110, t111, res);
					live = live & !t110;
				}
				let t112 = t65 & live;
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = t65 & live;
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t114, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ch_derived`.
pub(super) unsafe fn i716b424fdf467c2e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = ic456bd3858f50895(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = iccacc8b505a3d838(l, lid0, t0, a1, a0, x2);
		let t3 = t0 & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5 = i19d93625fe46e577(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = bsl_r(t3, t6, t4);
		}
		let t7 = t0 & t4;
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `fx_rounds_own`.
pub(super) unsafe fn i71722801c4105559(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i32782b651db07a7e(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = icc4d9245d95b658a(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i717269a01fee105b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i73fa7489af46464e(l, lid0, t0, x0b, x0i, x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x9, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x9, res);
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
		let t7 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t6, 288);
		let t8 = sx64(x3);
		let t9 = sx64(x4);
		let t10 = cat_w(lo(x2), Z2);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, t7, t10, t8, t9, x5, x8);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x6);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t13[j], 30u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = regs2(t14);
		} else {
			let t17: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(288))));
			let t18: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(288))));
			let t19 = cat_w(lo(t17), lo(t18));
			let t20 = splat64(x0b as usize as u64) + t19;
			let t21 = cat_w(lo(t20), hi(t20));
			t11 = i52a52a764aff6ca5(l, lid0, live, t21, x6, 30u32);
		}
		x10 = t11;
		let t22 = splat(4294967295u32);
		let t23 = ceq_r(x10, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			t24 = bsl_r(t25, t22, t24);
		}
		if any(&t26) {
			let t27 = idc628bba28151cda(l, lid0, t26, x0b, x0i, x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t24 = bsl_r(t26, t27, t24);
		}
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `ch_agg_rel`.
#[inline]
pub(super) unsafe fn i71750972badcb608(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (2147483648u32 | x0.wrapping_shl(8u32 as u32)) | 4u32.wrapping_mul(x1).wrapping_add(x2);
	return res;
}

/// `ch_step_arg`.
pub(super) unsafe fn i71c34491d04b3719(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i13051206617fb895(l, lid0, live, x0, x4);
	x7 = i01879d3765351561(l, lid0, live, x0, x4);
	let t0 = splat(1u32);
	let t1 = x5 + t0;
	let t2 = icfb3d2082cf714c9(l, lid0, live, x0, x2, x3, x6, x7);
	x8 = ceq_r(t1, t2);
	let t3 = live & x8;
	let mut t4: R<2> = x8;
	if any(&t3) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ib22974c45b223b2c(l, lid0, t3, t5, t6, x4, t7);
		let t9: R<4>;
		let t10 = bits(&t3);
		if t10.count_ones() <= 2 {
			let t11 = words4(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 27u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i655228825d41843c(l, lid0, t3, x1, 27u32);
		}
		let t16 = eq64(t8, t9);
		t4 = bsl_r(t3, t16, t4);
	}
	let mut t17 = Z4;
	let t18 = live & t4;
	let t19 = live & !t4;
	{
		let t20 = splat64(((-1i32) as i64) as u64);
		t17 = bsl_w(t18, t20, t17);
	}
	{
		let t21 = cat_w(lo(x5), Z2);
		t17 = bsl_w(t19, t21, t17);
	}
	res = ie1c1eedb49888e82(l, lid0, live, x0, x2, x3, x6, x7, t17);
	return res;
}

/// `clif_rows_col`.
pub(super) unsafe fn i71ceda5bf5278232(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i71d15240d8745ba2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `ch_before`.
pub(super) unsafe fn i71fc5231e12c376c(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `k0_index_one`.
pub(super) unsafe fn i721977ba6ac56a3d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = id5f3bfe3600ac355(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7 = t6 * x5;
		let t8: R<2> = lo(t7);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z2);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z2;
		let t12 = ife9d57c6dc79fc4e(l, lid0, t4, t10, t11, x1);
		let t13 = ceq_r(t12, t11);
		let t14 = t4 & t13;
		{
			live = live & !t14;
		}
		let t15 = t4 & live;
		let t16 = splat(1u32);
		let t17 = x5 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = t17 & t18;
		t4 = t4 & live;
	}
}

/// `probe_open`.
pub(super) unsafe fn i7226f928743f31d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 208));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 208);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 208);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(t28, t29);
	let t31 = t26 & t30;
	let t32 = t22 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36 = tst_r(t35, t35);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 208);
			let t40 = ceq_r(t39, t25);
			let t41 = t37 & t40;
			{
				live = live & !t41;
			}
			let t42 = t37 & live;
			if any(&t42) {
				let t43: R<2>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
						t45[j] = t47;
					}
					t43 = regs2(t45);
				} else {
					let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = icf0024cbfeca44f8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54 = clt_r(t43, t53);
				let mut t55 = Z4;
				let t56 = t42 & t54;
				let t57 = t42 & !t54;
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<2>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t62[j] = t64;
						}
						t60 = regs2(t62);
					} else {
						let t65: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t66: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = icf0024cbfeca44f8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71 = t70 * t60;
					let t72 = splat(648u32);
					let t73 = t72 + t71;
					let t74: R<2> = lo(t73);
					let t75 = t59 + cat_w(t74, Z2);
					let t76 = lda_u64(t75, t56);
					t55 = bsl_w(t56, t76, t55);
				}
				{
					let t77 = splat64(0u64);
					t55 = bsl_w(t57, t77, t55);
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79 = t42 & t78;
				{
					live = live & !t79;
				}
				let t80 = t42 & live;
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words2(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 208));
					let t86: R<4>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = words4(x3);
						let t89 = words2(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = regs4(t90);
					} else {
						t86 = ib9319917d47ffa77(l, lid0, t80, x3, x4);
					}
					let t94 = words2(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 208));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<4>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = regs4(t99);
					} else {
						let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = i67f0783701390ef3(l, lid0, t80, t107, 0u32);
					}
					let t108: R<2>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = words4(t97);
						let t111 = words2(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = regs2(t112);
					} else {
						t108 = i6d69a71eb8b38c81(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116 = t115 * t108;
					let t117: R<2> = lo(t116);
					let t118 = x3 + cat_w(t117, Z2);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words2(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 208));
					let t122 = words2(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 208));
					live = live & !t80;
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 208);
			let t125 = cne_r(t124, t25);
			let t126 = live & t125;
			let mut t127: R<2> = t125;
			if any(&t126) {
				let t128: R<2>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = words2(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = regs2(t131);
				} else {
					t128 = i8f440a4f0255d90c(l, lid0, t126, x0b, x0i, x1);
				}
				let t134 = !t128;
				t127 = bsl_r(t126, t134, t127);
			}
			let t135 = live & t127;
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 208);
				let t138 = words2(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 208));
				live = live & !t135;
			}
			if any(&live) {
				let t139 = i39accb3d71732151(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140 = live & t139;
				{
					live = live & !t140;
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 208);
					let t143 = ceq_r(t142, t25);
					let t144 = live & t143;
					{
						live = live & !t144;
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 208);
							let t148 = clt_r(x5, t147);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151 = clt_r(x5, t150);
							let t152 = t148 & t151;
							let t153 = t145 & t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<2> = lo(x5);
								let t158 = t156 + cat_w(t157, Z2);
								let t159 = lda_u8(t158, t153);
								let t160: R<2>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = words2(x5);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t162[j]);
										t163[j] = t165;
									}
									t160 = regs2(t163);
								} else {
									let t166: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t167: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = icf0024cbfeca44f8(l, lid0, t153, t170, x5);
								}
								let t171 = ceq_r(t159, t160);
								t154 = bsl_r(t153, t171, t154);
							}
							t145 = t145 & t154;
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = x5 - t145;
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 208);
								t174 = clt_r(x5, t176);
							}
							t173 = t173 & t174;
							if !any(&t173) { break; }
							let mut t177 = Z2;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 208);
								let t181 = splat(1u32);
								t178 = ceq_r(t180, t181);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185 = t178 & t184;
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188 = cne_r(t187, t16);
							let t189 = t185 & t188;
							let t190 = t173 & t189;
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<2>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 8];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
										t195[j] = t197;
									}
									t193 = regs2(t195);
								} else {
									let t198: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t199: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = icf0024cbfeca44f8(l, lid0, t190, t202, t25);
								}
								let t203: R<4>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = words4(t192);
									let t206 = words2(t193);
									let mut t207 = [0u32; 16];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[8 + j] = (t210 >> 32) as u32;
									}
									t203 = regs4(t207);
								} else {
									t203 = i36d67f34075042e9(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213 = t190 & t212;
								if any(&t213) {
									let t214: R<4>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 16];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[8 + j] = (t219 >> 32) as u32;
										}
										t214 = regs4(t216);
									} else {
										let t220: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
										let t221: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = i67f0783701390ef3(l, lid0, t213, t224, 0u32);
									}
									let t225 = i581794477f5ef7a3(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = bsl_r(t213, t227, x8_0);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = bsl_r(t213, t229, x8_4);
									let t230 = splat(5u32);
									let t231 = words2(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 208));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[2]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									vst1q_u32(t240xl.as_mut_ptr().add(4), t236[1]); vst1q_u32(t240xh.as_mut_ptr().add(4), t236[3]); vst1q_u32(t240yl.as_mut_ptr().add(4), t238[1]); vst1q_u32(t240yh.as_mut_ptr().add(4), t239[1]);
									for j in 0..8 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<2> = R([vld1q_u32(t240xl.as_ptr().add(0)), vld1q_u32(t240xl.as_ptr().add(4))]);
									let t242: R<2> = R([vld1q_u32(t240xh.as_ptr().add(0)), vld1q_u32(t240xh.as_ptr().add(4))]);
									let t243 = cat_w(t241, t242);
									let t244: R<2> = lo(t243);
									let t245 = words2(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 208));
									let t246 = words2(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 208));
									let t247 = words2(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 208));
									live = live & !t213;
								}
							}
							let t248: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t177[r])));
							if any(&t248) {
								x9 = 0u32;
								let t249: R<2>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 8];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = regs2(t251);
								} else {
									t249 = if0d8b5b59f0be40f(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257 = clt_r(t256, x10);
									t255 = t255 & t257;
									if !any(&t255) { break; }
									let mut t258 = Z2;
									let t259: R<4>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 16];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[8 + j] = (t265 >> 32) as u32;
										}
										t259 = regs4(t261);
									} else {
										t259 = ia40b53429d39a233(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<2>;
									if ((x6) == (0u32)) {
										let t272 = ceq_r(x13, t16);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 208);
										let t275 = cge_r(x12, t274);
										let t276 = t272 & t275;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t276[r])));
									} else {
										let t277 = ceq_r(x13, t25);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 208);
										let t280 = ceq_r(x12, t279);
										let t281 = t277 & t280;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t281[r])));
									}
									x14 = tst_r(t271, t271);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 208);
										let t285 = splat(x15);
										let t286 = clt_r(t285, t284);
										let t287 = t286 & x14;
										t282 = t282 & t287;
										if !any(&t282) { break; }
										let t288: R<2>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = words4(x11);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t290[8 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = regs2(t291);
										} else {
											let t294 = splat(x15);
											t288 = ifb0d6a70d95b3f3a(l, lid0, t282, x11, t294);
										}
										let t295: R<2>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 8];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x15);
												t297[j] = t299;
											}
											t295 = regs2(t297);
										} else {
											let t300: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t301: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = icf0024cbfeca44f8(l, lid0, t282, t304, t305);
										}
										let t306 = ceq_r(t288, t295);
										x14 = bsl_r(t282, t306, x14);
										let t307 = t282 & live;
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309 = !x14;
									let t310 = t255 & t309;
									if any(&t310) {
										t258 = t258 | t310;
									}
									let t311: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t255[r], live[r]), t258[r])));
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words2(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 208));
											let t314: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t315: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											i861a343857d6449d(l, lid0, t311, t318, x11);
											live = live & !t311;
										}
										let t319: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t311[r], live[r]), t258[r])));
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 208);
												let t323 = splat(x17);
												let t324 = clt_r(t323, t322);
												t320 = t320 & t324;
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<4>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 16];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[8 + j] = (t332 >> 32) as u32;
													}
													t327 = regs4(t329);
												} else {
													let t333: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
													let t334: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = i67f0783701390ef3(l, lid0, t320, t337, x17);
												}
												let t338: R<4>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = words4(t326);
													let t341 = words4(x16);
													let t342 = words4(t327);
													let mut t343 = [0u32; 16];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t340[8 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[8 + j] as u64) << 32 | t341[j] as u64, (t342[8 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[8 + j] = (t346 >> 32) as u32;
													}
													t338 = regs4(t343);
												} else {
													t338 = icc0936314fd6ce59(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = bsl_w(t320, t338, x16);
												let t347 = t320 & live;
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<4>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = words4(t350);
												let t354 = words4(x16);
												let mut t355 = [0u32; 16];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t353[8 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[8 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[8 + j] = (t358 >> 32) as u32;
												}
												t351 = regs4(t355);
											} else {
												t351 = i121ee0d20bc50bf1(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words2(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 208));
											let t361 = splat(x9);
											let t362 = words2(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 208));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<2> = lo(t363);
											let t365 = words2(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 208));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 208);
											let t368: R<2> = lo(x18);
											let t369 = t367 + t368;
											let t370 = words2(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 208));
											live = live & !t319;
										}
									}
									let t371 = t255 & live;
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = t255 & live;
								}
							}
							let t373 = t173 & live;
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = t173 & live;
						}
						if any(&live) {
							let t375 = ceq_r(x5, t25);
							let t376 = live & t375;
							{
								live = live & !t376;
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380 = clt_r(x19, x20);
									t379 = t379 & t380;
									if !any(&t379) { break; }
									let t381 = x19 + x20;
									x21 = R(core::array::from_fn(|r| vshlq_u32(t381[r], vdupq_n_s32(-1))));
									let t382: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t383: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = ifc126db09d5a6d0f(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t387[r]), vreinterpretq_s32_u32(t388[r]))));
									let t390 = t379 & t389;
									{
										let t391 = splat(1u32);
										let t392 = x21 + t391;
										x19 = bsl_r(t390, t392, x19);
									}
									let t393 = t379 & !t389;
									{
										x20 = bsl_r(t393, x21, x20);
									}
								}
								let t394 = words2(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 208));
								let t395 = words2(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 208));
								let t396 = words2(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 208));
							}
						}
					}
				}
			}
		}
	}
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

