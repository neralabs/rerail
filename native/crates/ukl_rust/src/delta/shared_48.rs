//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
pub(super) unsafe fn ie3a886d633a5affa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			let t16 = idbad85b94f552b25(l, lid0, live, x11, x14, x15, x24, x17, x18);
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
						let t25 = i0f99a241c32b1ddb(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = regs2(t23);
				} else {
					t21 = i0f99a241c32b1ddb(l, lid0, t19, x11, x14, x15, x24, x17);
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
			x26 = ieb71a1a50c1dcd57(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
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
						x63 = ied73b2e6e9bb6539(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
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
									let t428 = ied187649d4a26a23(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = regs2(t426);
							} else {
								t424 = ied187649d4a26a23(l, lid0, t422, x11, x14, x15, x62, x17);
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
							x67 = ied73b2e6e9bb6539(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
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
										let t468 = ied187649d4a26a23(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = regs2(t466);
								} else {
									t464 = ied187649d4a26a23(l, lid0, t462, x11, x14, x15, x66, x17);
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
							let t519 = idbad85b94f552b25(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = regs2(t517);
					} else {
						t515 = idbad85b94f552b25(l, lid0, t512, x11, x14, x15, x68, x17, x18);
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
								let t528 = i0f99a241c32b1ddb(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = regs2(t526);
						} else {
							t524 = i0f99a241c32b1ddb(l, lid0, t522, x11, x14, x15, x68, x17);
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
					x70 = ieb71a1a50c1dcd57(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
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
						x75 = ieb71a1a50c1dcd57(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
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
								let t615 = idbad85b94f552b25(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = regs2(t613);
						} else {
							t611 = idbad85b94f552b25(l, lid0, t592, x11, x14, x15, x73, x17, x18);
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
									let t624 = i0f99a241c32b1ddb(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = regs2(t622);
							} else {
								t620 = i0f99a241c32b1ddb(l, lid0, t618, x11, x14, x15, x73, x17);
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
									let t633 = iadb23ecc10778e79(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = regs2(t631);
							} else {
								t629 = iadb23ecc10778e79(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635 = ceq_r(t629, t634);
							let t636 = t628 & t635;
							if any(&t636) {
								let t637 = i5276d3b985cbd288(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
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
							x80 = ieb71a1a50c1dcd57(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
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
										let t732 = iadb23ecc10778e79(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = regs2(t730);
								} else {
									t728 = iadb23ecc10778e79(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734 = ceq_r(t728, t733);
								let mut t735 = Z2;
								let t736 = t727 & t734;
								let t737 = t727 & !t734;
								if any(&t736) {
									let t738 = i5276d3b985cbd288(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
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
											let t790 = idbad85b94f552b25(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = regs2(t788);
									} else {
										t786 = idbad85b94f552b25(l, lid0, t785, x11, x14, x15, x78, x17, x18);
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
												let t799 = i0f99a241c32b1ddb(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = regs2(t797);
										} else {
											t795 = i0f99a241c32b1ddb(l, lid0, t793, x11, x14, x15, x78, x17);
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

/// `enc_dict`.
pub(super) unsafe fn ie4020125c3df1afa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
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
	let t0 = i1c37e5db077bc1a4(l, lid0, live, a0, a1);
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
	x3 = i5dff316fc1db7073(l, lid0, live, x1.wrapping_sub(1u32) as u64);
	x4 = ic5274842bcb4f6c2(l, lid0, live, a0 as u64, x3);
	x5 = ic5274842bcb4f6c2(l, lid0, live, x1 as u64, a3);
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

/// `probe_cmp`.
pub(super) unsafe fn ie41b81d4449c6e5e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = ic01afdb743c16e98(l, lid0, t0, x1, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `wv_grp`.
pub(super) unsafe fn ie425f0496a5808a2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: &mut R<2>, x5: &mut R<4>, x6: &mut R<2>, x7: &mut R<4>, x8: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x4) = t0;
	let t1 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x6) = t1;
	let t2 = splat(if 0i32 != 0 { 1 } else { 0 });
	(*x8) = t2;
	let t3 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t4 = splat(4u32);
	let t5 = x2 + t4;
	let t6 = splat(8u32);
	let t7 = t6 * t5;
	let t8 = t3 + t7;
	let t9 = ix_on(live, t8);
	let t10 = ld_u64(x0 as *const u8, t9, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0] = bsl_w(live, t10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0]);
	let t11 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t12 = splat(7u32);
	let t13 = x2 + t12;
	let t14 = t6 * t13;
	let t15 = t11 + t14;
	let t16 = ix_on(live, t15);
	let t17 = ld_u64(x0 as *const u8, t16, 1);
	(*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0] = bsl_w(live, t17, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0]);
	if ((x3) == (6u32)) {
		res = Z2;
		return res;
	}
	let t18 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t19 = Z2;
	let t20 = x2 + t19;
	let t21 = t6 * t20;
	let t22 = t18 + t21;
	let t23 = ix_on(live, t22);
	let t24 = ld_u64(x0 as *const u8, t23, 1);
	let t25 = t24 & splat64(2i64 as u64);
	x9 = ne64(t25, splat64(0i64 as u64));
	let t26 = i5b5f1786a106057f(l, lid0, live, x0, x1);
	let t27 = x2 + t6;
	let t28 = t6 * t27;
	let t29 = t26 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	x10 = lo(t31);
	let t32 = splat(1u32);
	let t33 = ceq_r(x10, t32);
	let t34 = live & t33;
	{
		let t35: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
		(*x4) = bsl_r(t34, t35, *x4);
	}
	let t36 = live & !t33;
	{
		let t37 = splat(2u32);
		let t38 = ceq_r(x10, t37);
		let t39 = t36 & t38;
		{
			let t40 = splat(if 1i32 != 0 { 1 } else { 0 });
			(*x8) = bsl_r(t39, t40, *x8);
		}
		let t41 = t36 & !t38;
		{
			let t42 = eq64((*(core::ptr::addr_of_mut!(*x5) as *mut [R<4>; 1]))[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<4>; 1]))[0]);
			let t43 = x9 & t42;
			let t44 = !t43;
			let t45 = t41 & t44;
			{
				let t46: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x9[r])));
				(*x4) = bsl_r(t45, t46, *x4);
				let t47 = splat(if 1i32 != 0 { 1 } else { 0 });
				(*x6) = bsl_r(t45, t47, *x6);
			}
		}
	}
	let mut t48 = Z2;
	let t49 = live & (*x4);
	let t50 = live & !(*x4);
	{
		t48 = bsl_r(t49, t32, t48);
	}
	{
		t48 = bsl_r(t50, t19, t48);
	}
	let mut t51 = Z2;
	let t52 = live & (*x6);
	let t53 = live & !(*x6);
	{
		t51 = bsl_r(t52, t32, t51);
	}
	{
		t51 = bsl_r(t53, t19, t51);
	}
	res = t48 + t51;
	return res;
}

/// `wv_of_run`.
pub(super) unsafe fn ie450819d16dccec9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: bool = false;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	x5 = i5360d3009e6c665d(l, lid0, live, x0, x2);
	x6 = ica7b5402928196f2(l, lid0, live, x0, x2);
	let mut t0: bool = x4 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() != x4;
	}
	if t0 {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) != ((x1.wrapping_add(332usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = x3 == 6u32;
	if t1 {
		let t2 = i420c93bbfaf20d9b(l, lid0, live, x0, x2);
		t1 = !t2;
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	let mut t3: bool = x3 == 1u32;
	if !t3 {
		t3 = x3 == 6u32;
	}
	x7 = t3;
	let t4: i32;
	if (((x0.wrapping_add((((x5).wrapping_add(20u32)) as u64) as usize) as *const u32).read_unaligned()) == (7u32)) {
		t4 = (x3 == 5u32) as i32;
	} else {
		t4 = ((((x0.wrapping_add((x5.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned() == 4294967295u32) as i32) == (x7 as i32)) as i32;
	}
	x8 = t4 != 0;
	let mut t5: bool = x6 == 0u32;
	if !t5 {
		t5 = x8;
	}
	res = t5;
	return res;
}

/// `ix_place`.
pub(super) unsafe fn ie456531a7032b847(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z2; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = x4 * t0;
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: R<2> = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	x7 = t2 * x6;
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: R<2> = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x8 = t4 * x4;
	let t5 = splat(4u32);
	let t6 = t5 * x5;
	let t7 = x2 + t6;
	let t8: R<2> = lo(t7);
	let t9 = x1 + cat_w(t8, Z2);
	x9 = lda_u32(t9, live);
	let t10 = x5 - x8;
	x10 = x7 + t10;
	let t11 = x3 - x7;
	let t12 = clt_r(t11, x6);
	let mut t13 = Z2;
	let t14 = live & t12;
	let t15 = live & !t12;
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = x7 + x6;
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18 = clt_r(x12, x11);
		t17 = t17 & t18;
		if !any(&t17) { break; }
		let mut t19 = Z2;
		let t20 = ceq_r(x12, x8);
		let t21 = t17 & t20;
		if any(&t21) {
			t19 = t19 | t21;
		}
		let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r])));
		if any(&t22) {
			x13 = x12;
			let t23 = x11 - x12;
			let t24 = clt_r(t23, x4);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = x12 + x4;
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30 = clt_r(x13, x14);
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let t31 = x13 + x14;
				x15 = R(core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1))));
				let t32 = t5 * x15;
				let t33 = x2 + t32;
				let t34: R<2> = lo(t33);
				let t35 = x1 + cat_w(t34, Z2);
				let t36 = lda_u32(t35, t29);
				let t37 = i631c25e0e9f17611(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = t29 & t37;
				{
					let t39 = splat(1u32);
					let t40 = x15 + t39;
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = t29 & !t37;
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = x13 - x12;
			let t43 = x10 + t42;
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = t17 & live;
		let t45 = x12 + x4;
		x12 = bsl_r(t44, t45, x12);
	}
	res = x10;
	return res;
}

/// `wave_map_scan_items_n`.
#[inline]
pub(super) unsafe fn ie458b994a8d47fab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_head_groups_items_n`.
#[inline]
pub(super) unsafe fn ie461a5a3c3f19657(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn ie4787f40faf932a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `src_get`.
pub(super) unsafe fn ie4a0f46a45b6f16d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 48);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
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
		let t16 = ic1fca8baeddcb2ef(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 48);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 48);
			let t24 = ib22974c45b223b2c(l, lid0, t18, t21, t23, x3, x2);
			t17 = bsl_w(t18, t24, t17);
		}
		if any(&t19) {
			let t25 = id32b86ce211559fa(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t25, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `sk_share`.
#[inline]
pub(super) unsafe fn ie4a2ab6ed93f6271(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) > (40u32)) {
		t0 = 0u64;
	} else {
		t0 = 1u64.wrapping_shl((40u32.wrapping_sub(x0) as u64) as u32);
	}
	res = t0;
	return res;
}

/// `merge_seal_inner`.
pub(super) unsafe fn ie4f8702828b0f22a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 0i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i54bfba3838f86ed2(l, lid0, live, t11.as_ptr(), x13);
		}
		ie694459689eb8cf9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn ie4f9c64b44fae902(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ukl_atomic_exchange`.
pub(super) unsafe fn ie4fc8ca953bb18c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `delta_work_reset`.
#[inline]
pub(super) unsafe fn ie526d3dee86cc62b(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = id5db5c6602de181a(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `k0_walk`.
pub(super) unsafe fn ie5754769cd9ba679(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 12];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i569a3f4a0b351370(l, lid0, live, &mut (*x0), x2);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = i7dc01fc12c0c341b(l, lid0, t1, &mut (*x0), x1b, x1i, x2, &mut (*x3));
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x2);
		let t4 = splat(21u32);
		let t5 = cne_r(t3, t4);
		let t6 = live & t5;
		if any(&t6) {
			let mut t7 = t6;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t7, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t8 = splat(4u32);
				res = bsl_r(t7, t8, res);
				live = live & !t7;
				t7 = t7 & live;
				if any(&t7) {
					let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t7 = t7 & t9;
				}
				if !any(&t7) { break; }
			}
		}
		if any(&live) {
			let t10 = splat(4294967295u32);
			x5 = t10;
			let t11 = Z2;
			x6 = t11;
			x7 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x2);
			let mut t12 = live;
			loop {
				let t13 = cne_r(x7, t10);
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = i79663a4cc72b7b73(l, lid0, t12, &mut (*x0), x7);
				let t15 = splat(26u32);
				let t16 = ceq_r(t14, t15);
				let t17 = t12 & t16;
				{
					let t18 = ceq_r(x6, t11);
					let mut t19 = Z2;
					let t20 = t17 & t18;
					let t21 = t17 & !t18;
					{
						t19 = bsl_r(t20, x7, t19);
					}
					{
						t19 = bsl_r(t21, x5, t19);
					}
					x5 = bsl_r(t17, t19, x5);
					let t22 = x6;
					x6 = x6 - t17;
				}
				let t23 = t12 & live;
				x7 = i9c7fe64791786153(l, lid0, t23, &mut (*x0), x2, x7);
			}
			let t24 = splat(1u32);
			let t25 = cne_r(x6, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t27, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t28 = splat(5u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				let t30 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 29u32);
				let t31 = cne_r(t30, t10);
				let t32 = live & t31;
				if any(&t32) {
					let mut t33 = t32;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t33, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t34 = splat(6u32);
						res = bsl_r(t33, t34, res);
						live = live & !t33;
						t33 = t33 & live;
						if any(&t33) {
							let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t33 = t33 & t35;
						}
						if !any(&t33) { break; }
					}
				}
				if any(&live) {
					let t36 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x2, 28u32);
					let t37 = cne_r(t36, t10);
					let t38 = live & t37;
					if any(&t38) {
						let mut t39 = t38;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t39, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t40 = splat(7u32);
							res = bsl_r(t39, t40, res);
							live = live & !t39;
							t39 = t39 & live;
							if any(&t39) {
								let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t39 = t39 & t41;
							}
							if !any(&t39) { break; }
						}
					}
					if any(&live) {
						let mut t42 = live;
						loop {
							x9 = i84d31ea10e7221d1(l, lid0, t42, &mut (*x0), x5, &mut x8, &mut (*x3));
							let t43 = cne_r(x9, t10);
							let t44 = t42 & t43;
							{
								res = bsl_r(t44, x9, res);
								live = live & !t44;
							}
							t42 = t42 & live;
							if any(&t42) {
								let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t42 = t42 & t45;
							}
							if !any(&t42) { break; }
						}
						if any(&live) {
							let t46 = cat_w(lo(x2), Z2);
							let t47 = splat64(0i64 as u64);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 0u32, (*x0)[22], t46, x8, t47, t47, t47);
							x10 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 30u32);
							let t48 = cne_r(x10, t10);
							let t49 = live & t48;
							if any(&t49) {
								let mut t50 = t49;
								loop {
									let t51 = splat((-1i32) as u32);
									let t52 = splat((-1i32) as u32);
									x11 = i8e88928ebc58f560(l, lid0, t50, &mut (*x0), x1b, x1i, x2, t51, t52, x10, &mut (*x3));
									let t53 = cne_r(x11, t10);
									let t54 = t50 & t53;
									{
										res = bsl_r(t54, x11, res);
										live = live & !t54;
									}
									t50 = t50 & live;
									if any(&t50) {
										let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t50 = t50 & t55;
									}
									if !any(&t50) { break; }
								}
							}
							if any(&live) {
								x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x2, 27u32);
								let t56 = ceq_r(x12, t10);
								let t57 = live & t56;
								{
									res = bsl_r(t57, t10, res);
									live = live & !t57;
								}
								if any(&live) {
									let t58 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x12);
									let t59 = splat(23u32);
									let t60 = cne_r(t58, t59);
									let t61 = live & t60;
									if any(&t61) {
										let mut t62 = t61;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t62, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
											let t63 = splat(8u32);
											res = bsl_r(t62, t63, res);
											live = live & !t62;
											t62 = t62 & live;
											if any(&t62) {
												let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t62 = t62 & t64;
											}
											if !any(&t62) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										x14 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x12);
										let mut t65 = live;
										loop {
											let t66 = cne_r(x14, t10);
											t65 = t65 & t66;
											if !any(&t65) { break; }
											let mut t67 = Z2;
											let t68 = i316d2a12fcf9c57d(l, lid0, t65, &mut (*x0), x14);
											let t69 = !t68;
											let t70 = t65 & t69;
											if any(&t70) {
												t67 = t67 | t70;
											}
											let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t67[r])));
											if any(&t71) {
												let mut t72 = t71;
												loop {
													let t73 = splat((-1i32) as u32);
													x16 = i75803de1237530d7(l, lid0, t72, &mut (*x0), x1b, x1i, x2, x13, t73, x14, &mut x15, &mut (*x3));
													let t74 = cne_r(x16, t10);
													let t75 = t72 & t74;
													{
														res = bsl_r(t75, x16, res);
														live = live & !t75;
													}
													t72 = t72 & live;
													if any(&t72) {
														let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t72 = t72 & t76;
													}
													if !any(&t72) { break; }
												}
												let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t67[r])));
												if any(&t77) {
													let t78 = cne_r(x15, t10);
													let t79 = t77 & t78;
													if any(&t79) {
														let mut t80 = t79;
														loop {
															x17 = ife46589ee2e49917(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x13, x15, &mut (*x3));
															let t81 = cne_r(x17, t10);
															let t82 = t80 & t81;
															{
																res = bsl_r(t82, x17, res);
																live = live & !t82;
															}
															t80 = t80 & live;
															if any(&t80) {
																let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t80 = t80 & t83;
															}
															if !any(&t80) { break; }
														}
													}
													let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t67[r])));
													if any(&t84) {
														let t85 = x13;
														x13 = x13 - t84;
													}
												}
											}
											let t86 = t65 & live;
											let t87 = i9c7fe64791786153(l, lid0, t86, &mut (*x0), x12, x14);
											x14 = bsl_r(t86, t87, x14);
											t65 = t65 & live;
										}
										if any(&live) {
											res = bsl_r(live, t10, res);
											live = live & !live;
										}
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

/// `ukl_tg_agree`.
pub(super) unsafe fn ie582e0d07ffefe09(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x0)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i07563fa947a53de0(l, lid0, live);
	res = x3;
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn ie5be04454fa57d12(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i475c2383d8ba51d9(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = i267111b96051d50f(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

/// `po_cost`.
pub(super) unsafe fn ie5ca3500dbe54e61(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = ifa48334e9f5ddb03(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
	res = i439aef31cc1a78b9(l, lid0, live, t4, t6);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ie6024811b42918d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			ied0335fec0661bcb(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `ch_insert_patterns`.
pub(super) unsafe fn ie66c207c94c5a2dd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: bool = false;
	let mut x11: u32 = 0;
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
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x26, mut x27, mut x28] = [Z2; 3];
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(516usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	't0: loop {
		if !(x6 < x1) { break; }
		't1: {
			x7 = 2560u32.wrapping_add(24u32.wrapping_mul(x6));
			x8 = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned();
			x9 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			if (((x0.wrapping_add((((x7).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
				break 't1;
			}
			x10 = i66ef5801d7cb51ee(l, lid0, live, x0, x1, x4, x6);
			x11 = idf71b49ab0a8f5b6(l, lid0, live, x0, x4, x6);
			x12 = 0u32;
			't2: loop {
				if !(x12 < x9) { break; }
				't3: {
					x13 = (x0.wrapping_add((x4.wrapping_add(4u32.wrapping_mul(x8.wrapping_add(x12))) as u64) as usize) as *const u32).read_unaligned();
					x14 = (x0.wrapping_add((x13.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
					x15 = x13.wrapping_add(48u32);
					let mut t4: bool = x10;
					if t4 {
						let t5 = i47a982b4e5b37bfd(l, lid0, live, x0, x13);
						t4 = t5 == 3u32;
					}
					if t4 {
						break 't3;
					}
					i8684f30f71831910(l, lid0, live, x0, x1, x4, x11, x13);
					i9d3cf762b0b59a8f(l, lid0, live, x0, x13);
					x16 = 0u32;
					't6: loop {
						if !(x16 < x14) { break; }
						x17 = (x0.wrapping_add((x15 as u64) as usize) as *const u32).read_unaligned();
						x18 = (x0.wrapping_add((x15.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
						x19 = (x0.wrapping_add((x15.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x20 = (x0.wrapping_add((x15.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
						x21 = (x0.wrapping_add((x15.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						let mut t7: bool = x17 == 2u32;
						if t7 {
							t7 = (x20 & 33423360u32) != 0u32;
						}
						if t7 {
							x22 = (x0.wrapping_add((x15.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
							x23 = ib9586f6cc7133904(l, lid0, live, x0, x15);
							x24 = 0u32;
							't8: loop {
								if !(x24 < 8u32) { break; }
								if (((((x20).wrapping_shr(((17u32).wrapping_add(x24)) as u32)) & (1u32))) != (0u32)) {
									let t9 = ic0f7c4606b1d1be4(l, lid0, live, x0, x23, x22, 1u32);
									x25 = (x0.wrapping_add((x23.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned() & (!t9);
									let mut t10: bool = x25 != 0u32;
									if t10 {
										let t11: u32 = (x0.wrapping_add((x23.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | x25.wrapping_shl(16u32 as u32);
										t10 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, (x0.wrapping_add((x23.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned(), t11);
									}
									if t10 {
										let t12 = x5;
										x5 = x5.wrapping_add(1u32);
									}
								}
								if (((((x20) & (33423360u32))).wrapping_shr((((17u32).wrapping_add(x24)).wrapping_add(1u32)) as u32)) == (0u32)) {
									break 't8;
								}
								x23 = ib9586f6cc7133904(l, lid0, live, x0, x23);
								let t13 = x24;
								x24 = x24.wrapping_add(1u32);
							}
						}
						let t14 = splat64(x0 as usize as u64);
						let t15 = splat(x15);
						let t16 = i60edf7a29f8d7168(l, lid0, live, t14, t15, &mut x26, &mut x27, &mut x28);
						let t17: u32;
						if t16 {
							let t18 = splat(1u32);
							let t19 = x28 + t18;
							let t20 = (bits(&live).trailing_zeros() as usize).min(7);
							let t21 = words2(t19);
							t17 = { let j = t20; t21[j] };
						} else {
							t17 = 0u32;
						}
						x29 = t17;
						let mut t22: bool = x17 != 5u32;
						if t22 {
							t22 = x17 != 7u32;
						}
						let mut t23: bool = t22;
						if t23 {
							t23 = x17 != 9u32;
						}
						let mut t24: bool = t23;
						if t24 {
							t24 = (x20 & 255u32) == 255u32;
						}
						let mut t25: bool = t24;
						if t25 {
							let mut t26: bool = x21 != 0u32;
							if !t26 {
								t26 = x29 != 0u32;
							}
							t25 = t26;
						}
						let mut t27: bool = t25;
						if t27 {
							t27 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x18, (x19 | x29.wrapping_shl(8u32 as u32)) | x21.wrapping_shl(16u32 as u32));
						}
						if t27 {
							let t28 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x30 = 0u32;
						x31 = 0u32;
						loop {
							if !(x31 < x19) { break; }
							x32 = (x0.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x31)))) as u64) as usize) as *const u32).read_unaligned();
							let mut t29: bool = x32 == 1u32;
							if !t29 {
								t29 = x32 == 4u32;
							}
							let mut t30: bool = t29;
							if !t30 {
								t30 = x32 == 5u32;
							}
							if t30 {
								x30 = x30 | 1u32.wrapping_shl(x31 as u32);
							}
							let t31 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let mut t32: bool = x17 == 1u32;
						if t32 {
							t32 = (x20.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
						}
						let mut t33: bool = t32;
						if t33 {
							t33 = (x20 & 255u32) == 255u32;
						}
						let mut t34: bool = t33;
						if t34 {
							t34 = x30 != 0u32;
						}
						let mut t35: bool = t34;
						if t35 {
							t35 = ia5b9de273040220f(l, lid0, live, x0, x2, x3, x18, x19 | x30.wrapping_shl(16u32 as u32));
						}
						if t35 {
							let t36 = x5;
							x5 = x5.wrapping_add(1u32);
						}
						x15 = x15.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x19))));
						let t37 = x16;
						x16 = x16.wrapping_add(1u32);
					}
				}
				let t38 = x12;
				x12 = x12.wrapping_add(1u32);
			}
		}
		let t39 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `phase_seal`.
pub(super) unsafe fn ie694459689eb8cf9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i120d37b0b793a85f(l, lid0, live, x0, x2);
		x5 = id0f7700759e2e227(l, lid0, live, t0.as_ptr());
		let t1 = ieae8c45a690e4b58(l, lid0, live, x2);
		x6 = iab27b13fd62717fc(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = i9d514009506246fc(l, lid0, live, x2);
		let t3 = iab27b13fd62717fc(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = if760e5411abc21d8(l, lid0, live, a2, a1);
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
	let t6 = i09079509f58307b1(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = i068e497978ae1f36(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = ib982d6185cf64269(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

