//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_gate_gate_inner`.
pub(super) unsafe fn ibc79f2377f77deca(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: bool = false;
	let mut x16: bool = false;
	let mut x17: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x23, mut x24] = [Z2; 5];
	let [mut x13, mut x14, mut x18] = [Z4; 3];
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
		let mut t11 = live;
		let mut t12 = Z2;
		loop {
			let mut t13 = Z2;
			x11 = (arg2.wrapping_add(4usize) as *const u32).read_unaligned();
			x12 = (arg2 as *const u32).read_unaligned();
			let mut t14: bool = x12 == 4u32;
			if !t14 {
				t14 = x12 == 3u32;
			}
			if t14 {
				let t15: R<4>;
				let t16 = bits(&t11);
				if t16.count_ones() <= 2 {
					let mut t17 = [0u32; 16];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t20: u64 = t19 as usize as u64;
						t17[j] = t20 as u32;
						t17[8 + j] = (t20 >> 32) as u32;
					}
					t15 = regs4(t17);
				} else {
					let t21 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t15 = splat64(t21 as usize as u64);
				}
				let t22: R<2>;
				let t23 = bits(&t11);
				if t23.count_ones() <= 2 {
					let t24 = words4(t15);
					let mut t25 = [0u32; 8];
					let mut t26 = t23;
					while t26 != 0 {
						let j = t26.trailing_zeros() as usize;
						t26 &= t26 - 1;
						let t27 = id97af64fc56f8a79(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8);
						t25[j] = t27;
					}
					t22 = regs2(t25);
				} else {
					t22 = i4ced0396fb2023ef(l, lid0, t11, t15);
				}
				let t28 = splat(4u32);
				let t29 = t28 * t22;
				let t30 = splat(384u32);
				let t31 = t30 + t29;
				let t32 = cat_w(lo(t31), Z2);
				let t33 = ic39b5577d2f0ba3d(l, lid0, t11, arg5, 10u32, t32);
				if !(t33) {
					t12 = t12 | t11;
				}
				let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t34) {
					let t35: R<4>;
					let t36 = bits(&t11);
					if t36.count_ones() <= 2 {
						let mut t37 = [0u32; 16];
						let mut t38 = t36;
						while t38 != 0 {
							let j = t38.trailing_zeros() as usize;
							t38 &= t38 - 1;
							let t39 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t40: u64 = t39 as usize as u64;
							t37[j] = t40 as u32;
							t37[8 + j] = (t40 >> 32) as u32;
						}
						t35 = regs4(t37);
					} else {
						let t41 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t35 = splat64(t41 as usize as u64);
					}
					let t42 = t35 + splat64(320u64);
					let t43 = Z2;
					sta_u32(t42, t11, t43);
					if ((x12) == (3u32)) {
						t12 = t12 | t11;
					}
				}
			}
			let t44: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
			if any(&t44) {
				let t45: R<4>;
				let t46 = bits(&t11);
				if t46.count_ones() <= 2 {
					let mut t47 = [0u32; 16];
					let mut t48 = t46;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t50: u64 = t49 as usize as u64;
						t47[j] = t50 as u32;
						t47[8 + j] = (t50 >> 32) as u32;
					}
					t45 = regs4(t47);
				} else {
					let t51 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t45 = splat64(t51 as usize as u64);
				}
				x13 = t45;
				let t52 = addrs_w(x13, t11);
				let t53: R<4>;
				let t54 = bits(&t11);
				if t54.count_ones() <= 2 {
					let mut t55 = [0u32; 16];
					let mut t56 = t54;
					while t56 != 0 {
						let j = t56.trailing_zeros() as usize;
						t56 &= t56 - 1;
						let t57 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t58: u64 = t57 as usize as u64;
						t55[j] = t58 as u32;
						t55[8 + j] = (t58 >> 32) as u32;
					}
					t53 = regs4(t55);
				} else {
					let t59 = if760e5411abc21d8(l, lid0, t11, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t53 = splat64(t59 as usize as u64);
				}
				x14 = t53;
				let t60 = addrs_w(x14, t11);
				let t61 = x14 + splat64(352u64);
				let t62: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
				let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
				let t64 = Z2;
				let t65 = ceq_r(t63, t64);
				let t66 = x14 + splat64(356u64);
				let t67: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
				let t68 = ldj_u32(|j| (t67[j] as *const u8) as *const u8);
				let t69 = cne_r(t68, t64);
				let t70 = t65 | t69;
				let t71 = t70 & t11;
				if any(&t71) {
					t12 = t12 | t11;
				}
				let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
				if any(&t72) {
					let t73 = x14 + splat64(324u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(324u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = cne_r(t75, t64);
					let t77 = t76 & t11;
					if any(&t77) {
						let t78 = x14 + splat64(356u64);
						let t79: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
						let t80 = splat(1u32);
						sta_u32(t78, t11, t80);
						t12 = t12 | t11;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
					if any(&t81) {
						x15 = 0i32 != 0;
						x16 = 0i32 != 0;
						x17 = 0u32;
						't82: loop {
							if !(x17 < 8u32) { break; }
							't83: {
								let t84: R<2>;
								let t85 = bits(&t11);
								if t85.count_ones() <= 2 {
									let t86 = words4(x13);
									let mut t87 = [0u32; 8];
									let mut t88 = t85;
									while t88 != 0 {
										let j = t88.trailing_zeros() as usize;
										t88 &= t88 - 1;
										let t89 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, x11.wrapping_mul(8u32).wrapping_add(x17));
										t87[j] = if t89 { u32::MAX } else { 0 };
									}
									t84 = regs2(t87);
								} else {
									let t90 = splat(x11.wrapping_mul(8u32).wrapping_add(x17));
									t84 = i8012ae76150c141c(l, lid0, t11, x13, t90);
								}
								let t91 = !t84;
								let t92 = t91 & t11;
								if any(&t92) {
									break 't83;
								}
								let t93: R<4>;
								let t94 = bits(&t11);
								if t94.count_ones() <= 2 {
									let mut t95 = [0u32; 16];
									let mut t96 = t94;
									while t96 != 0 {
										let j = t96.trailing_zeros() as usize;
										t96 &= t96 - 1;
										let t97: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
										let t98 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t97);
										let t99: u64 = t98 as usize as u64;
										t95[j] = t99 as u32;
										t95[8 + j] = (t99 >> 32) as u32;
									}
									t93 = regs4(t95);
								} else {
									let t100: u32 = (arg1.wrapping_add((2u32.wrapping_add(x17) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
									let t101 = if760e5411abc21d8(l, lid0, t11, arg0, t100);
									t93 = splat64(t101 as usize as u64);
								}
								x18 = t93;
								let t102 = addrs_w(x18, t11);
								let t103: R<2>;
								let t104 = bits(&t11);
								if t104.count_ones() <= 2 {
									let t105 = words4(x18);
									let mut t106 = [0u32; 8];
									let mut t107 = t104;
									while t107 != 0 {
										let j = t107.trailing_zeros() as usize;
										t107 &= t107 - 1;
										let t108 = idd17666eae9f8eed(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8);
										t106[j] = if t108 { u32::MAX } else { 0 };
									}
									t103 = regs2(t106);
								} else {
									t103 = idf1bf0d3e4699a50(l, lid0, t11, x18);
								}
								x19 = t103;
								let mut t109 = Z2;
								let t110 = t11 & x19;
								let t111 = t11 & !x19;
								if any(&t110) {
									let t112: R<2>;
									let t113 = bits(&t110);
									if t113.count_ones() <= 2 {
										let t114 = words4(x18);
										let mut t115 = [0u32; 8];
										let mut t116 = t113;
										while t116 != 0 {
											let j = t116.trailing_zeros() as usize;
											t116 &= t116 - 1;
											let t117 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8);
											t115[j] = t117;
										}
										t112 = regs2(t115);
									} else {
										t112 = ibac6f3f262721009(l, lid0, t110, x18);
									}
									t109 = bsl_r(t110, t112, t109);
								}
								{
									t109 = bsl_r(t111, t64, t109);
								}
								x20 = t109;
								let mut t118 = Z2;
								let t119 = t11 & x19;
								let t120 = t11 & !x19;
								{
									let t121 = x18 + splat64(340u64);
									let t122: [usize; 8] = core::array::from_fn(|j| t102[j].wrapping_add(340u64 as u64 as usize));
									let t123 = ldj_u32(|j| (t122[j] as *const u8) as *const u8);
									t118 = bsl_r(t119, t123, t118);
								}
								{
									t118 = bsl_r(t120, t64, t118);
								}
								x21 = t118;
								x22 = 384u32.wrapping_add(8u32.wrapping_mul(x17));
								let t124 = x14 + splat64(x22.wrapping_add(4u32) as u64);
								let t125: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
								x23 = ldj_u32(|j| (t125[j] as *const u8) as *const u8);
								let t126 = cgt_r(x21, t64);
								let t127 = t126 & t11;
								if any(&t127) {
									x16 = 1i32 != 0;
								}
								let t128 = cgt_r(x20, x23);
								let t129 = t128 & t11;
								if any(&t129) {
									x15 = 1i32 != 0;
								}
								if ((x12) == (2u32)) {
									let t130 = x14 + splat64(x22 as u64);
									let t131: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22 as u64) as u64 as usize));
									sta_u32(t130, t11, x23);
									let t132 = x14 + splat64(x22.wrapping_add(4u32) as u64);
									let t133: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add((x22.wrapping_add(4u32) as u64) as u64 as usize));
									sta_u32(t132, t11, x20);
								}
							}
							let t134 = x17;
							x17 = x17.wrapping_add(1u32);
						}
						if ((x12) == (2u32)) {
							t12 = t12 | t11;
						}
						let t135: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
						if any(&t135) {
							if x16 {
								let t136 = x14 + splat64(356u64);
								let t137: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
								let t138 = splat(2u32);
								sta_u32(t136, t11, t138);
								t12 = t12 | t11;
							}
							let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
							if any(&t139) {
								let t140 = x14 + splat64(364u64);
								let t141: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
								let t142 = ldj_u32(|j| (t141[j] as *const u8) as *const u8);
								let t143 = splat(1u32);
								let t144 = ceq_r(t142, t143);
								let t145 = t144 & t11;
								if any(&t145) {
									let t146 = x14 + splat64(372u64);
									let t147: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									x24 = ldj_u32(|j| (t147[j] as *const u8) as *const u8);
									let t148 = x14 + splat64(372u64);
									let t149: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(372u64 as u64 as usize));
									sta_u32(t148, t11, t64);
									let t150 = cne_r(x24, t64);
									let t151 = t150 & t11;
									if any(&t151) {
										let t152 = splat(4294967295u32);
										let t153 = t152 - x24;
										let t154 = x14 + splat64(368u64);
										let t155: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(368u64 as u64 as usize));
										sta_u32(t154, t11, t153);
									} else {
										let t156 = x14 + splat64(364u64);
										let t157: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
										let t158 = splat(2u32);
										sta_u32(t156, t11, t158);
									}
								} else {
									let t159 = x14 + splat64(364u64);
									let t160: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(364u64 as u64 as usize));
									sta_u32(t159, t11, t64);
									if !(x15) {
										let t161 = x14 + splat64(356u64);
										let t162: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t161, t11, t143);
										t12 = t12 | t11;
									}
								}
								let t163: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
								if any(&t163) {
									let t164 = x14 + splat64(352u64);
									let t165: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
									let t166 = ldj_u32(|j| (t165[j] as *const u8) as *const u8);
									let t167 = splat(1024u32);
									let t168 = cge_r(t166, t167);
									let t169 = t168 & t11;
									if any(&t169) {
										let t170 = x14 + splat64(356u64);
										let t171: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(356u64 as u64 as usize));
										sta_u32(t170, t11, t143);
										i2329d7a816eb4e40(l, lid0, t11, x14, arg5, 6u32);
										t12 = t12 | t11;
									}
									let t172: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t11[r], live[r]), t12[r]), t13[r])));
									if any(&t172) {
										let t173 = x14 + splat64(352u64);
										let t174: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										let t175 = ldj_u32(|j| (t174[j] as *const u8) as *const u8);
										let t176 = t175 + t143;
										let t177 = x14 + splat64(352u64);
										let t178: [usize; 8] = core::array::from_fn(|j| t60[j].wrapping_add(352u64 as u64 as usize));
										sta_u32(t177, t11, t176);
									}
								}
							}
						}
					}
				}
			}
			t11 = t11 & !t12;
			if any(&t11) {
				let t179 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t11 = t11 & t179;
			}
			if !any(&t11) { break; }
		}
		x25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = 320u32.wrapping_add(4u32.wrapping_mul((arg2.wrapping_add(8usize) as *const u32).read_unaligned()));
		if (((x26).wrapping_add(4u32)) <= ((arg5.wrapping_add((11u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())) {
			let mut t180: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t180 {
				t180 = (x25.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
			}
			let t181: u32;
			if t180 {
				t181 = 1u32;
			} else {
				t181 = 0u32;
			}
			let t182 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(t182.wrapping_add((x26 as u64) as usize) as *mut u32).write_unaligned(t181);
		}
	}
}

/// `r64`.
#[inline]
pub(super) unsafe fn ibcacd1d7ecc3da61(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(63u32);
	let t1 = x0 + t0;
	let t2 = splat(!63u32);
	res = t1 & t2;
	return res;
}

/// `enc_slope`.
pub(super) unsafe fn ibd7d757c3beef502(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: u32) -> i64 {
	let mut x4: bool = false;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if ((x2) < (2u32)) {
		res = 0i64;
		return res;
	}
	let t0 = ic5cb638050d1e405(l, lid0, live, x1);
	let t1 = ic5cb638050d1e405(l, lid0, live, x0);
	let t2 = i15aca34bda10e412(l, lid0, live, t0.as_ptr(), t1.as_ptr());
	x3_0 = (t2.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t2.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x4 = x3_8 < 0i64;
	let t3 = ic5cb638050d1e405(l, lid0, live, 0i64);
	let mut t4 = [0u8; 16];
	(t4.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t4.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t5 = i15aca34bda10e412(l, lid0, live, t3.as_ptr(), t4.as_ptr());
	let mut t6 = [0u8; 16];
	(t6.as_mut_ptr().add(0) as *mut u64).write_unaligned(x3_0);
	(t6.as_mut_ptr().add(8) as *mut i64).write_unaligned(x3_8);
	let t7 = i20c3674eb50ee109(l, lid0, live, x4, t5.as_ptr(), t6.as_ptr());
	x3_0 = (t7.as_ptr() as *const u64).read_unaligned();
	x3_8 = (t7.as_ptr().wrapping_add(8) as *const i64).read_unaligned();
	x5 = x2.wrapping_sub(1u32) as u64;
	x6 = x3_0.wrapping_shl(16u64 as u32);
	x7 = x3_0.wrapping_shr(48u64 as u32);
	x8 = x7.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | x6.wrapping_shr(32u64 as u32);
	x10 = x9.checked_div(x5).unwrap_or(0);
	x8 = x9.checked_rem(x5).unwrap_or(0);
	x9 = x8.wrapping_shl(32u64 as u32) | (x6 & 4294967295u64);
	x11 = x10.wrapping_shl(32u64 as u32) | x9.checked_div(x5).unwrap_or(0);
	let t8: i64;
	if x4 {
		t8 = 0u64.wrapping_sub(x11) as i64;
	} else {
		t8 = x11 as i64;
	}
	res = t8;
	return res;
}

/// `fx_of`.
pub(super) unsafe fn ibd9704073a446717(l: &Launch, lid0: u32, k: R<2>, arg1: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8) -> [u8; 56] {
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x7_8: *const u8 = core::ptr::null();
	let mut x7_16: *const u8 = core::ptr::null();
	let mut x7_24: *const u8 = core::ptr::null();
	let mut x7_32: u32 = 0;
	let mut x7_36: u32 = 0;
	let mut x7_40: u32 = 0;
	let mut x7_44: u32 = 0;
	let mut x7_48: u32 = 0;
	let mut x7_52: u32 = 0;
	let mut live = k;
	let mut res: [u8; 56] = [0u8; 56];
	if !any(&live) { return res; }
	x7_0 = arg1;
	x7_8 = x1;
	x7_16 = x2;
	x7_24 = x6;
	x7_32 = x3;
	x7_36 = x4;
	x7_40 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x7_44 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x7_48 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x7_52 = x5;
	let mut t0 = [0u8; 56];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x7_0);
	(t0.as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x7_8);
	(t0.as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x7_16);
	(t0.as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x7_24);
	(t0.as_mut_ptr().add(32) as *mut u32).write_unaligned(x7_32);
	(t0.as_mut_ptr().add(36) as *mut u32).write_unaligned(x7_36);
	(t0.as_mut_ptr().add(40) as *mut u32).write_unaligned(x7_40);
	(t0.as_mut_ptr().add(44) as *mut u32).write_unaligned(x7_44);
	(t0.as_mut_ptr().add(48) as *mut u32).write_unaligned(x7_48);
	(t0.as_mut_ptr().add(52) as *mut u32).write_unaligned(x7_52);
	res = (t0.as_ptr() as *const [u8; 56]).read_unaligned();
	return res;
}

/// `ch_lower_fn`.
pub(super) unsafe fn ibdbe42d38ef6beff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: &mut R<2>, x8: &mut R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i13051206617fb895(l, lid0, live, x0, x6);
	x10 = i01879d3765351561(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ib22974c45b223b2c(l, lid0, live, t0, t1, x6, t2);
	x12 = icfb3d2082cf714c9(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = iceb4b1819d9a2cd7(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = i94c17951ab2563df(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x16 = t5;
	let t10 = ceq_r(x16, t3);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = Z2;
		let t13 = ceq_r(x12, t12);
		let mut t14 = Z2;
		let t15 = t11 & t13;
		let t16 = t11 & !t13;
		{
			t14 = bsl_r(t15, t12, t14);
		}
		{
			let t17 = splat(1u32);
			let t18 = x12 - t17;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19: R<2>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = words4(x11);
			let t22 = words2(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i5e83029d56976f7c(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = regs2(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = ic12f24430eb3240f(l, lid0, t11, t26, x11, t14);
		}
		let t27 = ceq_r(t19, t3);
		let mut t28 = Z2;
		let t29 = t11 & t27;
		let t30 = t11 & !t27;
		{
			let t31 = splat(10u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(11u32);
			t28 = bsl_r(t30, t32, t28);
		}
		res = bsl_r(t11, t28, res);
		live = live & !t11;
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = x12 - t33;
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ie4851592b68287c0(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = i7a2a502e4940f35d(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i7a8b4ad1ad1316b6(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = regs2(t44);
		} else {
			t41 = i3bfed2004a3b58a6(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z2;
		let t48 = cne_r(x16, t47);
		let t49 = live & t48;
		{
			let t50 = t33 + x16;
			let t51: R<2>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x15);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i657de812c9cb1233(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = i0cdd3a9a31abbbbb(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
			let t60 = splat(255u32);
			let t61 = t59 & t60;
			x19 = bsl_r(t49, t61, x19);
			let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t63 = splat(15u32);
			let t64 = t62 & t63;
			x20 = bsl_r(t49, t64, x20);
			let t65: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))));
			x21 = bsl_r(t49, t65, x21);
			let t66: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			let t67 = t66 & t63;
			let t68: R<2>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = words2(t67);
				let t71 = words2(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = regs2(t72);
			} else {
				t68 = if076ab38a54b64c7(l, lid0, t49, t67, x18);
			}
			x22 = bsl_r(t49, t68, x22);
		}
		let t75 = splat(4u32);
		let t76 = t75 * x3;
		let t77 = x2 + t76;
		let t78 = splat(9u32);
		let t79 = words2(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<2> = lo(x11);
		let t81 = x3 + t33;
		let t82 = t75 * t81;
		let t83 = x2 + t82;
		let t84 = words2(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = x20 + t33;
		let t86 = splat(2u32);
		let t87 = x3 + t86;
		let t88 = t75 * t87;
		let t89 = x2 + t88;
		let t90 = words2(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92 = x3 + t91;
		let t93 = t75 * t92;
		let t94 = x2 + t93;
		let t95 = words2(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<2> = lo(x9);
		let t97 = x3 + t75;
		let t98 = t75 * t97;
		let t99 = x2 + t98;
		let t100 = words2(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<2> = lo(x10);
		let t102 = x3 + t2;
		let t103 = t75 * t102;
		let t104 = x2 + t103;
		let t105 = words2(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107 = x3 + t106;
		let t108 = t75 * t107;
		let t109 = x2 + t108;
		let t110 = words2(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112 = x3 + t111;
		let t113 = t75 * t112;
		let t114 = x2 + t113;
		let t115 = words2(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118 = cle_r(t117, x20);
			t116 = t116 & t118;
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120 = x3 + t119;
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = t120 + t121;
			let t122 = t75 * x27;
			let t123 = x2 + t122;
			let t124 = words2(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126 = ceq_r(t125, x20);
			let mut t127 = Z2;
			let t128 = t116 & t126;
			let t129 = t116 & !t126;
			{
				t127 = bsl_r(t128, t3, t127);
			}
			{
				let t130: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))));
				let t131 = splat(15u32);
				let t132 = t130 & t131;
				t127 = bsl_r(t129, t132, t127);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135 = cne_r(x28, t134);
			let t136 = t116 & t135;
			if any(&t136) {
				let t137 = splat(x26);
				let t138 = ceq_r(t137, x20);
				let mut t139 = Z2;
				let t140 = t136 & t138;
				let t141 = t136 & !t138;
				{
					t139 = bsl_r(t140, x22, t139);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143 = ceq_r(x28, t142);
					let mut t144 = Z2;
					let t145 = t141 & t143;
					let t146 = t141 & !t143;
					{
						t144 = bsl_r(t145, x17, t144);
					}
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x28);
							let t150 = words2(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = regs2(t151);
						} else {
							t147 = if076ab38a54b64c7(l, lid0, t146, x28, x18);
						}
						t144 = bsl_r(t146, t147, t144);
					}
					t139 = bsl_r(t141, t144, t139);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i71c34491d04b3719(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155 = ceq_r(x33, t3);
				let mut t156 = Z2;
				let t157 = t136 & t155;
				let t158 = t136 & !t155;
				{
					t156 = bsl_r(t157, t47, t156);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z2);
					let t160 = ic09a6fd44be45b2f(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = bsl_r(t158, t160, t156);
				}
				x29 = bsl_r(t136, t156, x29);
				let t161 = ceq_r(x33, t3);
				let t162 = t136 & t161;
				{
					x31 = bsl_w(t162, t133, x31);
				}
			}
			let t163 = ceq_r(x29, t33);
			let t164 = t116 & t163;
			if any(&t164) {
				let t165: R<2>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = words2(x2);
					let t168 = words2(x27);
					let t169 = words4(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = regs2(t170);
				} else {
					t165 = i54bcb1da4862f156(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173 = cne_r(x34, t3);
				let t174 = t164 & t173;
				if any(&t174) {
					x29 = bsl_r(t174, t86, x29);
					let t175 = x34 + t33;
					let t176 = t75 * t175;
					let t177 = x2 + t176;
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = bsl_r(t174, t179, x30);
				}
				let t180 = t164 & !t173;
				if any(&t180) {
					let t181 = splat(x26);
					let t182 = ceq_r(t181, x20);
					let t183 = t180 & t182;
					if any(&t183) {
						x24 = bsl_r(t183, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0], x24);
						let t184 = (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] + t33;
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t183, t184, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t185: R<2>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = words2(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = regs2(t188);
						} else {
							let t191 = splat(253u32);
							t185 = ice59b9c68fba87dd(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = bsl_r(t183, t185, x30);
					}
					let t192 = t180 & !t182;
					{
						let t193 = splat(11u32);
						res = bsl_r(t192, t193, res);
						live = live & !t192;
					}
				}
			}
			let t194 = t116 & !t163;
			if any(&t194) {
				let t195 = ceq_r(x29, t106);
				let t196 = t194 & t195;
				if any(&t196) {
					let t197 = splat(x26);
					let t198 = cne_r(t197, x20);
					let t199 = t196 & t198;
					{
						let t200 = splat(11u32);
						res = bsl_r(t199, t200, res);
						live = live & !t199;
					}
				}
				let t201 = t194 & !t195;
				if any(&t201) {
					let t202 = ceq_r(x29, t47);
					let t203 = t201 & t202;
					{
						res = bsl_r(t203, t119, res);
						live = live & !t203;
					}
				}
			}
			let t204 = t116 & live;
			if any(&t204) {
				let t205 = ceq_r(x29, t86);
				let t206 = ceq_r(x29, t75);
				let t207 = t205 | t206;
				let t208 = ceq_r(x29, t2);
				let t209 = t207 | t208;
				let t210 = ceq_r(x29, t111);
				let t211 = t209 | t210;
				let t212 = t204 & t211;
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214 = x25 | t213;
					x25 = bsl_r(t212, t214, x25);
				}
				let t215 = t75 * x27;
				let t216 = x2 + t215;
				let t217 = words2(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = x27 + t33;
				let t219 = t75 * t218;
				let t220 = x2 + t219;
				let t221 = words2(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<2> = lo(x31);
				let t223 = x27 + t86;
				let t224 = t75 * t223;
				let t225 = x2 + t224;
				let t226 = words2(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<2> = lo(t227);
				let t229 = x27 + t91;
				let t230 = t75 * t229;
				let t231 = x2 + t230;
				let t232 = words2(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233 = t116 & live;
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = t116 & live;
		}
		if any(&live) {
			let t235 = x3 + t106;
			let t236 = t75 * t235;
			let t237 = x2 + t236;
			let t238 = words2(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239 = x3 + t111;
			let t240 = t75 * t239;
			let t241 = x2 + t240;
			let t242 = words2(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244 = x3 + t243;
			let t245 = x20 + t33;
			let t246 = t75 * t245;
			let t247 = t244 + t246;
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, t247, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
			res = bsl_r(live, t47, res);
			live = live & !live;
		}
	}
	res
}

/// `drop_parts_drop_inner`.
pub(super) unsafe fn ibddae1269ca54daa(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x18 = [0u8; 5200];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x15_0: u64 = 0;
	let mut x15_8: i64 = 0;
	let [mut x21, mut x24, mut x27, mut x28_0, mut x28_4] = [Z2; 5];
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
	x15_8 = (arg2.wrapping_add(8) as *const i64).read_unaligned();
	x16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = i442181224e1dc581(l, lid0, arg0, x15_0 as u32, x18.as_mut_ptr() as *const u8);
	x20 = i2f8ba3661375c634(l, lid0, x16);
	let t15 = Z2;
	x21 = t15;
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x20);
		let t18 = clt_r(t16, t17);
		if !all(&t18) { break; }
		let t19 = i5b44927bd5e820af(l, lid0, splat(u32::MAX), x16, x22);
		let t20 = i4ab90d71ea33b646(l, lid0, splat(u32::MAX), x18.as_mut_ptr() as *const u8, x19, t19, 0u64 as u64 as usize as *const u8, t15, 0i32);
		x21 = x21 + t20;
		x22 = x22.wrapping_add(x10);
	}
	let mut t21 = live;
	loop {
		let t22 = iota(x22);
		let t23 = splat(x20);
		let t24 = clt_r(t22, t23);
		t21 = t21 & t24;
		if !any(&t21) { break; }
		let t25: R<4>;
		let t26 = bits(&t21);
		if t26.count_ones() <= 2 {
			let mut t27 = [0u32; 16];
			let mut t28 = t26;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic7474d6b40a5db1b(l, lid0, x16, x22.wrapping_add(j as u32));
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t25 = regs4(t27);
		} else {
			t25 = i5b44927bd5e820af(l, lid0, t21, x16, x22);
		}
		let t31 = i4ab90d71ea33b646(l, lid0, t21, x18.as_mut_ptr() as *const u8, x19, t25, 0u64 as u64 as usize as *const u8, t15, 0i32);
		let t32 = x21 + t31;
		x21 = bsl_r(t21, t32, x21);
		let t33 = t21 & live;
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x9, x10, arg8);
	x21 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36 = ceq_r(t35, t15);
		let t37 = live & t36;
		{
			let t38 = splat64(x17 as usize as u64);
			let t39 = ifdd8b38b53c3bef1(l, lid0, t37, t38, x21);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t39)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	if ((x23) == (4294967295u32)) {
		return;
	}
	x25 = 0u32;
	loop {
		if !(x25 < x20) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x20);
		let t43 = clt_r(t41, t42);
		let mut t44 = Z2;
		let t45 = !t43;
		if any(&t43) {
			let t46: R<4>;
			let t47 = bits(&t43);
			if t47.count_ones() <= 2 {
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t51: u64 = t50 as u64;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t46 = regs4(t48);
			} else {
				t46 = i5b44927bd5e820af(l, lid0, t43, x16, x26);
			}
			let t52 = i4ab90d71ea33b646(l, lid0, t43, x18.as_mut_ptr() as *const u8, x19, t46, 0u64 as u64 as usize as *const u8, t15, 0i32);
			t44 = bsl_r(t43, t52, t44);
		}
		{
			t44 = bsl_r(t45, t15, t44);
		}
		x27 = t44;
		let t53 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t54 = iota(0u32);
		x28_0 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t54, 8);
		x28_4 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(4) as *const u8, t54, 8);
		let t55 = cne_r(x27, t15);
		if any(&t55) {
			let t56: R<4>;
			let t57 = bits(&t55);
			if t57.count_ones() <= 2 {
				let mut t58 = [0u32; 16];
				let mut t59 = t57;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					let t60 = ic7474d6b40a5db1b(l, lid0, x16, x26.wrapping_add(j as u32));
					let t61: u64 = t60 as u64;
					t58[j] = t61 as u32;
					t58[8 + j] = (t61 >> 32) as u32;
				}
				t56 = regs4(t58);
			} else {
				t56 = i5b44927bd5e820af(l, lid0, t55, x16, x26);
			}
			let t62 = splat(x23);
			let t63 = t62 + x24;
			let t64 = t63 + x28_0;
			let t65 = i4ab90d71ea33b646(l, lid0, t55, x18.as_mut_ptr() as *const u8, x19, t56, x17, t64, x15_8 as i32);
		}
		x24 = x24 + x28_4;
		x25 = x25.wrapping_add(x10);
	}
}

/// `clif_rel_get`.
pub(super) unsafe fn ibddd6bdb488dd3d3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z2;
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
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = t5 & live;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		't7: loop {
			if !(1i32 != 0) { break; }
			't8: {
				let t9 = splat(8u32);
				let t10 = x10 + t9;
				let t11: R<2> = lo(t10);
				let t12 = x0 + cat_w(t11, Z2);
				x17 = lda_u32(t12, live);
				let t13 = splat(144u32);
				let t14 = x10 + t13;
				let t15: R<2> = lo(t14);
				let t16 = x0 + cat_w(t15, Z2);
				x13 = lda_u64(t16, live);
				let t17 = clt_r(x6, x17);
				x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t17[r])));
				let t18 = ne64(x13, splat64(0u64));
				x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
				let t19 = x18 & x19;
				x20 = R(core::array::from_fn(|r| vandq_u32(t19[r], vdupq_n_u32(255))));
				let t20 = cne_r(x20, t4);
				let t21 = t20 & live;
				if any(&t21) {
					let t22 = splat(4u32);
					let t23 = x10 + t22;
					let t24: R<2> = lo(t23);
					let t25 = x0 + cat_w(t24, Z2);
					x21 = lda_u32(t25, live);
					let t26 = splat(64u32);
					x22 = x21 & t26;
					let t27 = cne_r(x22, t0);
					let mut t28 = Z2;
					let t29 = live & t27;
					let t30 = live & !t27;
					{
						let t31 = splat(x8);
						t28 = bsl_r(t29, t31, t28);
					}
					{
						t28 = bsl_r(t30, x10, t28);
					}
					x23 = t28;
					let t32: R<2> = lo(x13);
					x24 = x23 + t32;
					let t33 = splat(152u32);
					let t34 = x10 + t33;
					let t35: R<2> = lo(t34);
					let t36 = x0 + cat_w(t35, Z2);
					x25 = lda_u64(t36, live);
					let t37 = splat(160u32);
					let t38 = x10 + t37;
					let t39: R<2> = lo(t38);
					let t40 = x0 + cat_w(t39, Z2);
					x26 = lda_u32(t40, live);
					let t41 = ne64(x25, splat64(0u64));
					x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t41[r])));
					let t42 = clt_r(x6, x26);
					x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t42[r])));
					let t43 = x27 & x28;
					x29 = R(core::array::from_fn(|r| vandq_u32(t43[r], vdupq_n_u32(255))));
					let t44: R<2> = lo(x25);
					x30 = x10 + t44;
					let t45 = cne_r(x29, t4);
					let mut t46 = Z2;
					let t47 = live & t45;
					let t48 = live & !t45;
					{
						t46 = bsl_r(t47, x30, t46);
					}
					{
						t46 = bsl_r(t48, x24, t46);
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
		x35 = x6 - x12;
		let t49 = splat(40u32);
		x36 = x11 + t49;
		x37 = id99151583d553e8f(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t50 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t50, live);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t51 = splat(x41);
		x42 = id99151583d553e8f(l, lid0, live, x0, t51, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ibde5ee060acccb09(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x2);
	let t0 = i9996e38d7b608f9f(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	let t1 = clt_r(x3, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, x3, t2);
	}
	{
		let t5 = splat(4294967295u32);
		t2 = bsl_r(t4, t5, t2);
	}
	res = t2;
	return res;
}

/// `rec_b`.
pub(super) unsafe fn ibea17162546cb275(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4 = t3 * x1;
	let t5 = t4 + x2;
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8 = t5 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `wave_filter_count_inner`.
pub(super) unsafe fn ibf0b5538c5a9180b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let [mut x13, mut x15] = [Z2; 2];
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = ib23290c7d4749a89(l, lid0, live, x11, t11, x12, x10, (arg2 as *const u32).read_unaligned(), 5u32);
		let t12 = splat(4294967295u32);
		let t13 = ceq_r(x13, t12);
		let t14 = live & t13;
		{
			live = live & !t14;
		}
		if any(&live) {
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = ibd9704073a446717(l, lid0, live, arg1, t15, t16, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t17);
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i9e2eb064a3f4cbd5(l, lid0, live, arg0, x11, t19, t20, t21, t22, t18.as_ptr(), x12, x10, x13, 5u32);
			let t23 = splat(1342177280u32);
			let t24 = t23 | x15;
			let t25 = splat64(x12 as usize as u64);
			let t26 = splat(3u32);
			let t27 = i3440cf059c1b5924(l, lid0, live, t25, t0, t26);
			let t28 = words2(t27);
			stj_u32(live, t24, |j| (x12 as *mut u8).add(t28[j] as usize * 1));
		}
	}
}

/// `clif_f16_size`.
pub(super) unsafe fn ibf112e3fa33cf74c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 31], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = ib442099aa52bd358(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
}

/// `clif_f16_width`.
#[inline]
pub(super) unsafe fn ibf12e0dfc47d0513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 16u32);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(t0[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x2) & 31) as i32)))));
	let t2 = splat(15u32);
	res = t1 & t2;
	return res;
}

/// `text_same`.
pub(super) unsafe fn ibf2d62e05d846b20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut x2 = [[0u8; 40]; 8];
	let mut x3 = [[0u8; 40]; 8];
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i84e508317d5a7390(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let t2 = i84e508317d5a7390(l, lid0, live, x1b, x1i);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *mut u8, 40); } }
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10: *const u8 = ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t11 = i3f8c6069bb6b026a(l, lid0, t10);
				t8[j] = t11 as u32;
			}
			t6 = regs2(t8);
		} else {
			t6 = i19d308f22aa905f3(l, lid0, t4, x2.as_mut_ptr() as *const u8, 0u32);
		}
		x4 = t6;
		let t12: R<2>;
		let t13 = bits(&t4);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 8];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t17 = i3f8c6069bb6b026a(l, lid0, t16);
				t14[j] = t17 as u32;
			}
			t12 = regs2(t14);
		} else {
			t12 = i19d308f22aa905f3(l, lid0, t4, x3.as_mut_ptr() as *const u8, 0u32);
		}
		x5 = t12;
		let t18 = cne_r(x4, x5);
		let t19 = t4 & t18;
		{
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t19, t20, res);
			live = live & !t19;
		}
		let t21 = t4 & live;
		if any(&t21) {
			let t22 = splat(0i32 as u32);
			let t23: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t22[r]))));
			let t24 = t21 & t23;
			{
				let t25 = splat((-1i32) as u32);
				let t26 = ceq_r(x4, t25);
				res = bsl_r(t24, t26, res);
				live = live & !t24;
			}
		}
		let t27 = t4 & live;
		t4 = t4 & live;
	}
	res
}

