//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
pub(super) unsafe fn i5d719ceee5679e03(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x30, mut x34, mut x36, mut x37, mut x38, mut x40, mut x43, mut x45, mut x46] = [Z2; 13];
	let [mut x22, mut x29, mut x31] = [Z4; 3];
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
		x19 = ib088d4c63183690b(l, lid0, live, x15);
		let t11 = Z2;
		x20 = t11;
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ie46da7e646d47f21(l, lid0, live, arg1, t12, 5u32, x18);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t14 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t15 = splat(4294967295u32);
			let t16 = cne_r(t14, t15);
			let t17 = live & t16;
			let mut t18: R<2> = t16;
			if any(&t17) {
				let t19: R<2>;
				let t20 = bits(&t17);
				if t20.count_ones() <= 2 {
					let mut t21 = [0u32; 8];
					let mut t22 = t20;
					while t22 != 0 {
						let j = t22.trailing_zeros() as usize;
						t22 &= t22 - 1;
						let t23 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t21[j] = vgetq_lane_u32::<0>(t23[0]);
					}
					t19 = regs2(t21);
				} else {
					t19 = i6d7f3d010618cda8(l, lid0, t17, x11, x14, x15, x23, x17);
				}
				t18 = bsl_r(t17, t19, t18);
			}
			let t24 = live & t18;
			{
				let t25 = x20;
				x20 = x20 - t24;
			}
			let t26 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t28 = id97af64fc56f8a79(l, lid0, live, t27);
		x24 = splat(t28);
		let t29 = cgt_r(x20, t11);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = x24 + x20;
			let t33 = splat(16u32);
			let t34 = t33 * t32;
			let t35 = splat(448u32);
			let t36 = t35 + t34;
			let t37 = cat_w(lo(t36), Z2);
			let t38 = i232d6db3e563b71e(l, lid0, t30, arg5, 14u32, t37);
			let t39 = !t38;
			t31 = bsl_r(t30, t39, t31);
		}
		let t40 = live & t31;
		{
			live = live & !t40;
		}
		if any(&live) {
			x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t41: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t41 {
				t41 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t41 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t42 = Z2;
					let t43 = icc4d9245d95b658a(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t43) {
						t42 = t42 | live;
					}
					let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(live[r], live[r]), t42[r])));
					if any(&t44) {
						let t45 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = bsl_r(t44, t45, x27);
						let t46: R<4>;
						let t47 = bits(&t44);
						if t47.count_ones() <= 2 {
							let mut t48 = [0u32; 16];
							let mut t49 = t47;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t51 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t50);
								let t52: u64 = t51 as usize as u64;
								t48[j] = t52 as u32;
								t48[8 + j] = (t52 >> 32) as u32;
							}
							t46 = regs4(t48);
						} else {
							let t53: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t54 = if760e5411abc21d8(l, lid0, t44, arg0, t53);
							t46 = splat64(t54 as usize as u64);
						}
						x29 = t46;
						let t55 = addrs_w(x29, t44);
						let t56: R<2>;
						let t57 = bits(&t44);
						if t57.count_ones() <= 2 {
							let t58 = words4(x29);
							let mut t59 = [0u32; 8];
							let mut t60 = t57;
							while t60 != 0 {
								let j = t60.trailing_zeros() as usize;
								t60 &= t60 - 1;
								let t61 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8);
								t59[j] = if t61 { u32::MAX } else { 0 };
							}
							t56 = regs2(t59);
						} else {
							t56 = idf1bf0d3e4699a50(l, lid0, t44, x29);
						}
						let t62 = t44 & t56;
						{
							let t63 = x29 + splat64(332u64);
							let t64: [usize; 8] = core::array::from_fn(|j| t55[j].wrapping_add(332u64 as u64 as usize));
							let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
							let t66 = x26 + t65;
							x26 = bsl_r(t62, t66, x26);
						}
					}
					let t67 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				let t68 = live & x27;
				if any(&t68) {
					x30 = splat(16u32);
					let mut t69 = t68;
					loop {
						let t70 = bits(&t69);
						if t70.count_ones() <= 2 {
							let mut t71 = t70;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = words2(x26);
								let mut x26_j: u32 = t72[j];
								let t73 = words2(x30);
								let mut x30_j: u32 = t73[j];
								loop {
									if !(x30_j < 2u32.wrapping_mul(x26_j)) { break; }
									x30_j = x30_j.wrapping_mul(2u32);
								}
								let mut t74 = words2(x30);
								t74[j] = x30_j as u32;
								x30 = regs2(t74);
							}
							break;
						}
						let t75 = splat(2u32);
						let t76 = t75 * x26;
						let t77 = clt_r(x30, t76);
						t69 = t69 & t77;
						if !any(&t69) { break; }
						let t78 = x30 * t75;
						x30 = bsl_r(t69, t78, x30);
					}
					let t79 = splat(4u32);
					let t80 = t79 * x30;
					let t81 = splat(320u32);
					let t82 = t81 + t80;
					let t83 = cat_w(lo(t82), Z2);
					let t84 = i232d6db3e563b71e(l, lid0, t68, arg5, 15u32, t83);
					let t85 = !t84;
					let t86 = t68 & t85;
					{
						live = live & !t86;
					}
					let t87 = t68 & live;
					if any(&t87) {
						let t88: R<4>;
						let t89 = bits(&t87);
						if t89.count_ones() <= 2 {
							let mut t90 = [0u32; 16];
							let mut t91 = t89;
							while t91 != 0 {
								let j = t91.trailing_zeros() as usize;
								t91 &= t91 - 1;
								let t92 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								let t93: u64 = t92 as usize as u64;
								t90[j] = t93 as u32;
								t90[8 + j] = (t93 >> 32) as u32;
							}
							t88 = regs4(t90);
						} else {
							let t94 = if760e5411abc21d8(l, lid0, t87, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							t88 = splat64(t94 as usize as u64);
						}
						x31 = t88;
						let t95 = addrs_w(x31, t87);
						x32 = 0u32;
						let mut t96 = t87;
						loop {
							let t97 = splat(x32);
							let t98 = clt_r(t97, x30);
							t96 = t96 & t98;
							if !any(&t96) { break; }
							let t99 = x31 + splat64(320u32.wrapping_add(4u32.wrapping_mul(x32)) as u64);
							let t100: [usize; 8] = core::array::from_fn(|j| t95[j].wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x32)) as u64) as u64 as usize));
							sta_u32(t99, t96, t11);
							let t101 = t96 & live;
							let t102 = x32;
							x32 = x32.wrapping_add(1u32);
						}
						let t103 = bits(&t87);
						if t103 != 0 {
						    let j = 31 - t103.leading_zeros() as usize;
						    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(words2(x30)[j]);
						}
					}
				}
			}
			if any(&live) {
				x33 = 0u32;
				let mut t104 = live;
				loop {
					let t105 = splat(if x33 < 8u32 { u32::MAX } else { 0 });
					t104 = t104 & t105;
					if !any(&t104) { break; }
					let mut t106 = Z2;
					x34 = t11;
					x35 = 0u32;
					loop {
						if !(x35 < x19) { break; }
						x36 = i99c4a43fd5166c88(l, lid0, t104, arg0, x11, x12, x13, x14, t13.as_ptr(), x15, x16, x35, x17, x18);
						let t107 = splat(4294967295u32);
						let t108 = cne_r(x36, t107);
						let t109 = t104 & t108;
						let mut t110: R<2> = t108;
						if any(&t109) {
							let t111: R<2>;
							let t112 = bits(&t109);
							if t112.count_ones() <= 2 {
								let mut t113 = [0u32; 8];
								let mut t114 = t112;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									let t115 = i74a3f1bdf6dd2b7a(l, lid0, splat(u32::MAX), x11, x14, x15, x35, x17);
									t113[j] = vgetq_lane_u32::<0>(t115[0]);
								}
								t111 = regs2(t113);
							} else {
								t111 = i74a3f1bdf6dd2b7a(l, lid0, t109, x11, x14, x15, x35, x17);
							}
							let t116 = splat(x33);
							let t117 = ceq_r(t111, t116);
							t110 = bsl_r(t109, t117, t110);
						}
						let t118 = t104 & t110;
						if any(&t118) {
							let t119: R<2>;
							let t120 = bits(&t118);
							if t120.count_ones() <= 2 {
								let t121 = words2(x36);
								let mut t122 = [0u32; 8];
								let mut t123 = t120;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t121[j]);
									t122[j] = t124;
								}
								t119 = regs2(t122);
							} else {
								t119 = i0fa3f854973ec0ad(l, lid0, t118, x16, x36);
							}
							let t125 = x34 + t119;
							x34 = bsl_r(t118, t125, x34);
						}
						let t126 = x35;
						x35 = x35.wrapping_add(1u32);
					}
					let t127 = ceq_r(x34, t11);
					let t128 = t104 & t127;
					if any(&t128) {
						t106 = t106 | t128;
					}
					let t129: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t104[r], live[r]), t106[r])));
					if any(&t129) {
						let t130: R<4>;
						let t131 = bits(&t129);
						if t131.count_ones() <= 2 {
							let mut t132 = [0u32; 16];
							let mut t133 = t131;
							while t133 != 0 {
								let j = t133.trailing_zeros() as usize;
								t133 &= t133 - 1;
								let t134: u32 = (arg1.wrapping_add((5u32.wrapping_add(x33) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t135 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t134);
								let t136: u64 = t135 as usize as u64;
								t132[j] = t136 as u32;
								t132[8 + j] = (t136 >> 32) as u32;
							}
							t130 = regs4(t132);
						} else {
							let t137: u32 = (arg1.wrapping_add((5u32.wrapping_add(x33) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t138 = if760e5411abc21d8(l, lid0, t129, arg0, t137);
							t130 = splat64(t138 as usize as u64);
						}
						x37 = ifdd8b38b53c3bef1(l, lid0, t129, t130, x34);
						let t139 = splat(4294967295u32);
						let t140 = ceq_r(x37, t139);
						let mut t141 = Z2;
						let t142 = t129 & t140;
						let t143 = t129 & !t140;
						{
							let t144 = splat(268435455u32);
							t141 = bsl_r(t142, t144, t141);
						}
						{
							t141 = bsl_r(t143, x37, t141);
						}
						x38 = t141;
						x39 = 0u32;
						let mut t145 = t129;
						loop {
							let t146 = splat(if x39 < x19 { u32::MAX } else { 0 });
							t145 = t145 & t146;
							if !any(&t145) { break; }
							let mut t147 = Z2;
							x40 = i99c4a43fd5166c88(l, lid0, t145, arg0, x11, x12, x13, x14, t13.as_ptr(), x15, x16, x39, x17, x18);
							let t148 = ceq_r(x40, t139);
							let t149 = t145 & !t148;
							let mut t150: R<2> = t148;
							if any(&t149) {
								let t151: R<2>;
								let t152 = bits(&t149);
								if t152.count_ones() <= 2 {
									let mut t153 = [0u32; 8];
									let mut t154 = t152;
									while t154 != 0 {
										let j = t154.trailing_zeros() as usize;
										t154 &= t154 - 1;
										let t155 = i74a3f1bdf6dd2b7a(l, lid0, splat(u32::MAX), x11, x14, x15, x39, x17);
										t153[j] = vgetq_lane_u32::<0>(t155[0]);
									}
									t151 = regs2(t153);
								} else {
									t151 = i74a3f1bdf6dd2b7a(l, lid0, t149, x11, x14, x15, x39, x17);
								}
								let t156 = splat(x33);
								let t157 = cne_r(t151, t156);
								t150 = bsl_r(t149, t157, t150);
							}
							let t158 = t145 & !t150;
							let mut t159: R<2> = t150;
							if any(&t158) {
								let t160: R<2>;
								let t161 = bits(&t158);
								if t161.count_ones() <= 2 {
									let t162 = words2(x40);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t162[j]);
										t163[j] = t165;
									}
									t160 = regs2(t163);
								} else {
									t160 = i0fa3f854973ec0ad(l, lid0, t158, x16, x40);
								}
								let t166 = ceq_r(t160, t11);
								t159 = bsl_r(t158, t166, t159);
							}
							let t167 = t145 & t159;
							if any(&t167) {
								t147 = t147 | t167;
							}
							let t168: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t145[r], live[r]), t147[r])));
							if any(&t168) {
								let t169 = splat(4u32);
								let t170 = t169 * x40;
								let t171 = splat(3u32);
								let t172 = t170 + t171;
								let t173 = t169 * t172;
								let t174 = splat(384u32);
								let t175 = t174 + t173;
								let t176 = words2(t175);
								stj_u32(t168, x38, |j| (x16 as *mut u8).add(t176[j] as usize * 1));
								let t177 = splat(268435455u32);
								let t178 = cne_r(x38, t177);
								let t179 = t168 & t178;
								if any(&t179) {
									let t180: R<2>;
									let t181 = bits(&t179);
									if t181.count_ones() <= 2 {
										let t182 = words2(x40);
										let mut t183 = [0u32; 8];
										let mut t184 = t181;
										while t184 != 0 {
											let j = t184.trailing_zeros() as usize;
											t184 &= t184 - 1;
											let t185 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t182[j]);
											t183[j] = t185;
										}
										t180 = regs2(t183);
									} else {
										t180 = i0fa3f854973ec0ad(l, lid0, t179, x16, x40);
									}
									let t186 = x38 + t180;
									x38 = bsl_r(t179, t186, x38);
									let t187: R<2>;
									let t188 = bits(&t179);
									if t188.count_ones() <= 2 {
										let t189 = words2(x40);
										let mut t190 = [0u32; 8];
										let mut t191 = t188;
										while t191 != 0 {
											let j = t191.trailing_zeros() as usize;
											t191 &= t191 - 1;
											let t192 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t189[j]);
											t190[j] = t192;
										}
										t187 = regs2(t190);
									} else {
										t187 = i0fa3f854973ec0ad(l, lid0, t179, x16, x40);
									}
									let t193: R<2> = lo(t187);
									let t194 = x22 + cat_w(t193, Z2);
									x22 = bsl_w(t179, t194, x22);
								}
							}
							let t195 = t145 & live;
							let t196 = x39;
							x39 = x39.wrapping_add(1u32);
						}
					}
					let t197 = t104 & live;
					let t198 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				x41 = 0u32;
				let mut t199 = live;
				loop {
					let t200 = splat(if x41 < x19 { u32::MAX } else { 0 });
					t199 = t199 & t200;
					if !any(&t199) { break; }
					let mut t201 = Z2;
					let t202: R<2>;
					let t203 = bits(&t199);
					if t203.count_ones() <= 2 {
						let mut t204 = [0u32; 8];
						let mut t205 = t203;
						while t205 != 0 {
							let j = t205.trailing_zeros() as usize;
							t205 &= t205 - 1;
							let t206 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x41, x17, x18);
							t204[j] = vgetq_lane_u32::<0>(t206[0]);
						}
						t202 = regs2(t204);
					} else {
						t202 = i343a98448a0b0659(l, lid0, t199, x11, x14, x15, x41, x17, x18);
					}
					let t207 = splat(4294967295u32);
					let t208 = ceq_r(t202, t207);
					let t209 = t199 & !t208;
					let mut t210: R<2> = t208;
					if any(&t209) {
						let t211: R<2>;
						let t212 = bits(&t209);
						if t212.count_ones() <= 2 {
							let mut t213 = [0u32; 8];
							let mut t214 = t212;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x41, x17);
								t213[j] = vgetq_lane_u32::<0>(t215[0]);
							}
							t211 = regs2(t213);
						} else {
							t211 = i6d7f3d010618cda8(l, lid0, t209, x11, x14, x15, x41, x17);
						}
						let t216 = !t211;
						t210 = bsl_r(t209, t216, t210);
					}
					let t217 = t199 & t210;
					if any(&t217) {
						t201 = t201 | t217;
					}
					let t218: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t199[r], live[r]), t201[r])));
					if any(&t218) {
						let t219 = splat(1610612736u32);
						let t220 = t219 | x24;
						let t221: R<2>;
						let t222 = bits(&t218);
						if t222.count_ones() <= 2 {
							let mut t223 = [0u32; 8];
							let mut t224 = t222;
							while t224 != 0 {
								let j = t224.trailing_zeros() as usize;
								t224 &= t224 - 1;
								let t225 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x41, 3u32);
								t223[j] = t225;
							}
							t221 = regs2(t223);
						} else {
							let t226 = i42df9b8a8d868343(l, lid0, t218, x15, x41, 3u32);
							t221 = splat(t226);
						}
						let t227 = words2(t221);
						stj_u32(t218, t220, |j| (x15 as *mut u8).add(t227[j] as usize * 1));
						let t228 = x24;
						x24 = x24 - t218;
					}
					let t229 = t199 & live;
					let t230 = x41;
					x41 = x41.wrapping_add(1u32);
				}
				let t231 = bits(&live);
				if t231 != 0 {
				    let j = 31 - t231.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x24)[j]);
				}
				x42 = 0u32;
				let mut t232 = live;
				loop {
					let t233 = splat(if x42 < 8u32 { u32::MAX } else { 0 });
					t232 = t232 & t233;
					if !any(&t232) { break; }
					let mut t234 = Z2;
					x43 = t11;
					x44 = 0u32;
					loop {
						if !(x44 < x19) { break; }
						let t235: R<2>;
						let t236 = bits(&t232);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 8];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x44, x17, x18);
								t237[j] = vgetq_lane_u32::<0>(t239[0]);
							}
							t235 = regs2(t237);
						} else {
							t235 = i343a98448a0b0659(l, lid0, t232, x11, x14, x15, x44, x17, x18);
						}
						let t240 = splat(x42);
						let t241 = ceq_r(t235, t240);
						let t242 = t232 & t241;
						let mut t243: R<2> = t241;
						if any(&t242) {
							let t244: R<2>;
							let t245 = bits(&t242);
							if t245.count_ones() <= 2 {
								let mut t246 = [0u32; 8];
								let mut t247 = t245;
								while t247 != 0 {
									let j = t247.trailing_zeros() as usize;
									t247 &= t247 - 1;
									let t248 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x44, x17);
									t246[j] = vgetq_lane_u32::<0>(t248[0]);
								}
								t244 = regs2(t246);
							} else {
								t244 = i6d7f3d010618cda8(l, lid0, t242, x11, x14, x15, x44, x17);
							}
							let t249 = !t244;
							t243 = bsl_r(t242, t249, t243);
						}
						let t250 = t232 & t243;
						{
							let t251 = x43;
							x43 = x43 - t250;
						}
						let t252 = x44;
						x44 = x44.wrapping_add(1u32);
					}
					let t253 = ceq_r(x43, t11);
					let t254 = t232 & t253;
					if any(&t254) {
						t234 = t234 | t254;
					}
					let t255: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t232[r], live[r]), t234[r])));
					if any(&t255) {
						let t256: R<4>;
						let t257 = bits(&t255);
						if t257.count_ones() <= 2 {
							let mut t258 = [0u32; 16];
							let mut t259 = t257;
							while t259 != 0 {
								let j = t259.trailing_zeros() as usize;
								t259 &= t259 - 1;
								let t260: u32 = (arg1.wrapping_add((5u32.wrapping_add(x42) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t261 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t260);
								let t262: u64 = t261 as usize as u64;
								t258[j] = t262 as u32;
								t258[8 + j] = (t262 >> 32) as u32;
							}
							t256 = regs4(t258);
						} else {
							let t263: u32 = (arg1.wrapping_add((5u32.wrapping_add(x42) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t264 = if760e5411abc21d8(l, lid0, t255, arg0, t263);
							t256 = splat64(t264 as usize as u64);
						}
						x45 = ifdd8b38b53c3bef1(l, lid0, t255, t256, x43);
						let t265 = splat(4294967295u32);
						let t266 = ceq_r(x45, t265);
						let mut t267 = Z2;
						let t268 = t255 & t266;
						let t269 = t255 & !t266;
						{
							let t270 = splat(268435455u32);
							t267 = bsl_r(t268, t270, t267);
						}
						{
							t267 = bsl_r(t269, x45, t267);
						}
						x46 = t267;
						x47 = 0u32;
						let mut t271 = t255;
						loop {
							let t272 = splat(if x47 < x19 { u32::MAX } else { 0 });
							t271 = t271 & t272;
							if !any(&t271) { break; }
							let mut t273 = Z2;
							let t274: R<2>;
							let t275 = bits(&t271);
							if t275.count_ones() <= 2 {
								let mut t276 = [0u32; 8];
								let mut t277 = t275;
								while t277 != 0 {
									let j = t277.trailing_zeros() as usize;
									t277 &= t277 - 1;
									let t278 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x47, x17, x18);
									t276[j] = vgetq_lane_u32::<0>(t278[0]);
								}
								t274 = regs2(t276);
							} else {
								t274 = i343a98448a0b0659(l, lid0, t271, x11, x14, x15, x47, x17, x18);
							}
							let t279 = splat(x42);
							let t280 = cne_r(t274, t279);
							let t281 = t271 & !t280;
							let mut t282: R<2> = t280;
							if any(&t281) {
								let t283: R<2>;
								let t284 = bits(&t281);
								if t284.count_ones() <= 2 {
									let mut t285 = [0u32; 8];
									let mut t286 = t284;
									while t286 != 0 {
										let j = t286.trailing_zeros() as usize;
										t286 &= t286 - 1;
										let t287 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x47, x17);
										t285[j] = vgetq_lane_u32::<0>(t287[0]);
									}
									t283 = regs2(t285);
								} else {
									t283 = i6d7f3d010618cda8(l, lid0, t281, x11, x14, x15, x47, x17);
								}
								t282 = bsl_r(t281, t283, t282);
							}
							let t288 = t271 & t282;
							if any(&t288) {
								t273 = t273 | t288;
							}
							let t289: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t271[r], live[r]), t273[r])));
							if any(&t289) {
								let t290 = splat(1610612736u32);
								let t291 = t290 | x46;
								let t292: R<2>;
								let t293 = bits(&t289);
								if t293.count_ones() <= 2 {
									let mut t294 = [0u32; 8];
									let mut t295 = t293;
									while t295 != 0 {
										let j = t295.trailing_zeros() as usize;
										t295 &= t295 - 1;
										let t296 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x47, 3u32);
										t294[j] = t296;
									}
									t292 = regs2(t294);
								} else {
									let t297 = i42df9b8a8d868343(l, lid0, t289, x15, x47, 3u32);
									t292 = splat(t297);
								}
								let t298 = words2(t292);
								stj_u32(t289, t291, |j| (x15 as *mut u8).add(t298[j] as usize * 1));
								let t299 = splat(268435455u32);
								let t300 = cne_r(x46, t299);
								let t301 = t289 & t300;
								{
									let t302 = x46;
									x46 = x46 - t301;
									let t303 = x22 + splat64(1u64);
									let t304 = x22;
									x22 = bsl_w(t301, t303, x22);
								}
							}
							let t305 = t271 & live;
							let t306 = x47;
							x47 = x47.wrapping_add(1u32);
						}
					}
					let t307 = t232 & live;
					let t308 = x42;
					x42 = x42.wrapping_add(1u32);
				}
				let t309 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t310 = words4(t309);
				let t311 = bits(&live);
				if t311 != 0 { let j = 31 - t311.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t310[8 + j] as u64) << 32 | t310[j] as u64); }
			}
		}
	}
}

