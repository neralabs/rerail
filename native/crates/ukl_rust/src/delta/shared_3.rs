//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
pub(super) unsafe fn i120b606299e2c10a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x22: u32 = 0;
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let [mut x20, mut x23, mut x26, mut x28, mut x29, mut x30, mut x32, mut x35, mut x37, mut x38] = [Z2; 10];
	let mut x21 = Z4;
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
		x21 = splat64(0u64);
		x22 = 0u32;
		loop {
			if !(x22 < x19) { break; }
			let t12 = i343a98448a0b0659(l, lid0, live, x11, x14, x15, x22, x17, x18);
			let t13 = splat(4294967295u32);
			let t14 = cne_r(t12, t13);
			let t15 = live & t14;
			let mut t16: R<2> = t14;
			if any(&t15) {
				let t17: R<2>;
				let t18 = bits(&t15);
				if t18.count_ones() <= 2 {
					let mut t19 = [0u32; 8];
					let mut t20 = t18;
					while t20 != 0 {
						let j = t20.trailing_zeros() as usize;
						t20 &= t20 - 1;
						let t21 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x22, x17);
						t19[j] = vgetq_lane_u32::<0>(t21[0]);
					}
					t17 = regs2(t19);
				} else {
					t17 = i6d7f3d010618cda8(l, lid0, t15, x11, x14, x15, x22, x17);
				}
				t16 = bsl_r(t15, t17, t16);
			}
			let t22 = live & t16;
			{
				let t23 = x20;
				x20 = x20 - t22;
			}
			let t24 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = id97af64fc56f8a79(l, lid0, live, t25);
		x23 = splat(t26);
		let t27 = cgt_r(x20, t11);
		let t28 = live & t27;
		let mut t29: R<2> = t27;
		if any(&t28) {
			let t30 = x23 + x20;
			let t31 = splat(16u32);
			let t32 = t31 * t30;
			let t33 = splat(384u32);
			let t34 = t33 + t32;
			let t35 = cat_w(lo(t34), Z2);
			let t36 = i232d6db3e563b71e(l, lid0, t28, arg5, 14u32, t35);
			let t37 = !t36;
			t29 = bsl_r(t28, t37, t29);
		}
		let t38 = live & t29;
		{
			live = live & !t38;
		}
		if any(&live) {
			x24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = 0u32;
			let mut t39 = live;
			loop {
				let t40 = splat(if x25 < 8u32 { u32::MAX } else { 0 });
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let mut t41 = Z2;
				x26 = t11;
				x27 = 0u32;
				loop {
					if !(x27 < x19) { break; }
					x28 = i8cf614ca678321db(l, lid0, t39, arg0, x11, x12, x13, x14, x15, x16, x27, x17, x18);
					let t42 = splat(4294967295u32);
					let t43 = cne_r(x28, t42);
					let t44 = t39 & t43;
					let mut t45: R<2> = t43;
					if any(&t44) {
						let t46: R<2>;
						let t47 = bits(&t44);
						if t47.count_ones() <= 2 {
							let mut t48 = [0u32; 8];
							let mut t49 = t47;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i74a3f1bdf6dd2b7a(l, lid0, splat(u32::MAX), x11, x14, x15, x27, x17);
								t48[j] = vgetq_lane_u32::<0>(t50[0]);
							}
							t46 = regs2(t48);
						} else {
							t46 = i74a3f1bdf6dd2b7a(l, lid0, t44, x11, x14, x15, x27, x17);
						}
						let t51 = splat(x25);
						let t52 = ceq_r(t46, t51);
						t45 = bsl_r(t44, t52, t45);
					}
					let t53 = t39 & t45;
					if any(&t53) {
						let t54: R<2>;
						let t55 = bits(&t53);
						if t55.count_ones() <= 2 {
							let t56 = words2(x28);
							let mut t57 = [0u32; 8];
							let mut t58 = t55;
							while t58 != 0 {
								let j = t58.trailing_zeros() as usize;
								t58 &= t58 - 1;
								let t59 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t56[j]);
								t57[j] = t59;
							}
							t54 = regs2(t57);
						} else {
							t54 = i0fa3f854973ec0ad(l, lid0, t53, x16, x28);
						}
						let t60 = x26 + t54;
						x26 = bsl_r(t53, t60, x26);
					}
					let t61 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t62 = ceq_r(x26, t11);
				let t63 = t39 & t62;
				if any(&t63) {
					t41 = t41 | t63;
				}
				let t64: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t39[r], live[r]), t41[r])));
				if any(&t64) {
					let t65: R<4>;
					let t66 = bits(&t64);
					if t66.count_ones() <= 2 {
						let mut t67 = [0u32; 16];
						let mut t68 = t66;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69: u32 = (arg1.wrapping_add((5u32.wrapping_add(x25) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t70 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t69);
							let t71: u64 = t70 as usize as u64;
							t67[j] = t71 as u32;
							t67[8 + j] = (t71 >> 32) as u32;
						}
						t65 = regs4(t67);
					} else {
						let t72: u32 = (arg1.wrapping_add((5u32.wrapping_add(x25) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t73 = if760e5411abc21d8(l, lid0, t64, arg0, t72);
						t65 = splat64(t73 as usize as u64);
					}
					x29 = ifdd8b38b53c3bef1(l, lid0, t64, t65, x26);
					let t74 = splat(4294967295u32);
					let t75 = ceq_r(x29, t74);
					let mut t76 = Z2;
					let t77 = t64 & t75;
					let t78 = t64 & !t75;
					{
						let t79 = splat(268435455u32);
						t76 = bsl_r(t77, t79, t76);
					}
					{
						t76 = bsl_r(t78, x29, t76);
					}
					x30 = t76;
					x31 = 0u32;
					let mut t80 = t64;
					loop {
						let t81 = splat(if x31 < x19 { u32::MAX } else { 0 });
						t80 = t80 & t81;
						if !any(&t80) { break; }
						let mut t82 = Z2;
						x32 = i8cf614ca678321db(l, lid0, t80, arg0, x11, x12, x13, x14, x15, x16, x31, x17, x18);
						let t83 = ceq_r(x32, t74);
						let t84 = t80 & !t83;
						let mut t85: R<2> = t83;
						if any(&t84) {
							let t86: R<2>;
							let t87 = bits(&t84);
							if t87.count_ones() <= 2 {
								let mut t88 = [0u32; 8];
								let mut t89 = t87;
								while t89 != 0 {
									let j = t89.trailing_zeros() as usize;
									t89 &= t89 - 1;
									let t90 = i74a3f1bdf6dd2b7a(l, lid0, splat(u32::MAX), x11, x14, x15, x31, x17);
									t88[j] = vgetq_lane_u32::<0>(t90[0]);
								}
								t86 = regs2(t88);
							} else {
								t86 = i74a3f1bdf6dd2b7a(l, lid0, t84, x11, x14, x15, x31, x17);
							}
							let t91 = splat(x25);
							let t92 = cne_r(t86, t91);
							t85 = bsl_r(t84, t92, t85);
						}
						let t93 = t80 & !t85;
						let mut t94: R<2> = t85;
						if any(&t93) {
							let t95: R<2>;
							let t96 = bits(&t93);
							if t96.count_ones() <= 2 {
								let t97 = words2(x32);
								let mut t98 = [0u32; 8];
								let mut t99 = t96;
								while t99 != 0 {
									let j = t99.trailing_zeros() as usize;
									t99 &= t99 - 1;
									let t100 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t97[j]);
									t98[j] = t100;
								}
								t95 = regs2(t98);
							} else {
								t95 = i0fa3f854973ec0ad(l, lid0, t93, x16, x32);
							}
							let t101 = ceq_r(t95, t11);
							t94 = bsl_r(t93, t101, t94);
						}
						let t102 = t80 & t94;
						if any(&t102) {
							t82 = t82 | t102;
						}
						let t103: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t82[r])));
						if any(&t103) {
							let t104 = splat(4u32);
							let t105 = t104 * x32;
							let t106 = splat(3u32);
							let t107 = t105 + t106;
							let t108 = t104 * t107;
							let t109 = splat(384u32);
							let t110 = t109 + t108;
							let t111 = words2(t110);
							stj_u32(t103, x30, |j| (x16 as *mut u8).add(t111[j] as usize * 1));
							let t112 = splat(268435455u32);
							let t113 = cne_r(x30, t112);
							let t114 = t103 & t113;
							if any(&t114) {
								let t115: R<2>;
								let t116 = bits(&t114);
								if t116.count_ones() <= 2 {
									let t117 = words2(x32);
									let mut t118 = [0u32; 8];
									let mut t119 = t116;
									while t119 != 0 {
										let j = t119.trailing_zeros() as usize;
										t119 &= t119 - 1;
										let t120 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t117[j]);
										t118[j] = t120;
									}
									t115 = regs2(t118);
								} else {
									t115 = i0fa3f854973ec0ad(l, lid0, t114, x16, x32);
								}
								let t121 = x30 + t115;
								x30 = bsl_r(t114, t121, x30);
								let t122: R<2>;
								let t123 = bits(&t114);
								if t123.count_ones() <= 2 {
									let t124 = words2(x32);
									let mut t125 = [0u32; 8];
									let mut t126 = t123;
									while t126 != 0 {
										let j = t126.trailing_zeros() as usize;
										t126 &= t126 - 1;
										let t127 = i6549bc509e090438(l, lid0, splat(u32::MAX), x16, t124[j]);
										t125[j] = t127;
									}
									t122 = regs2(t125);
								} else {
									t122 = i0fa3f854973ec0ad(l, lid0, t114, x16, x32);
								}
								let t128: R<2> = lo(t122);
								let t129 = x21 + cat_w(t128, Z2);
								x21 = bsl_w(t114, t129, x21);
							}
						}
						let t130 = t80 & live;
						let t131 = x31;
						x31 = x31.wrapping_add(1u32);
					}
				}
				let t132 = t39 & live;
				let t133 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			x33 = 0u32;
			let mut t134 = live;
			loop {
				let t135 = splat(if x33 < x19 { u32::MAX } else { 0 });
				t134 = t134 & t135;
				if !any(&t134) { break; }
				let mut t136 = Z2;
				let t137: R<2>;
				let t138 = bits(&t134);
				if t138.count_ones() <= 2 {
					let mut t139 = [0u32; 8];
					let mut t140 = t138;
					while t140 != 0 {
						let j = t140.trailing_zeros() as usize;
						t140 &= t140 - 1;
						let t141 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x33, x17, x18);
						t139[j] = vgetq_lane_u32::<0>(t141[0]);
					}
					t137 = regs2(t139);
				} else {
					t137 = i343a98448a0b0659(l, lid0, t134, x11, x14, x15, x33, x17, x18);
				}
				let t142 = splat(4294967295u32);
				let t143 = ceq_r(t137, t142);
				let t144 = t134 & !t143;
				let mut t145: R<2> = t143;
				if any(&t144) {
					let t146: R<2>;
					let t147 = bits(&t144);
					if t147.count_ones() <= 2 {
						let mut t148 = [0u32; 8];
						let mut t149 = t147;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x33, x17);
							t148[j] = vgetq_lane_u32::<0>(t150[0]);
						}
						t146 = regs2(t148);
					} else {
						t146 = i6d7f3d010618cda8(l, lid0, t144, x11, x14, x15, x33, x17);
					}
					let t151 = !t146;
					t145 = bsl_r(t144, t151, t145);
				}
				let t152 = t134 & t145;
				if any(&t152) {
					t136 = t136 | t152;
				}
				let t153: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t134[r], live[r]), t136[r])));
				if any(&t153) {
					let t154 = splat(1610612736u32);
					let t155 = t154 | x23;
					let t156: R<2>;
					let t157 = bits(&t153);
					if t157.count_ones() <= 2 {
						let mut t158 = [0u32; 8];
						let mut t159 = t157;
						while t159 != 0 {
							let j = t159.trailing_zeros() as usize;
							t159 &= t159 - 1;
							let t160 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x33, 3u32);
							t158[j] = t160;
						}
						t156 = regs2(t158);
					} else {
						let t161 = i42df9b8a8d868343(l, lid0, t153, x15, x33, 3u32);
						t156 = splat(t161);
					}
					let t162 = words2(t156);
					stj_u32(t153, t155, |j| (x15 as *mut u8).add(t162[j] as usize * 1));
					let t163 = x23;
					x23 = x23 - t153;
				}
				let t164 = t134 & live;
				let t165 = x33;
				x33 = x33.wrapping_add(1u32);
			}
			let t166 = bits(&live);
			if t166 != 0 {
			    let j = 31 - t166.leading_zeros() as usize;
			    (x24.wrapping_add(320usize) as *mut u32).write_unaligned(words2(x23)[j]);
			}
			x34 = 0u32;
			let mut t167 = live;
			loop {
				let t168 = splat(if x34 < 8u32 { u32::MAX } else { 0 });
				t167 = t167 & t168;
				if !any(&t167) { break; }
				let mut t169 = Z2;
				x35 = t11;
				x36 = 0u32;
				loop {
					if !(x36 < x19) { break; }
					let t170: R<2>;
					let t171 = bits(&t167);
					if t171.count_ones() <= 2 {
						let mut t172 = [0u32; 8];
						let mut t173 = t171;
						while t173 != 0 {
							let j = t173.trailing_zeros() as usize;
							t173 &= t173 - 1;
							let t174 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x36, x17, x18);
							t172[j] = vgetq_lane_u32::<0>(t174[0]);
						}
						t170 = regs2(t172);
					} else {
						t170 = i343a98448a0b0659(l, lid0, t167, x11, x14, x15, x36, x17, x18);
					}
					let t175 = splat(x34);
					let t176 = ceq_r(t170, t175);
					let t177 = t167 & t176;
					let mut t178: R<2> = t176;
					if any(&t177) {
						let t179: R<2>;
						let t180 = bits(&t177);
						if t180.count_ones() <= 2 {
							let mut t181 = [0u32; 8];
							let mut t182 = t180;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x36, x17);
								t181[j] = vgetq_lane_u32::<0>(t183[0]);
							}
							t179 = regs2(t181);
						} else {
							t179 = i6d7f3d010618cda8(l, lid0, t177, x11, x14, x15, x36, x17);
						}
						let t184 = !t179;
						t178 = bsl_r(t177, t184, t178);
					}
					let t185 = t167 & t178;
					{
						let t186 = x35;
						x35 = x35 - t185;
					}
					let t187 = x36;
					x36 = x36.wrapping_add(1u32);
				}
				let t188 = ceq_r(x35, t11);
				let t189 = t167 & t188;
				if any(&t189) {
					t169 = t169 | t189;
				}
				let t190: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t167[r], live[r]), t169[r])));
				if any(&t190) {
					let t191: R<4>;
					let t192 = bits(&t190);
					if t192.count_ones() <= 2 {
						let mut t193 = [0u32; 16];
						let mut t194 = t192;
						while t194 != 0 {
							let j = t194.trailing_zeros() as usize;
							t194 &= t194 - 1;
							let t195: u32 = (arg1.wrapping_add((5u32.wrapping_add(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t196 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t195);
							let t197: u64 = t196 as usize as u64;
							t193[j] = t197 as u32;
							t193[8 + j] = (t197 >> 32) as u32;
						}
						t191 = regs4(t193);
					} else {
						let t198: u32 = (arg1.wrapping_add((5u32.wrapping_add(x34) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
						let t199 = if760e5411abc21d8(l, lid0, t190, arg0, t198);
						t191 = splat64(t199 as usize as u64);
					}
					x37 = ifdd8b38b53c3bef1(l, lid0, t190, t191, x35);
					let t200 = splat(4294967295u32);
					let t201 = ceq_r(x37, t200);
					let mut t202 = Z2;
					let t203 = t190 & t201;
					let t204 = t190 & !t201;
					{
						let t205 = splat(268435455u32);
						t202 = bsl_r(t203, t205, t202);
					}
					{
						t202 = bsl_r(t204, x37, t202);
					}
					x38 = t202;
					x39 = 0u32;
					let mut t206 = t190;
					loop {
						let t207 = splat(if x39 < x19 { u32::MAX } else { 0 });
						t206 = t206 & t207;
						if !any(&t206) { break; }
						let mut t208 = Z2;
						let t209: R<2>;
						let t210 = bits(&t206);
						if t210.count_ones() <= 2 {
							let mut t211 = [0u32; 8];
							let mut t212 = t210;
							while t212 != 0 {
								let j = t212.trailing_zeros() as usize;
								t212 &= t212 - 1;
								let t213 = i343a98448a0b0659(l, lid0, splat(u32::MAX), x11, x14, x15, x39, x17, x18);
								t211[j] = vgetq_lane_u32::<0>(t213[0]);
							}
							t209 = regs2(t211);
						} else {
							t209 = i343a98448a0b0659(l, lid0, t206, x11, x14, x15, x39, x17, x18);
						}
						let t214 = splat(x34);
						let t215 = cne_r(t209, t214);
						let t216 = t206 & !t215;
						let mut t217: R<2> = t215;
						if any(&t216) {
							let t218: R<2>;
							let t219 = bits(&t216);
							if t219.count_ones() <= 2 {
								let mut t220 = [0u32; 8];
								let mut t221 = t219;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i6d7f3d010618cda8(l, lid0, splat(u32::MAX), x11, x14, x15, x39, x17);
									t220[j] = vgetq_lane_u32::<0>(t222[0]);
								}
								t218 = regs2(t220);
							} else {
								t218 = i6d7f3d010618cda8(l, lid0, t216, x11, x14, x15, x39, x17);
							}
							t217 = bsl_r(t216, t218, t217);
						}
						let t223 = t206 & t217;
						if any(&t223) {
							t208 = t208 | t223;
						}
						let t224: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t206[r], live[r]), t208[r])));
						if any(&t224) {
							let t225 = splat(1610612736u32);
							let t226 = t225 | x38;
							let t227: R<2>;
							let t228 = bits(&t224);
							if t228.count_ones() <= 2 {
								let mut t229 = [0u32; 8];
								let mut t230 = t228;
								while t230 != 0 {
									let j = t230.trailing_zeros() as usize;
									t230 &= t230 - 1;
									let t231 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x15, x39, 3u32);
									t229[j] = t231;
								}
								t227 = regs2(t229);
							} else {
								let t232 = i42df9b8a8d868343(l, lid0, t224, x15, x39, 3u32);
								t227 = splat(t232);
							}
							let t233 = words2(t227);
							stj_u32(t224, t226, |j| (x15 as *mut u8).add(t233[j] as usize * 1));
							let t234 = splat(268435455u32);
							let t235 = cne_r(x38, t234);
							let t236 = t224 & t235;
							{
								let t237 = x38;
								x38 = x38 - t236;
								let t238 = x21 + splat64(1u64);
								let t239 = x21;
								x21 = bsl_w(t236, t238, x21);
							}
						}
						let t240 = t206 & live;
						let t241 = x39;
						x39 = x39.wrapping_add(1u32);
					}
				}
				let t242 = t167 & live;
				let t243 = x34;
				x34 = x34.wrapping_add(1u32);
			}
			let t244 = splat64((x24.wrapping_add(344usize) as *const u64).read_unaligned()) + x21;
			let t245 = words4(t244);
			let t246 = bits(&live);
			if t246 != 0 { let j = 31 - t246.leading_zeros() as usize; (x24.wrapping_add(344usize) as *mut u64).write_unaligned((t245[8 + j] as u64) << 32 | t245[j] as u64); }
		}
	}
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i1275bdad5497d17b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i94ae6830d83cf4b2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i94ae6830d83cf4b2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `probe_cmp`.
pub(super) unsafe fn i127c1a5a88677cf8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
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
		x5 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i78b4390185000550(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i95408792bd69b80d(l, lid0, t0, x0, x4);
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

/// `wv_held_at`.
pub(super) unsafe fn i127ec067b607d1ae(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: R<2>, x8: R<2>) -> R<2> {
	let mut x10 = [[0u8; 184]; 8];
	let mut x13: u32 = 0;
	let [mut x9, mut x11, mut x12] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x9 = icbe997ebadc373c4(l, lid0, live, t0, x7);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x8, t1);
	let t3 = live & t2;
	{
		res = bsl_r(t3, t1, res);
		live = live & !t3;
	}
	if any(&live) {
		let t4 = splat64(arg0 as usize as u64);
		let t5 = id8454b1d175a0c9b(l, lid0, live, t4, x8);
		let t6 = words2(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *mut u8, 184); } }
		let t7 = splat(2u32);
		let t8 = clt_r(x9, t7);
		let mut t9 = Z2;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_r(t10, x9, t9);
		}
		{
			t9 = bsl_r(t11, t7, t9);
		}
		let t12 = iota(0u32);
		let t13 = words2(t12);
		stj_u32(live, t9, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(132u64 as usize) as *mut u8).add(t13[j] as usize * 184));
		let t14 = splat64(1u64.wrapping_shl(4u64 as u32));
		let t15 = words2(t12);
		stj_u64(live, t14, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t15[j] as usize * 184));
		let t16 = Z2;
		let t17 = cgt_r(x9, t16);
		let t18 = live & t17;
		if any(&t18) {
			let t19 = iota(x6);
			let t20 = i4c1679b238ba9993(l, lid0, t18, arg0, x1, x2, x3, x4, x5, t19, x7, 0u32);
			let t21 = words2(t12);
			stj_u64(t18, t20, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t21[j] as usize * 184));
		}
		let t22 = splat(1u32);
		let t23 = cgt_r(x9, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = iota(x6);
			let t26 = i4c1679b238ba9993(l, lid0, t24, arg0, x1, x2, x3, x4, x5, t25, x7, 1u32);
			let t27 = words2(t12);
			stj_u64(t24, t26, |j| ((x10.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t27[j] as usize * 184));
		}
		x11 = i548dc5770f533e4d(l, lid0, live, x10.as_mut_ptr() as *const u8, 0u32);
		let mut t28 = live;
		loop {
			let t29 = cne_r(x11, t1);
			t28 = t28 & t29;
			if !any(&t28) { break; }
			x12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x13 = 2u32;
			let mut t30 = t28;
			loop {
				let t31 = splat(x13);
				let t32 = clt_r(t31, x9);
				let t33 = t32 & x12;
				t30 = t30 & t33;
				if !any(&t30) { break; }
				let t34 = splat64(arg0 as usize as u64);
				let t35 = splat(x13);
				let t36 = ia4c7ba2e38eb0621(l, lid0, t30, t34, x8, x11, t35);
				let t37 = iota(x6);
				let t38 = i4c1679b238ba9993(l, lid0, t30, arg0, x1, x2, x3, x4, x5, t37, x7, x13);
				let t39 = eq64(t36, t38);
				x12 = bsl_r(t30, t39, x12);
				let t40 = t30 & live;
				let t41 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			let t42 = t28 & x12;
			{
				res = bsl_r(t42, x11, res);
				live = live & !t42;
			}
			let t43 = t28 & live;
			x11 = i548dc5770f533e4d(l, lid0, t43, x10.as_mut_ptr() as *const u8, 0u32);
			t28 = t28 & live;
		}
		if any(&live) {
			res = bsl_r(live, t1, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_xpasses_more`.
pub(super) unsafe fn i1294b4a702b6d718(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i967e50dd4d3dab34(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i09079509f58307b1(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i506ec0c0a150216d(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `rr_text`.
pub(super) unsafe fn i12a47b229aff6a48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z2;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ia509dae4e5390207(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_12 = i311ec5eee0046483(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = words2(x2_8);
	let t3 = words2(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `house_hash_items_inner`.
pub(super) unsafe fn i12fdeff152473ef0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i89e4729458b60a54(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i89e4729458b60a54(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_sk`.
pub(super) unsafe fn i13051206617fb895(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(2u32);
	res = ib22974c45b223b2c(l, lid0, live, t0, t1, x1, t2);
	return res;
}

/// `docs_of_docs_of_inner`.
pub(super) unsafe fn i1319613733ffb952(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<2>; 3] = [Z2; 3];
	let mut x26: [R<2>; 3] = [Z2; 3];
	let mut x27: [R<2>; 3] = [Z2; 3];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: u32 = 0;
	let mut x15_12: u32 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x32, mut x30_0, mut x30_4] = [Z2; 6];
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_0 = (arg2 as *const u64).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x15_12 = (arg2.wrapping_add(12) as *const u32).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = x15_0 as u32;
	let t15 = Z2;
	x19 = t15;
	x20 = ib982d6185cf64269(l, lid0, splat(u32::MAX), x16);
	x21 = 4294967295u32;
	x22 = 0u32;
	x23 = 0u32;
	loop {
		if !(x23 < x20) { break; }
		x24 = x9.wrapping_add(x23);
		let t16 = iota(x24);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		let mut t19: R<2> = t18;
		if any(&t18) {
			let t20: R<2>;
			let t21 = bits(&t18);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32));
					t22[j] = t24 as u32;
				}
				t20 = regs2(t22);
			} else {
				let t25 = splat64(x16 as usize as u64);
				t20 = i3a9a1e2bf6fa96be(l, lid0, t18, t25, t16);
			}
			let t26 = splat(0i32 as u32);
			let t27: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t20[r]), vreinterpretq_s32_u32(t26[r]))));
			t19 = bsl_r(t18, t27, t19);
		}
		x28 = t19;
		x29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		if any(&x28) {
			let t28 = i6f68ecb412ccaca3(l, lid0, x28, arg0, x18, x16, t16, x15_12, &mut x25);
			x29 = bsl_r(x28, t28, x29);
			let t29 = i6f68ecb412ccaca3(l, lid0, x28, arg0, x18, x16, t16, x15_16, &mut x26);
			let t30 = t29 & x29;
			x29 = bsl_r(x28, t30, x29);
			let t31 = i6f68ecb412ccaca3(l, lid0, x28, arg0, x18, x16, t16, x15_20, &mut x27);
			let t32 = t31 & x29;
			x29 = bsl_r(x28, t32, x29);
		}
		let mut t33 = Z2;
		let t34 = !x29;
		{
			let t35 = splat(1u32);
			t33 = bsl_r(x29, t35, t33);
		}
		{
			t33 = bsl_r(t34, t15, t33);
		}
		let t36 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t33, x9, x10, arg8);
		let t37 = iota(0u32);
		x30_0 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 8);
		x30_4 = ld_u32((t36.as_ptr() as *const u8).wrapping_add(4) as *const u8, t37, 8);
		let t38 = !x29;
		let t39 = x28 & t38;
		let mut t40 = Z2;
		let t41 = !t39;
		{
			t40 = bsl_r(t39, t16, t40);
		}
		{
			let t42 = splat(4294967295u32);
			t40 = bsl_r(t41, t42, t40);
		}
		x31 = i2e0b654f51d69200(l, lid0, splat(u32::MAX), t40, x9, x10, arg8);
		let t43: u32;
		if ((x31) < (x21)) {
			t43 = x31;
		} else {
			t43 = x21;
		}
		x21 = t43;
		let mut t44 = Z2;
		let t45 = !x29;
		{
			let t46: R<2> = R(core::array::from_fn(|r| vshlq_u32(x27[2][r], vdupq_n_s32(-3))));
			t44 = bsl_r(x29, t46, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		let t47 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t44, x9, x10, arg8);
		x22 = x22.wrapping_add(t47);
		{
			x32 = x19 + x30_0;
			let t48: R<4>;
			let t49 = bits(&x29);
			if t49.count_ones() <= 2 {
				let mut t50 = [0u32; 16];
				let mut t51 = t49;
				while t51 != 0 {
					let j = t51.trailing_zeros() as usize;
					t51 &= t51 - 1;
					let t52 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x24.wrapping_add(j as u32), x15_8);
					let t53: u64 = t52 as u64;
					t50[j] = t53 as u32;
					t50[8 + j] = (t53 >> 32) as u32;
				}
				t48 = regs4(t50);
			} else {
				let t54 = splat64(x16 as usize as u64);
				let t55 = splat(x15_8);
				t48 = i1c5ec8f209decd30(l, lid0, x29, t54, t16, t55);
			}
			let t56 = splat(8u32);
			let t57 = t56 * x32;
			let t58 = t57 + t15;
			let t59 = t56 * t58;
			let t60 = splat(352u32);
			let t61 = t60 + t59;
			let t62 = words2(t61);
			stj_u64(x29, t48, |j| (x17 as *mut u8).add(t62[j] as usize * 1));
			let t63 = t56 * x32;
			let t64 = splat(1u32);
			let t65 = t63 + t64;
			let t66 = t56 * t65;
			let t67 = t60 + t66;
			let t68: R<2> = lo(x25[0]);
			let t69 = cat_w(t68, Z2);
			let t70 = words2(t67);
			stj_u64(x29, t69, |j| (x17 as *mut u8).add(t70[j] as usize * 1));
			let t71 = t56 * x32;
			let t72 = splat(2u32);
			let t73 = t71 + t72;
			let t74 = t56 * t73;
			let t75 = t60 + t74;
			let t76: R<2> = lo(x26[0]);
			let t77 = cat_w(t76, Z2);
			let t78 = words2(t75);
			stj_u64(x29, t77, |j| (x17 as *mut u8).add(t78[j] as usize * 1));
			let t79 = t56 * x32;
			let t80 = splat(3u32);
			let t81 = t79 + t80;
			let t82 = t56 * t81;
			let t83 = t60 + t82;
			let t84: R<2> = lo(x27[0]);
			let t85 = cat_w(t84, Z2);
			let t86 = words2(t83);
			stj_u64(x29, t85, |j| (x17 as *mut u8).add(t86[j] as usize * 1));
			let t87 = t56 * x32;
			let t88 = splat(4u32);
			let t89 = t87 + t88;
			let t90 = t56 * t89;
			let t91 = t60 + t90;
			let t92: R<2> = lo(x25[1]);
			let t93 = cat_w(t92, Z2);
			let t94 = words2(t91);
			stj_u64(x29, t93, |j| (x17 as *mut u8).add(t94[j] as usize * 1));
			let t95 = t56 * x32;
			let t96 = splat(5u32);
			let t97 = t95 + t96;
			let t98 = t56 * t97;
			let t99 = t60 + t98;
			let t100: R<2> = lo(x25[2]);
			let t101 = cat_w(t100, Z2);
			let t102 = words2(t99);
			stj_u64(x29, t101, |j| (x17 as *mut u8).add(t102[j] as usize * 1));
			let t103 = t56 * x32;
			let t104 = splat(6u32);
			let t105 = t103 + t104;
			let t106 = t56 * t105;
			let t107 = t60 + t106;
			let t108: R<2> = lo(x26[1]);
			let t109 = cat_w(t108, Z2);
			let t110 = words2(t107);
			stj_u64(x29, t109, |j| (x17 as *mut u8).add(t110[j] as usize * 1));
			let t111 = t56 * x32;
			let t112 = splat(7u32);
			let t113 = t111 + t112;
			let t114 = t56 * t113;
			let t115 = t60 + t114;
			let t116: R<2> = lo(x26[2]);
			let t117 = cat_w(t116, Z2);
			let t118 = words2(t115);
			stj_u64(x29, t117, |j| (x17 as *mut u8).add(t118[j] as usize * 1));
		}
		x19 = x19 + x30_4;
		x23 = x23.wrapping_add(x10);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
		return;
	} else {
		let t119 = iota(x9);
		let t120 = cne_r(t119, t15);
		let t121 = live & t120;
		{
			live = live & !t121;
		}
		if any(&live) {
			let t122: R<4>;
			if ((x21) != (4294967295u32)) {
				let t123: R<4>;
				let t124 = bits(&live);
				let mut t125 = [0u32; 16];
				let mut t126 = t124;
				while t126 != 0 {
					let j = t126.trailing_zeros() as usize;
					t126 &= t126 - 1;
					let t127 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), x16, x21, x15_8);
					let t128: u64 = t127 as u64;
					t125[j] = t128 as u32;
					t125[8 + j] = (t128 >> 32) as u32;
				}
				t123 = regs4(t125);
				t122 = t123;
			} else {
				t122 = splat64((9223372036854775808u64 as i64) as u64);
			}
			let t129 = words4(t122);
			let t130 = bits(&live);
			if t130 != 0 { let j = 31 - t130.leading_zeros() as usize; (x17.wrapping_add(336usize) as *mut i64).write_unaligned(((t129[8 + j] as u64) << 32 | t129[j] as u64) as i64); }
			let t131 = bits(&live);
			let t132 = words2(x19);
			let mut t133 = t131;
			while t133 != 0 {
				let j = t133.trailing_zeros() as usize;
				t133 &= t133 - 1;
				ie0bf86c1849e04e2(l, lid0, x17, t132[j]);
			}
			(x17.wrapping_add(344usize) as *mut u64).write_unaligned(x22 as u64);
			let t134 = splat(64u32);
			let t135 = t134 * x19;
			let t136 = splat(32u32);
			let t137 = t136 + t135;
			let t138 = bits(&live);
			if t138 != 0 {
			    let j = 31 - t138.leading_zeros() as usize;
			    (arg5.wrapping_add(94u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t137)[j]);
			}
		}
	}
}