/// `merge_digests_inner`.
pub(super) unsafe fn ibf52394449453769(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let mut x18: u32 = 0;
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = i31dbde9244ca8182(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	if42df3193fc9e619(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `enc_join`.
pub(super) unsafe fn ibf85660c8c9149d4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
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
	let t0 = i2cd832293d347ab1(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i49603c8a2b0ca8f2(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = i5448c2ef59dd0f74(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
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
		let t6 = icd06b74128c6fbb7(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i6ace19d42906bf5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i5dff316fc1db7073(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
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
		t12 = i6243ec1188c272d6(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = i6243ec1188c272d6(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = ibd7d757c3beef502(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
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

/// `layer_get`.
pub(super) unsafe fn ibf8fc4f6b8ebd9bd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i44c231b308580042(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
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
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_map_holds`.
pub(super) unsafe fn ibf9365fc8c2ac328(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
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
			let t39 = iea76f0c8991c66be(l, lid0, t35, x0, x1, x8, x9, x10, t38);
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

/// `uglycl_op`.
pub(super) unsafe fn ibfa86a326b842668(l: &Launch, lid0: u32, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = match x0 { 4u32 => 0u32, 5u32 => 1u32, 6u32 => 2u32, 7u32 => 3u32, 8u32 => 4u32, 9u32 => 5u32, 10u32 => 6u32, 11u32 => 7u32, 12u32 => 8u32, 13u32 => 9u32, 14u32 => 10u32, 15u32 => 11u32, 16u32 => 12u32, 17u32 => 13u32, 18u32 => 14u32, _ => 15u32 };
	't1: {
		if t0 <= 0u32 {
			res = x1.wrapping_add(x2);
			return res;
		}
		if t0 <= 1u32 {
			res = x1.wrapping_sub(x2);
			return res;
		}
		if t0 <= 2u32 {
			res = x1.wrapping_mul(x2);
			return res;
		}
		if t0 <= 3u32 {
			let t2: u32;
			if ((x2) == (0u32)) {
				t2 = 0u32;
			} else {
				t2 = x1.checked_div(x2).unwrap_or(0);
			}
			res = t2;
			return res;
		}
		if t0 <= 4u32 {
			let t3: u32;
			if ((x2) == (0u32)) {
				t3 = 0u32;
			} else {
				let t4: u32;
				if (((x1).checked_rem(x2).unwrap_or(0)) != (0u32)) {
					t4 = 1u32;
				} else {
					t4 = 0u32;
				}
				t3 = x1.checked_div(x2).unwrap_or(0).wrapping_add(t4);
			}
			res = t3;
			return res;
		}
		if t0 <= 5u32 {
			let t5: u32;
			if ((x1) < (x2)) {
				t5 = x1;
			} else {
				t5 = x2;
			}
			res = t5;
			return res;
		}
		if t0 <= 6u32 {
			let t6: u32;
			if ((x1) > (x2)) {
				t6 = x1;
			} else {
				t6 = x2;
			}
			res = t6;
			return res;
		}
		if t0 <= 7u32 {
			let t7: u32;
			if ((x1) < (x2)) {
				t7 = 1u32;
			} else {
				t7 = 0u32;
			}
			res = t7;
			return res;
		}
		if t0 <= 8u32 {
			let t8: u32;
			if ((x1) <= (x2)) {
				t8 = 1u32;
			} else {
				t8 = 0u32;
			}
			res = t8;
			return res;
		}
		if t0 <= 9u32 {
			let t9: u32;
			if ((x1) == (x2)) {
				t9 = 1u32;
			} else {
				t9 = 0u32;
			}
			res = t9;
			return res;
		}
		if t0 <= 10u32 {
			let t10: u32;
			if ((x1) != (x2)) {
				t10 = 1u32;
			} else {
				t10 = 0u32;
			}
			res = t10;
			return res;
		}
		if t0 <= 11u32 {
			let t11: u32;
			if ((x1) > (x2)) {
				t11 = 1u32;
			} else {
				t11 = 0u32;
			}
			res = t11;
			return res;
		}
		if t0 <= 12u32 {
			let t12: u32;
			if ((x1) >= (x2)) {
				t12 = 1u32;
			} else {
				t12 = 0u32;
			}
			res = t12;
			return res;
		}
		if t0 <= 13u32 {
			let mut t13: bool = x1 != 0u32;
			if t13 {
				t13 = x2 != 0u32;
			}
			let t14: u32;
			if t13 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			res = t14;
			return res;
		}
		if t0 <= 14u32 {
			let mut t15: bool = x1 != 0u32;
			if !t15 {
				t15 = x2 != 0u32;
			}
			let t16: u32;
			if t15 {
				t16 = 1u32;
			} else {
				t16 = 0u32;
			}
			res = t16;
			return res;
		}
		if t0 <= 15u32 {
			res = 0u32;
			return res;
		}
	}
	res
}

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn ibfda68b2bf394744(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x23 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = iec229073dafd6695(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i741d2d3e57ad0b95(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i447ab9bd3e9051b0(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i73aee4535311dec9(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i447ab9bd3e9051b0(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = i447ab9bd3e9051b0(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i73aee4535311dec9(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i73aee4535311dec9(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
}

/// `semi_key`.
pub(super) unsafe fn ibfeee6dd5ca29fd9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<2>, x4: &mut R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 1i32 != 0;
	let t1 = i471ac3324321d44d(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2 = live & t1;
	{
		let t3 = splat(1i32 as u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = i471ac3324321d44d(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z2;
		let t7 = live & t5;
		let t8 = live & !t5;
		{
			let t9 = splat((-1i32) as u32);
			t6 = bsl_r(t7, t9, t6);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = bsl_r(t8, t10, t6);
		}
		res = bsl_r(live, t6, res);
		live = live & !live;
	}
	res
}

/// `wave_head_header_inner`.
pub(super) unsafe fn ic00a98f02e07ff60(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = idfa1a83c27d7ed48(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i5c7cd7c2f9ad3af6(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `layer_get`.
pub(super) unsafe fn ic01afdb743c16e98(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = words4(t7);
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
			t12 = i1c5ec8f209decd30(l, lid0, t5, t7, t11, x2);
		}
		res = bsl_w(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<4>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = words4(t25);
				let t29 = words2(x1);
				let t30 = words2(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[2]);
				}
				t26 = regs4(t31);
			} else {
				t26 = iafb2cfadabd7f763(l, lid0, t24, t25, x1, x2);
			}
			res = bsl_w(t24, t26, res);
			live = live & !t24;
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45 = x1 - t44;
				let t46: R<4>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = words4(t42);
					let t49 = words2(t45);
					let t50 = words2(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = regs4(t51);
				} else {
					t46 = i80d994ca27dbd6c7(l, lid0, t39, t42, t45, x2);
				}
				t38 = bsl_w(t39, t46, t38);
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59 = x1 - t58;
				let t60: R<4>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = words4(t56);
					let t63 = words2(t59);
					let t64 = words2(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = regs4(t65);
				} else {
					t60 = i65892bd76409583f(l, lid0, t40, t56, t59, x2);
				}
				t38 = bsl_w(t40, t60, t38);
			}
			res = bsl_w(live, t38, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_pass_place_inner`.
pub(super) unsafe fn ic0213ed1b4ee3c40(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 288]; 8];
	let mut x19 = [[0u8; 152]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z2; 3];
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = i43e436a9f37320ae(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
		x17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = i6416d751ff0676a5(l, lid0, live, x16);
		let t12 = words2(live);
		for j in 0..8 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 152); } }
		let t13 = words2(live);
		for j in 0..8 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t14 = Z2;
		let t15 = iota(0u32);
		let t16 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 152));
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 36); } }
		let t18 = words2(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u8).add(t18[j] as usize * 152));
		let t19 = words2(live);
		for j in 0..8 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(152)) as *mut u8, 0, 72); } }
		let t20 = splat64(0u64);
		let t21 = words2(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u8).add(t21[j] as usize * 152));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words2(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u8).add(t23[j] as usize * 152));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words2(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u8).add(t25[j] as usize * 152));
		x20 = 0u32;
		loop {
			if !(x20 < 9u32) { break; }
			let t26 = i447ab9bd3e9051b0(l, lid0, live, x18);
			let t27: R<2>;
			if (9u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(4 * r))));
			} else {
				let mut t29 = Z2;
				if ((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 7 * ((9u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (9u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(9u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(9u32.wrapping_mul(4u32)))));
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words2(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 152));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = if760e5411abc21d8(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words2(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 152));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = i1d0ecc8f7121e983(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