/// `consolidate_enckeys_items_n`.
pub(super) unsafe fn i5d9fea6a4043207c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i5dff316fc1db7073(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i99da79998611ed9f(l, lid0, live, x0);
	res = 64u32.wrapping_sub(t0);
	return res;
}

/// `member_kill`.
pub(super) unsafe fn i5e1d6e254ab4a9e3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<2> {
    let a0: bool = (x1.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(52usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if !(a0) {
		let t0 = i155e2e3d3c310fd2(l, lid0, live, a1);
		let t1 = splat(t0);
		let t2 = t1 + x2;
		let t3 = splat64(a1 as usize as u64);
		let t4 = splat(1u32);
		let t5 = iafb2cfadabd7f763(l, lid0, live, t3, t2, t4);
		res = lo(t5);
		return res;
	}
	let t6 = splat64(a2 as usize as u64);
	let t7 = ic2cfa652d24348c0(l, lid0, live, t6, x2);
	let t8 = !t7;
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), a2, t13[j]);
				t14[j] = t16 as u32;
			}
			t11 = regs2(t14);
		} else {
			t11 = i3cb15ad2945a3dbc(l, lid0, t9, t6, x2);
		}
		let t17 = splat(0i32 as u32);
		let t18: R<2> = R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(t11[r]), vreinterpretq_s32_u32(t17[r]))));
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & t10;
	{
		let t20 = splat(4294967295u32);
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21 = splat(a3);
		let t22 = splat(a4);
		let t23 = ib6b46f395db7eb1f(l, lid0, live, x0, t21, t6, x2, t22);
		x4 = i54046b606003e079(l, lid0, live, t23.as_ptr() as *const u8, 0u32);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x4, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x6 = 0u32;
			let mut t27 = t24;
			loop {
				let t28: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < a4 { u32::MAX } else { 0 }), x5[r])));
				t27 = t27 & t28;
				if !any(&t27) { break; }
				let t29 = splat(x6);
				let t30 = i7cec9011636168fb(l, lid0, t27, (t23.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t29);
				let t31: R<4>;
				let t32 = bits(&t27);
				if t32.count_ones() <= 2 {
					let t33 = words2(x2);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a2, t33[j], x6);
						let t37: u64 = t36 as u64;
						t34[j] = t37 as u32;
						t34[8 + j] = (t37 >> 32) as u32;
					}
					t31 = regs4(t34);
				} else {
					let t38 = splat(x6);
					t31 = i1c5ec8f209decd30(l, lid0, t27, t6, x2, t38);
				}
				let t39 = eq64(t30, t31);
				x5 = bsl_r(t27, t39, x5);
				let t40 = t27 & live;
				let t41 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			let t42 = t24 & x5;
			{
				res = bsl_r(t42, x4, res);
				live = live & !t42;
			}
			let t43 = t24 & live;
			x4 = i54046b606003e079(l, lid0, t43, t23.as_ptr() as *const u8, 0u32);
			t24 = t24 & live;
		}
		if any(&live) {
			let t44 = splat(4294967295u32);
			res = bsl_r(live, t44, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_stc_u32`.
pub(super) unsafe fn i5e2abd9e06a7ee54(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = ((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) & 3u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u32).write_unaligned(x2 as u32);
	} else {
		i4eeba803173490f2(l, lid0, live, x0, x1, x2, 32u32);
	}
}

/// `sk_label_remove`.
pub(super) unsafe fn i5e79fc73b24d01df(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t1 = ica40f2af5d38ade3(l, lid0, live, x1);
	let t2 = !t1;
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		x3 = i286f656df1121ce3(l, lid0, live, x0, x1);
		let t4 = ix_on(live, x3);
		x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t4, 16);
		let t5 = lt64(x2_w, x4);
		let mut t6 = Z4;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			t6 = bsl_w(t7, x2_w, t6);
		}
		{
			t6 = bsl_w(t8, x4, t6);
		}
		x2_w = t6;
		let t9 = ix_on(live, x3);
		let t10 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t9, 16);
		let t11 = ne64(t10, x1);
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = t11 | t12;
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = splat64(2u64) * x4;
			let t16 = t15 * x2_w;
			let t17 = x2_w * x2_w;
			let t18 = t16 - t17;
			let t19 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) - t18;
			let t20 = words4(t19);
			let t21 = bits(&live);
			if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t20[8 + j] as u64) << 32 | t20[j] as u64); }
			let t22 = ix_on(live, x3);
			let t23 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t22, 16);
			let t24 = t23 - x2_w;
			let t25 = words2(x3);
			stj_u64(live, t24, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t25[j] as usize * 16));
			let t26 = eq64(x4, x2_w);
			let t27 = live & t26;
			{
				let t28 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
				if any(&t27) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
		}
	}
}

/// `ukl_max`.
pub(super) unsafe fn i5e81ecd502428075(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x1, t1);
	}
	{
		t1 = bsl_r(t3, x0, t1);
	}
	res = t1;
	return res;
}

/// `wave_source_count_items_n`.
#[inline]
pub(super) unsafe fn i5e985ed3fe41e709(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wv_wave`.
pub(super) unsafe fn i5ea6efd146c1e7fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = i3235ebf0dfd9f4aa(l, lid0, live, t0, x1);
	let t2 = splat(20u32);
	let t3 = t1 + t2;
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `runs_same`.
pub(super) unsafe fn i5eb7d00ccccb48d8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	x3 = 0u32;
	x4 = i41f7a573c6422e95(l, lid0, live, x0);
	't0: loop {
		if !(x3 < x4) { break; }
		let t1 = i6f40dc79b0e1cf37(l, lid0, live, x0, x1, x3);
		let t2 = i6f40dc79b0e1cf37(l, lid0, live, x0, x2, x3);
		if ((t1) != (t2)) {
			res = 0i32 != 0;
			return res;
		}
		let t3 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 1i32 != 0;
	return res;
}

/// `runs_nets`.
#[inline]
pub(super) unsafe fn i5ec5b396dcd46c47(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(624u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `ch_pattern_hash`.
#[inline]
pub(super) unsafe fn i5ed37f2b5d2ace2c(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = x0.wrapping_mul(2654435761u32) ^ x1.wrapping_mul(2246822519u32);
	res = x2 ^ x2.wrapping_shr(15u32 as u32);
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i5ee4cb4d69e8beb0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = words2(t23);
			let t34 = words2(t25);
			let t35 = words2(t26);
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ib1aa4692930c7f40(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], x3, x4, t35[j]);
			}
		} else {
			i1e129e640230e06e(l, lid0, live, x0, t23, t25, x3, x4, t26);
		}
		x10 = t7;
		x10 = splat(4u32);
		let t37 = splat(72u32);
		let t38 = x8 + t37;
		let t39 = x8 + t24;
		let t40 = splat(x4.wrapping_mul(776u32));
		let t41 = t39 + t40;
		let t42 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t38, t41, &mut x10, 1u32, t42);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i5f254c85d9d175fc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i5f70eb002443962f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = x1 + t0;
	x4 = if09668606600aa7b(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		let t3 = clt_r(x5, x4);
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4: R<2> = lo(x5);
		let t5 = x0 + cat_w(t4, Z2);
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = t8 & t2;
		if any(&t9) {
			let t10 = splat(4294967295u32);
			res = bsl_r(t2, t10, res);
			live = live & !t2;
		}
		let t11 = t2 & live;
		let t12 = splat(1u32);
		let t13 = x5 + t12;
		let t14 = x5;
		x5 = t13;
		t2 = t2 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		return res;
	}
	res
}