/// `cache_order`.
#[inline]
pub(super) unsafe fn i131a5e37e2071bfb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8) -> u32 {
    let a0: u32 = (x2.wrapping_add(96usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, a0, x2.wrapping_add(80usize));
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_ranges`.
pub(super) unsafe fn i135d85f188c0fbce(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut x9: u32 = 0;
	let mut x10: i64 = 0;
	let mut x11: i64 = 0;
	let mut x12: u32 = 0;
	let mut live = splat(u32::MAX);
	x4 = 0u32;
	x5 = x3;
	x6 = 0u32;
	loop {
		if !(x5 >= (x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x6 = x6.wrapping_add((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
		x5 = x5.wrapping_sub((x2.wrapping_add(12usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = x6.wrapping_add(x5.wrapping_mul((x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()));
	x7 = 9223372036854775807i64;
	x8 = (-9223372036854775807i64).wrapping_sub(1i64);
	x9 = 0u32;
	loop {
		if !(x9 < (x2.wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) { break; }
		x10 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))) as u64) as usize) as *const i64).read_unaligned();
		x11 = (a0.wrapping_add((a1.wrapping_add(16u32.wrapping_mul(x6.wrapping_add(x9))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		let t1: i64;
		if ((x10) < (x7)) {
			t1 = x10;
		} else {
			t1 = x7;
		}
		x7 = t1;
		let t2: i64;
		if ((x11) > (x8)) {
			t2 = x11;
		} else {
			t2 = x8;
		}
		x8 = t2;
		let t3 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t4: u32 = (x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(120u32);
	x12 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t4, 8u32);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)) as u64) as usize) as *mut i64).write_unaligned(x7);
	(x0.wrapping_add((x12.wrapping_add(16u32.wrapping_mul(x5)).wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(x8);
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn i1393dba1175f0758(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7239fc26f654a377(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7239fc26f654a377(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_field`.
#[inline]
pub(super) unsafe fn i13b170812632ec14(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0d21aa6378918d48(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `sk_few_add`.
pub(super) unsafe fn i13bfcce8758bdb49(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = eq64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t3 = t0 & t2;
		if any(&t3) {
			if any(&t3) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2)); }
			let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t3, t4, res);
			live = live & !t3;
		}
		let t5 = t0 & live;
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		if (((x0.wrapping_add(16usize) as *const u64).read_unaligned()) == (64u64)) {
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t7, res);
			live = live & !live;
		}
		if any(&live) {
			let t8 = words4(x1);
			let t9 = bits(&live);
			if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
			if any(&live) { (x0.wrapping_add(1360usize).wrapping_add((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2); }
			let t10 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
			if any(&live) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned((x0.wrapping_add(16usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			let t11 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t11, res);
			live = live & !live;
		}
	}
	res
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `wave_source_scan_items_n`.
#[inline]
pub(super) unsafe fn i142b16e2015acf60(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

/// `semi_change_header_inner`.
pub(super) unsafe fn i148d731f91f8796d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32);
			i73421e08a0bddd8a(l, lid0, live, t11, t12);
			let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(56usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t15.wrapping_add(344usize) as *mut u32).write_unaligned(1u32);
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t16.wrapping_add(348usize) as *mut u32).write_unaligned(0u32);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t17.wrapping_add(352usize) as *mut u32).write_unaligned(0u32);
			let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t18.wrapping_add(356usize) as *mut u32).write_unaligned(0u32);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t19.wrapping_add(360usize) as *mut u32).write_unaligned(0u32);
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t20.wrapping_add(364usize) as *mut u32).write_unaligned(0u32);
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t21.wrapping_add(368usize) as *mut u32).write_unaligned(0u32);
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t22.wrapping_add(372usize) as *mut u32).write_unaligned(0u32);
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t23.wrapping_add(376usize) as *mut u32).write_unaligned(0u32);
			let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t24.wrapping_add(380usize) as *mut u32).write_unaligned(0u32);
			let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t25.wrapping_add(384usize) as *mut u32).write_unaligned(0u32);
			let t26 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t26.wrapping_add(388usize) as *mut u32).write_unaligned(0u32);
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t27.wrapping_add(392usize) as *mut u32).write_unaligned(0u32);
			let t28 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t28.wrapping_add(396usize) as *mut u32).write_unaligned(0u32);
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t29.wrapping_add(400usize) as *mut u32).write_unaligned(0u32);
			let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t30.wrapping_add(404usize) as *mut u32).write_unaligned(0u32);
			let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t31.wrapping_add(408usize) as *mut u32).write_unaligned(0u32);
			let t32 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t32.wrapping_add(412usize) as *mut u32).write_unaligned(0u32);
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t33.wrapping_add(416usize) as *mut u32).write_unaligned(0u32);
			let t34 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t34.wrapping_add(420usize) as *mut u32).write_unaligned(0u32);
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t35.wrapping_add(424usize) as *mut u32).write_unaligned(0u32);
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t36.wrapping_add(428usize) as *mut u32).write_unaligned(0u32);
			let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t37.wrapping_add(432usize) as *mut u32).write_unaligned(0u32);
			let t38 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t38.wrapping_add(436usize) as *mut u32).write_unaligned(0u32);
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t39.wrapping_add(440usize) as *mut u32).write_unaligned(0u32);
			let t40 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t40.wrapping_add(444usize) as *mut u32).write_unaligned(0u32);
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t41.wrapping_add(448usize) as *mut u32).write_unaligned(0u32);
			let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t42.wrapping_add(452usize) as *mut u32).write_unaligned(0u32);
			let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t43.wrapping_add(456usize) as *mut u32).write_unaligned(0u32);
			let t44 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t44.wrapping_add(460usize) as *mut u32).write_unaligned(0u32);
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t45.wrapping_add(464usize) as *mut u32).write_unaligned(0u32);
			let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t46.wrapping_add(468usize) as *mut u32).write_unaligned(0u32);
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t48 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t47, (t48.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `chains_place_inner`.
pub(super) unsafe fn i14d2d41794694dbf(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x13, mut x14, mut x15, mut x18] = [Z2; 4];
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
		let t11 = iad38485758c57298(l, lid0, live, arg0, arg2);
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t12 = ix_on(live, x13);
		x14 = ld_u32(x12 as *const u8, t12, 1);
		let t13 = splat(4u32);
		let t14 = x13 + t13;
		let t15 = ix_on(live, t14);
		x15 = ld_u32(x12 as *const u8, t15, 1);
		x16 = (x12.wrapping_add(488usize) as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t16 = live;
		loop {
			let t17 = splat(x17);
			let t18 = clt_r(t17, x15);
			t16 = t16 & t18;
			if !any(&t16) { break; }
			let t19 = splat(x17);
			let t20 = x14 + t19;
			let t21 = t13 * t20;
			let t22 = splat(x16);
			let t23 = t22 + t21;
			let t24 = ix_on(t16, t23);
			let t25 = ld_u32(x12 as *const u8, t24, 1);
			x18 = i8445570b06ca46e4(l, lid0, t16, t11.as_ptr(), x12, x10, x17, t25);
			let t26 = Z2;
			let t27 = cne_r(x18, t26);
			let t28 = t16 & t27;
			if any(&t28) {
				let t29 = splat(12u32);
				let t30 = x13 + t29;
				let t31 = words2(t30);
				stj_u32(t28, x18, |j| (x12 as *mut u8).add(t31[j] as usize * 1));
				live = live & !t28;
			}
			let t32 = t16 & live;
			let t33 = x17;
			x17 = x17.wrapping_add(1u32);
			t16 = t16 & live;
		}
	}
}