/// `sha_block`.
pub(super) unsafe fn i5ff0710f83c6c704(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<2>; 64] = [Z2; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12 = t9 ^ t11;
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t13][r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
		x14 = t12 ^ t14;
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = ib41799186c05285a(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19 = t16 ^ t18;
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[t20][r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
		x15 = t19 ^ t21;
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23 = x6[t22] + x14;
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25 = t23 + x6[t24];
		let t26 = t25 + x15;
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31 = t29 ^ t30;
		let t32 = ib41799186c05285a(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = t31 ^ t32;
		let t33 = x20 & x21;
		let t34 = !x20;
		let t35 = t34 & x22;
		x26 = t33 ^ t35;
		let t36 = x23 + x25;
		let t37 = t36 + x26;
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39 = t37 + t38;
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = t39 + x6[t40];
		let t41 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43 = t41 ^ t42;
		let t44 = ib41799186c05285a(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = t43 ^ t44;
		let t45 = x16 & x17;
		let t46 = x16 & x18;
		let t47 = t45 ^ t46;
		let t48 = x17 & x18;
		x29 = t47 ^ t48;
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = x19 + x27;
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49 = x27 + x28;
		x16 = t49 + x29;
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52 = t51 + x16;
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t52[1]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54 = t53 + x17;
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t54[1]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56 = t55 + x18;
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t56[1]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58 = t57 + x19;
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t58[1]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60 = t59 + x20;
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t60[1]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62 = t61 + x21;
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t62[1]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64 = t63 + x22;
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t64[1]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66 = t65 + x23;
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t66[1]));
}

/// `layer_get`.
pub(super) unsafe fn i60386ca2b95bb2bc(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 184);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 184);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 184);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 184);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 184);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 184);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 184);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 184);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 184);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 184);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 184);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `room_of_room_of_items_n`.
#[inline]
pub(super) unsafe fn i6043c0ce46caf38a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_bloom_clear`.
pub(super) unsafe fn i604982a30a931dde(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2b: *const u8, x2i: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t4, 304);
	let t6 = id6a5a87afdb46d2f(l, lid0, live, t5);
	let t7 = iota(x3);
	let t8 = i90030c83b6b4079c(l, lid0, live, x1, t2, t6, t7);
	let t9 = splat64(0u64);
	let t10 = words2(t8);
	stj_u64(live, t9, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
}

/// `kill_rank`.
pub(super) unsafe fn i60602e4611bc1d82(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32) -> u32 {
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
			t1 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, x6, x2);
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

/// `consolidate_places_inner`.
pub(super) unsafe fn i6074909417a21f33(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15 = Z2;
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = ib168dc9bf30b59ac(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i8d95ab4040a03559(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			ie1a7e3ac719fe62c(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = ib168dc9bf30b59ac(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			icb6c87a6c5c4c942(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = id620926582a9821e(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = ib168dc9bf30b59ac(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = ib168dc9bf30b59ac(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i5c274b2f7fc19dc8(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `consolidate_encplan_items_inner`.
pub(super) unsafe fn i60b3068f654f3070(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i2dbcbc73de655b8f(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = ia61986b628d5315f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia61986b628d5315f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `pcol_whole`.
pub(super) unsafe fn i60f50eb3de826f5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(8usize), x1);
	let t0: i64;
	if ((x2) == (0u32)) {
		t0 = x3;
	} else {
		let t1 = i858d8ff0e83197a8(l, lid0, live, x0.wrapping_add(72usize), x1);
		t0 = ((x3 as u64).wrapping_shl((x2 as u64) as u32) | (t1 as u64)) as i64;
	}
	res = t0;
	return res;
}

/// `runs_arity`.
#[inline]
pub(super) unsafe fn i61236e0dd72aa90f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(344u64);
	res = lda_u32(t0, live);
	return res;
}

/// `kill_place_pass`.
#[inline]
pub(super) unsafe fn i61293251d7a0c423(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = splat(u32::MAX);
	x8 = ice860f928a9372d0(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	x9 = ic69443f126937187(l, lid0, splat(u32::MAX), x1, x2, x4, x5);
	let t0 = ifea1c13c539d0861(l, lid0, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	(x3.wrapping_add((x9.wrapping_add(4u32.wrapping_mul(t0)) as u64) as usize) as *mut u32).write_unaligned((x3.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x7)) as u64) as usize) as *const u32).read_unaligned());
}

/// `rr_sym_at`.
#[inline]
pub(super) unsafe fn i615bbdcd81715c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 328u32.wrapping_add(8u32.wrapping_mul(x1)) as u64;
	return res;
}

/// `atoms_of`.
pub(super) unsafe fn i617288eb7810a06e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let mut x1_12: u32 = 0;
	let mut x1_8 = Z2;
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = Z2;
	x1_12 = 0u32;
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u32(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words2(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t5[j]); (t3[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
pub(super) unsafe fn i6174a72d52e355fc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_live`.
pub(super) unsafe fn i61af8727c4f7cec6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = splat64(x0 as usize as u64);
		let t5 = ief9a5e5d927dcf60(l, lid0, t2, t4, x3);
		let t6 = splat64(x0 as usize as u64);
		let t7 = splat(x1);
		let t8 = splat(x2);
		let t9 = i8f21f7a4087aa8cf(l, lid0, t2, t6, t7, x3, t5.as_ptr() as *const u8, 0u32, t8);
		t3 = bsl_r(t2, t9, t3);
	}
	res = t3;
	return res;
}

/// `wave_semi_write_items_n`.
#[inline]
pub(super) unsafe fn i61be20f1050b4d30(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i61fc3e5f307d7ad7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i7638995851f19fba(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i54046b606003e079(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = ib22974c45b223b2c(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ib22974c45b223b2c(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i54046b606003e079(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `phase_encruns`.
pub(super) unsafe fn i62129e61fed0caea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x5: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12] = [Z2; 9];
	let [mut x11, mut x13] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = splat(1u32);
	let t4 = cgt_r(t2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t8, 184);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x2 = t5;
	let t10 = iota(x1);
	let mut t11x = [0u32; 8];
	let mut t11y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t11x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t11y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t11x[j] = (t11x[j] as u32).checked_div(t11y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t11x.as_ptr().add(0)), vld1q_u32(t11x.as_ptr().add(4))]);
	let mut t12x = [0u32; 8];
	let mut t12y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t12x.as_mut_ptr().add(4 * r), t10[r]); vst1q_u32(t12y.as_mut_ptr().add(4 * r), x2[r]); }
	for j in 0..8 { t12x[j] = (t12x[j] as u32).checked_rem(t12y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t12x.as_ptr().add(0)), vld1q_u32(t12x.as_ptr().add(4))]);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t13, 184);
	let t15 = t14 + x3;
	let t16 = Z2;
	let t17 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t15, t16, t16);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(52u64 as usize) as *const u8, t18, 184);
	let t20 = splat(4u32);
	let t21 = t20 * x3;
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t22, 184);
	let t24 = t23 + t3;
	let t25 = t21 * t24;
	x6 = t19 + t25;
	let t26 = ix_on(live, t0);
	let t27 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(56u64 as usize) as *const u8, t26, 184);
	let t28 = splat(8u32);
	let t29 = t28 * x3;
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t30, 184);
	let t32 = t29 * t31;
	x7 = t27 + t32;
	let t33 = ceq_r(x4, t16);
	let t34 = live & t33;
	if any(&t34) {
		let t35 = ix_on(t34, t0);
		let t36 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t35, 184);
		let t37 = ix_on(t34, t0);
		let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 184);
		let t39 = ix_on(t34, t0);
		let t40 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t39, 184);
		let t41 = ix_on(t34, t0);
		let t42 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t41, 184);
		let t43 = t42 + x3;
		let t44: R<2>;
		let t45 = bits(&t34);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let mut t47 = [0u32; 8];
			let mut t48 = t45;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
				let t50 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), t49, t46[j], 0u32, 0u32);
				t47[j] = t50;
			}
			t44 = regs2(t47);
		} else {
			t44 = i94b5b4f08aee76ac(l, lid0, t34, x0b.wrapping_add(72u64 as usize), x0i, t43, t16, t16);
		}
		let t51 = splat(56u32);
		let t52 = t44 + t51;
		let t53: R<2> = lo(t52);
		let t54 = t40 + cat_w(t53, Z2);
		let t55 = lda_u32(t54, t34);
		let t56 = t20 * t55;
		let t57 = x6 + t56;
		let t58: R<2> = lo(t57);
		let t59 = t38 + cat_w(t58, Z2);
		sta_u32(t59, t34, t36);
	}
	let t60 = splat(128u32);
	x8 = x4 * t60;
	let t61 = ix_on(live, t0);
	let t62 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(64u64 as usize) as *const u8, t61, 184);
	let t63 = x8 + t60;
	x9 = i3fbb7c903d16894b(l, lid0, live, t62, t63);
	let t64 = cge_r(x8, x9);
	let t65 = live & t64;
	{
		live = live & !t65;
	}
	if any(&live) {
		let t66 = ix_on(live, t0);
		let t67 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t66, 184);
		let t68 = ix_on(live, t0);
		let t69 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(68u64 as usize) as *const u8, t68, 184);
		let t70 = t69 + x3;
		let t71 = i9dc3d0eee19dc4fc(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t70, x4, t16);
		let t72 = splat(60u32);
		let t73 = t71 + t72;
		let t74: R<2> = lo(t73);
		let t75 = t67 + cat_w(t74, Z2);
		x10 = lda_u32(t75, live);
		let t76 = cgt_r(x8, t16);
		let mut t77 = Z4;
		let t78 = live & t76;
		let t79 = live & !t76;
		if any(&t78) {
			let t80 = x8 - t3;
			let t81 = i0f556075f428d754(l, lid0, t78, x0b, x0i, t17.as_ptr() as *const u8, 0u32, t80);
			t77 = bsl_w(t78, t81, t77);
		}
		{
			let t82 = splat64(0i64 as u64);
			t77 = bsl_w(t79, t82, t77);
		}
		x11 = t77;
		x12 = x8;
		let mut t83 = live;
		loop {
			let t84 = clt_r(x12, x9);
			t83 = t83 & t84;
			if !any(&t83) { break; }
			x13 = i0f556075f428d754(l, lid0, t83, x0b, x0i, t17.as_ptr() as *const u8, 0u32, x12);
			let t85 = ceq_r(x12, t16);
			let t86 = ne64(x13, x11);
			let t87 = t85 | t86;
			let t88 = t83 & t87;
			if any(&t88) {
				let t89 = ix_on(t88, t0);
				let t90 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t89, 184);
				let t91 = t20 * x10;
				let t92 = x6 + t91;
				let t93: R<2> = lo(t92);
				let t94 = t90 + cat_w(t93, Z2);
				sta_u32(t94, t88, x12);
				let t95 = ix_on(t88, t0);
				let t96 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t95, 184);
				let t97 = t28 * x10;
				let t98 = x7 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t96 + cat_w(t99, Z2);
				sta_u64(t100, t88, x13);
				let t101 = x10;
				x10 = x10 - t88;
			}
			x11 = x13;
			let t102 = t83 & live;
			let t103 = x12 + t3;
			let t104 = x12;
			x12 = t103;
		}
	}
}