/// `merge_xpasses_again_inner`.
pub(super) unsafe fn i15551e0ef69f408d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12 = t6 & live;
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<2>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = i1294b4a702b6d718(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = regs2(t17);
					x10 = t15;
					let mut t24 = Z2;
					let t25 = live & x10;
					let t26 = live & !x10;
					{
						let t27 = splat(1u32);
						t24 = bsl_r(t25, t27, t24);
					}
					{
						t24 = bsl_r(t26, t1, t24);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t24)[j]);
					}
					let t29 = x10 & live;
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z2;
					let t31 = live & x10;
					let t32 = live & !x10;
					if any(&t31) {
						let t33: R<2>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = ic0e2767d3fb49752(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ic0e2767d3fb49752(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = bsl_r(t31, t33, t30);
					}
					{
						t30 = bsl_r(t32, t1, t30);
					}
					let t47 = bits(&live);
					let t48 = words2(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `rel_start`.
#[inline]
pub(super) unsafe fn i155e2e3d3c310fd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_retracted`.
pub(super) unsafe fn i15977327d495fac4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32 = (x1.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x2).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
	x4 = i4e5e03d51a50f3d7(l, lid0, live, x0, t0, 4u32);
	let mut t1: bool = (x1.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned() == 0u32;
	if t1 {
		t1 = x4 != 4294967295u32;
	}
	let mut t2: bool = t1;
	if t2 {
		t2 = x4.checked_div(8u32).unwrap_or(0) == x3;
	}
	let t3: u32;
	if t2 {
		t3 = x4.checked_rem(8u32).unwrap_or(0);
	} else {
		t3 = 4294967295u32;
	}
	res = t3;
	return res;
}

/// `enc_dict_limit`.
pub(super) unsafe fn i15a3dc5b36c3c512(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a3: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	if a0 {
		res = 0u64;
		return res;
	}
	x1 = 0u64;
	x2 = 1u32;
	't0: loop {
		let t1: u32;
		if ((a1) < (32u32)) {
			t1 = a1;
		} else {
			t1 = 32u32;
		}
		if !(x2 < t1) { break; }
		't2: {
			x3 = ic5274842bcb4f6c2(l, lid0, live, a2 as u64, x2);
			if ((x3) >= (a3)) {
				break 't2;
			}
			x4 = a3.wrapping_sub(x3).wrapping_sub(1u64).wrapping_mul(64u64).checked_div(a1 as u64).unwrap_or(0);
			x5 = 1u64.wrapping_shl((x2 as u64) as u32);
			let t3: u64;
			if ((x5) < (x4)) {
				t3 = x5;
			} else {
				t3 = x4;
			}
			x4 = t3;
			let t4: u64;
			if ((x4) > (x1)) {
				t4 = x4;
			} else {
				t4 = x1;
			}
			x1 = t4;
		}
		let t5 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `i128_sub`.
pub(super) unsafe fn i15aca34bda10e412(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x1 as *const u64).read_unaligned();
    let a2: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a3: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
	let mut x2_0: u64 = 0;
	let mut x2_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x2_0 = a0.wrapping_sub(a1);
	let t0: u32;
	if ((a0) < (a1)) {
		t0 = 1u32;
	} else {
		t0 = 0u32;
	}
	x2_8 = (a2 as u64).wrapping_sub(a3 as u64).wrapping_sub(t0 as u64) as i64;
	let mut t1 = [0u8; 16];
	(t1.as_mut_ptr().add(0) as *mut u64).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut i64).write_unaligned(x2_8);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn i161373bd3143aea4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ife95bd700a92d74f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ife95bd700a92d74f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_mode`.
pub(super) unsafe fn i16609a38401722cc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let [mut x11, mut x12] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat64(x0 as usize as u64);
	x6 = i64766a7a4af7cd88(l, lid0, live, t0, x5);
	x7 = i8f20f1e01d651a90(l, lid0, live, x1);
	let t1 = Z2;
	x8 = ia1359a0fdae0f49b(l, lid0, live, x5, t1);
	let t2 = splat64(x0 as usize as u64);
	let t3 = i6fc59f1b4ef46230(l, lid0, live, t2, x8);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<4>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words4(x1);
			let t9 = words4(x2);
			let t10 = words2(x8);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
			}
			t6 = regs4(t11);
		} else {
			let t14 = iota(x4);
			t6 = i93e420f144ec6cbe(l, lid0, t4, x0, x1, x2, x3, t14, x8);
		}
		let t15 = ne64(t6, x2);
		t5 = bsl_r(t4, t15, t5);
	}
	let t16 = live & t5;
	{
		let t17 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = bsl_w(t16, t17, res);
		live = live & !t16;
	}
	if any(&live) {
		let t18 = splat(6u32);
		let t19 = ceq_r(x6, t18);
		let t20 = live & t19;
		{
			let t21 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = bsl_w(t20, t21, res);
			live = live & !t20;
		}
		if any(&live) {
			let t22 = splat(2u32);
			let t23 = ceq_r(x6, t22);
			let mut t24 = Z2;
			let t25 = live & t23;
			let t26 = live & !t23;
			{
				let t27 = splat(3u32);
				t24 = bsl_r(t25, t27, t24);
			}
			{
				let t28 = splat(3u32);
				let t29 = ceq_r(x6, t28);
				let mut t30 = Z2;
				let t31 = t26 & t29;
				let t32 = t26 & !t29;
				{
					t30 = bsl_r(t31, t22, t30);
				}
				{
					let t33 = splat(1u32);
					t30 = bsl_r(t32, t33, t30);
				}
				t24 = bsl_r(t26, t30, t24);
			}
			let t34: R<2>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = words2(x5);
				let t37 = words2(t24);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i810d499c41928af9(l, lid0, splat(u32::MAX), t36[j], t37[j]);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				t34 = ia1359a0fdae0f49b(l, lid0, live, x5, t24);
			}
			x9 = t34;
			let t41: R<2>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = words2(x5);
				let mut t44 = [0u32; 8];
				let mut t45 = t42;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i810d499c41928af9(l, lid0, splat(u32::MAX), t43[j], 1u32);
					t44[j] = t46;
				}
				t41 = regs2(t44);
			} else {
				let t47 = splat(1u32);
				t41 = ia1359a0fdae0f49b(l, lid0, live, x5, t47);
			}
			x10 = t41;
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = words2(x9);
				let mut t51 = [0u32; 8];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t50[j]);
					t51[j] = if t53 { u32::MAX } else { 0 };
				}
				t48 = regs2(t51);
			} else {
				let t54 = splat64(x0 as usize as u64);
				t48 = i6fc59f1b4ef46230(l, lid0, live, t54, x9);
			}
			let t55 = live & t48;
			if any(&t55) {
				let t56: R<4>;
				let t57 = bits(&t55);
				if t57.count_ones() <= 2 {
					let t58 = words4(x1);
					let t59 = words4(x2);
					let t60 = words2(x9);
					let mut t61 = [0u32; 16];
					let mut t62 = t57;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t60[j]);
						t61[j] = vgetq_lane_u32::<0>(t63[0]);
						t61[8 + j] = vgetq_lane_u32::<0>(t63[2]);
					}
					t56 = regs4(t61);
				} else {
					let t64 = iota(x4);
					t56 = i93e420f144ec6cbe(l, lid0, t55, x0, x1, x2, x3, t64, x9);
				}
				x11 = t56;
				let t65 = lt64s(x11, splat64(0i64 as u64));
				let t66: R<2> = lo(x7);
				let t67 = ge64s(x11, cat_w(t66, Z2));
				let t68 = t65 | t67;
				let t69 = t55 & t68;
				{
					let t70 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = bsl_w(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t55 & live;
				if any(&t71) {
					let t72 = splat64(1u64.wrapping_shl(32u64 as u32)) | x11;
					res = bsl_w(t71, t72, res);
					live = live & !t71;
				}
			}
			if any(&live) {
				let t73 = ceq_r(x6, t22);
				let t74 = splat(3u32);
				let t75 = ceq_r(x6, t74);
				let t76 = t73 | t75;
				let t77 = live & t76;
				let mut t78: R<2> = t76;
				if any(&t77) {
					let t79: R<2>;
					let t80 = bits(&t77);
					if t80.count_ones() <= 2 {
						let t81 = words2(x10);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ib45829c242896b34(l, lid0, splat(u32::MAX), x0, t81[j]);
							t82[j] = if t84 { u32::MAX } else { 0 };
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat64(x0 as usize as u64);
						t79 = i6fc59f1b4ef46230(l, lid0, t77, t85, x10);
					}
					t78 = bsl_r(t77, t79, t78);
				}
				let t86 = live & t78;
				if any(&t86) {
					let t87: R<4>;
					let t88 = bits(&t86);
					if t88.count_ones() <= 2 {
						let t89 = words4(x1);
						let t90 = words4(x2);
						let t91 = words2(x10);
						let mut t92 = [0u32; 16];
						let mut t93 = t88;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = id8ca0cc452a728e2(l, lid0, splat(u32::MAX), x0, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as usize as *const u8, ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64, x3, x4.wrapping_add(j as u32), t91[j]);
							t92[j] = vgetq_lane_u32::<0>(t94[0]);
							t92[8 + j] = vgetq_lane_u32::<0>(t94[2]);
						}
						t87 = regs4(t92);
					} else {
						let t95 = iota(x4);
						t87 = i93e420f144ec6cbe(l, lid0, t86, x0, x1, x2, x3, t95, x10);
					}
					x12 = t87;
					let t96 = lt64s(x12, splat64(0i64 as u64));
					let t97: R<2> = lo(x7);
					let t98 = ge64s(x12, cat_w(t97, Z2));
					let t99 = t96 | t98;
					let t100 = t86 & t99;
					{
						let t101 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = bsl_w(t100, t101, res);
						live = live & !t100;
					}
					let t102 = t86 & live;
					if any(&t102) {
						let t103 = splat64(2u64.wrapping_shl(32u64 as u32)) | x12;
						res = bsl_w(t102, t103, res);
						live = live & !t102;
					}
				}
				if any(&live) {
					let t104 = ceq_r(x7, t1);
					let mut t105 = Z2;
					let t106 = live & t104;
					let t107 = live & !t104;
					{
						t105 = bsl_r(t106, t1, t105);
					}
					{
						t105 = bsl_r(t107, t74, t105);
					}
					let t108: R<2> = lo(t105);
					let t109 = shl64(cat_w(t108, Z2), 32u64 as u32);
					res = bsl_w(live, t109, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `cand_key`.
pub(super) unsafe fn i16aeef15f2c6ede1(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: R<2>, x5: &mut R<4>) -> R<2> {
    let a0: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
	let mut x6 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = clt_r(x4, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	if any(&t3) {
		let t5 = i092ecc3bf3afdf6d(l, lid0, t3, arg0, x1, x4);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(4294967295u32);
		t2 = bsl_r(t4, t6, t2);
	}
	x6 = t2;
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x6, t7);
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = splat(0i32 as u32);
		t9 = bsl_r(t10, t12, t9);
	}
	if any(&t11) {
		let t13 = i857d76cbefa168ef(l, lid0, t11, arg0, x2, x3, x6, &mut (*x5));
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i16b7d9c9376df349(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i05e206807addc872(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i05e206807addc872(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `consolidate_encwords_items_inner`.
pub(super) unsafe fn i1713539ad3a5b4be(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3f26aabacaa483d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3f26aabacaa483d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_place`.
pub(super) unsafe fn i1736b1edbd2b758b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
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
				let t37 = ib02c20a319ea6442(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `delta_wide`.
#[inline]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn i176c03e5c862d92c(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ie6b064f2456bffec(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `refs_header_items_n`.
#[inline]
pub(super) unsafe fn i17c745d6183412e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_owner`.
pub(super) unsafe fn i17e9c53fa921bb74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x1);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(5u32);
		t3 = bsl_r(t4, t6, t3);
	}
	if any(&t5) {
		let t7: R<2>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words2(x1);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = i57573a10148c7564(l, lid0, t5, t13, x1);
		}
		let t14: R<2>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = words2(t7);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = if32a785b3af23fd0(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			t14 = i082896c51fd76e0a(l, lid0, t5, t7);
		}
		t3 = bsl_r(t5, t14, t3);
	}
	res = t3;
	return res;
}

/// `ch_loc`.
#[inline]
pub(super) unsafe fn i1810c14a5cd977f1(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 | x1.wrapping_shl(8u32 as u32)) | x2.wrapping_shl(16u32 as u32);
	return res;
}

/// `part_of`.
pub(super) unsafe fn i183b90caa744ed11(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = i29f65ca31f6a7bd9(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