/// `wv_chain_at`.
#[inline]
pub(super) unsafe fn i62155d9512bf46fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_parent`.
pub(super) unsafe fn i623436407e2e9fea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	x2 = i1c8cc5d5b29e0c7f(l, lid0, live, t1, t2, x1);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(x2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		t5 = bsl_r(t6, t3, t5);
	}
	{
		t5 = bsl_r(t7, x2, t5);
	}
	res = t5;
	return res;
}

/// `own_print`.
pub(super) unsafe fn i623bb6542e985c5d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = iaace7c4c811772a6(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = bsl_w(t0, t7, x4);
		let t8 = t0 & live;
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = lo(t10);
	return res;
}

/// `wv_xany`.
pub(super) unsafe fn i625c9b5293c121c3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 72);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 72);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x3 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let t8 = live & t7;
	{
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t10, 72);
		let t12 = ix_on(live, t0);
		let t13 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t12, 72);
		let t14 = ix_on(live, t0);
		let t15 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t14, 72);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words4(t13);
			let t19 = words2(t15);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			let t23 = splat(2u32);
			t16 = i3440cf059c1b5924(l, lid0, live, t13, t15, t23);
		}
		let t24: R<2> = lo(t16);
		let t25 = t11 + cat_w(t24, Z2);
		let t26 = lda_u32(t25, live);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = words2(x3);
			let t30 = words2(t26);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i0b619cb4641d8c1f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(72)), t29[j], x2, t30[j] as i32);
				t31[j] = t33;
			}
			t27 = regs2(t31);
		} else {
			let t34 = splat(x2);
			t27 = i86ae98130cb60044(l, lid0, live, x0b, x0i, x3, t34, t26);
		}
		x4 = t27;
		let t35 = ceq_r(x4, t6);
		let t36 = live & t35;
		{
			let t37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t36, t37, res);
			live = live & !t36;
		}
		if any(&live) {
			let t38 = ibe30a1d9d482cc14(l, lid0, live, x0b, x0i, x1, x3, x4);
			x6 = i54046b606003e079(l, lid0, live, t38.as_ptr() as *const u8, 0u32);
			let mut t39 = live;
			loop {
				let t40 = cne_r(x6, t6);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = i3b0727e53faa0683(l, lid0, t39, x0b, x0i, x1, x3, x4, x6);
				let t42 = t39 & t41;
				{
					let t43 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t42, t43, res);
					live = live & !t42;
				}
				let t44 = t39 & live;
				x6 = i54046b606003e079(l, lid0, t44, t38.as_ptr() as *const u8, 0u32);
				t39 = t39 & live;
			}
			if any(&live) {
				let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t45, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `phase_pstarts`.
pub(super) unsafe fn i6282aad003073696(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5 = iede53c3241297a89(l, lid0, t3, x0b, x0i, x1b, x1i, t0);
		let t6 = iota(x2.wrapping_sub(1u32));
		let t7 = iede53c3241297a89(l, lid0, t3, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t5, t7);
		t4 = bsl_r(t3, t8, t4);
	}
	let mut t9 = Z2;
	let t10 = live & t4;
	let t11 = live & !t4;
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t1, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t16, 64);
	let t18: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t15 + cat_w(t20, Z2);
	sta_u32(t21, live, t9);
}

/// `packed_perm`.
pub(super) unsafe fn i628b15295eef7236(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 40u32, 8u32);
	x2 = x0.wrapping_add((t0 as u64) as usize);
	x3 = 0u32;
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	't1: loop {
		if !(x3 < x4) { break; }
		if (((x2.wrapping_add((((x3).wrapping_mul(200u32)) as u64) as usize).wrapping_add(0usize) as *const u32).read_unaligned()) == (x1)) {
			res = x2.wrapping_add((x3.wrapping_mul(200u32) as u64) as usize);
			return res;
		}
		let t2 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 0u64 as u64 as usize as *const u8;
	return res;
}

/// `src_diff`.
pub(super) unsafe fn i62c9fa80473e30d6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i529b6981f76f2f69(l, lid0, live, a0, x1);
		res = splat(t0 as u32);
		return res;
	}
	let t1 = splat(x1);
	let t2 = id48588353f6918e6(l, lid0, live, x0, t1, &mut x2, &mut x3);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x4_0 = ld_u64((t2.as_ptr() as *const u8) as *const u8, t4, 80);
	let t5 = addrs_w(x4_0, live);
	let t6 = ix_on(live, t3);
	x4_44 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
	let t7 = ix_on(live, t3);
	let t8 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(64) as *const u8, t7, 80);
	x4_64 = tst_r(t8, t8);
	let mut t9 = Z2;
	let t10 = live & x3;
	let t11 = live & !x3;
	{
		let t12 = splat((-1i32) as u32);
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let mut t13 = Z2;
		let t14 = t11 & x4_64;
		let t15 = t11 & !x4_64;
		if any(&t14) {
			let t16 = x2 - x4_44;
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(x4_0);
				let t20 = words2(t16);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
					t21[j] = t23 as u32;
				}
				t17 = regs2(t21);
			} else {
				t17 = i3a9a1e2bf6fa96be(l, lid0, t14, x4_0, t16);
			}
			t13 = bsl_r(t14, t17, t13);
		}
		{
			let t24 = splat(1i32 as u32);
			t13 = bsl_r(t15, t24, t13);
		}
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `wv_same`.
pub(super) unsafe fn i62e61db6bf143057(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	x13 = i6ce1f8fa7d5fa41e(l, lid0, live, t5, t4, x11);
	let t6 = i6e3422aaccb0dfbd(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t7 = ceq_r(t6, x9);
	let t8 = live & t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10: R<2>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = words2(x13);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t12[j]);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat64(x1 as usize as u64);
			t10 = icbe997ebadc373c4(l, lid0, t8, t16, x13);
		}
		let t17: R<2>;
		let t18 = bits(&t8);
		if t18.count_ones() <= 2 {
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t19[j]);
				t20[j] = t22;
			}
			t17 = regs2(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			t17 = icbe997ebadc373c4(l, lid0, t8, t23, x8);
		}
		let t24 = ceq_r(t10, t17);
		t9 = bsl_r(t8, t24, t9);
	}
	x14 = t9;
	x15 = 0u32;
	let mut t25 = live;
	loop {
		let t26: R<2>;
		let t27 = bits(&t25);
		if t27.count_ones() <= 2 {
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			let t32 = splat64(x1 as usize as u64);
			t26 = icbe997ebadc373c4(l, lid0, t25, t32, x8);
		}
		let t33 = splat(x15);
		let t34 = clt_r(t33, t26);
		let t35 = t34 & x14;
		t25 = t25 & t35;
		if !any(&t25) { break; }
		let t36 = iccb96e471658eb13(l, lid0, t25, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t37 = iccb96e471658eb13(l, lid0, t25, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t38 = eq64(t36, t37);
		x14 = bsl_r(t25, t38, x14);
		let t39 = t25 & live;
		let t40 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `wv_index`.
pub(super) unsafe fn i6326a9adae438cab(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
	let mut x4 = Z2;
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	x3 = splat64(0i64 as u64);
	x4 = i9eb8b08daae6946a(l, lid0, live, x0, x1);
	let mut t0 = live;
	let mut t1 = Z2;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x4, t2);
		t0 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t0[r], t1[r]), t3[r])));
		if !any(&t0) { break; }
		let t4 = splat(x2);
		let t5 = ceq_r(x4, t4);
		let t6 = t0 & t5;
		if any(&t6) {
			t1 = t1 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		if any(&t7) {
			let t8: R<2>;
			let t9 = bits(&t7);
			if t9.count_ones() <= 2 {
				let t10 = words2(x4);
				let mut t11 = [0u32; 8];
				let mut t12 = t9;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					let t13 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, t10[j]);
					t11[j] = vgetq_lane_u32::<0>(t13[0]);
				}
				t8 = regs2(t11);
			} else {
				let t14 = splat64(x0 as usize as u64);
				t8 = i221d7c11e4a5eef4(l, lid0, t7, t14, x4);
			}
			let t15 = t7 & t8;
			{
				let t16 = x3 + splat64(1i64 as u64);
				let t17 = x3;
				x3 = bsl_w(t15, t16, x3);
			}
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t1[r])));
		let t19: R<2>;
		let t20 = bits(&t18);
		if t20.count_ones() <= 2 {
			let t21 = words2(x4);
			let mut t22 = [0u32; 8];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), x0, x1, t21[j]);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t19 = regs2(t22);
		} else {
			let t25 = splat64(x0 as usize as u64);
			let t26 = splat(x1);
			t19 = ib76dbaa90689c1a3(l, lid0, t18, t25, t26, x4);
		}
		x4 = t19;
	}
	res = x3;
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i634a554b1170625f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic5c78929f8acc955(l, lid0, live, x0, x1);
	let t1 = !t0;
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i9e044b8f013a640e(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i9e044b8f013a640e(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10 = clt_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

