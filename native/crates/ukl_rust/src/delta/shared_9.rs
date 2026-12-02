//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i50714ed4ab93f9fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x17: bool = false;
	let mut x28: u32 = 0;
	let mut x39: u32 = 0;
	let mut x48: u32 = 0;
	let mut x58: u32 = 0;
	let mut x66: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x16, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x29, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x55, mut x56, mut x57, mut x59, mut x61, mut x62, mut x63, mut x64, mut x65, mut x67, mut x69, mut x70, mut x71, mut x72] = [Z2; 43];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x14, mut x15, mut x18, mut x19, mut x26, mut x27, mut x30, mut x31, mut x32, mut x33, mut x41, mut x54, mut x60, mut x68] = [Z4; 19];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i387df36babf3e81f(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z2;
		x5 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ib22974c45b223b2c(l, lid0, live, t5, t6, t7, t10);
		x8 = id57e17e8a12a9a0b(l, lid0, live, x0, x1, x5, x6);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			let t17 = i2d811dd0d40d6ed8(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<4>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = regs4(t20);
		} else {
			let t24 = i2d811dd0d40d6ed8(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		let t25 = splat64(0i64 as u64);
		x14 = t25;
		x15 = t25;
		x16 = t8;
		x17 = 1i32 != 0;
		x18 = t25;
		x19 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x20 = i0549925605f7a87b(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x20, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x18 = i13051206617fb895(l, lid0, t27, x0, x20);
			x19 = i01879d3765351561(l, lid0, t27, x0, x20);
			x17 = 0i32 != 0;
			let mut t29 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t30 = splat(a2);
				let t31 = splat(4u32);
				let t32 = ib22974c45b223b2c(l, lid0, t27, t5, t30, x20, t31);
				t29 = ne64(t32, x9);
			}
			let t33 = t27 & t29;
			{
				let t34 = x16;
				x16 = x16 - t33;
				let t35 = splat(x3);
				let t36 = ceq_r(x16, t35);
				let t37 = t33 & t36;
				{
					x11 = bsl_r(t37, x20, x11);
					x14 = bsl_w(t37, x18, x14);
					x15 = bsl_w(t37, x19, x15);
					x12 = bsl_r(t37, x13, x12);
				}
			}
			let t38 = x13;
			x13 = x13 - t27;
			let t39 = t27 & live;
			let t40 = splat(if x17 { u32::MAX } else { 0 });
			x20 = i0549925605f7a87b(l, lid0, t39, x0, x5, x6, t40, x18, x19);
		}
		let t41 = splat64(((-1i32) as i64) as u64);
		let t42 = splat64(((-1i32) as i64) as u64);
		x21 = id7b66d95f84bac58(l, lid0, live, x0, x5, x6, t41, t42);
		let t43: R<2> = lo(x5);
		let t44 = x4 + t8;
		let t45 = words2(t44);
		stj_u32(live, t43, |j| (x1 as *mut u8).add(t45[j] as usize * 1));
		let t46: R<2> = lo(x6);
		let t47 = splat(4u32);
		let t48 = x4 + t47;
		let t49 = words2(t48);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t49[j] as usize * 1));
		let t50: R<2> = lo(x7);
		let t51 = splat(8u32);
		let t52 = x4 + t51;
		let t53 = words2(t52);
		stj_u32(live, t50, |j| (x1 as *mut u8).add(t53[j] as usize * 1));
		let t54 = i71d8550a240b4e2d(l, lid0, live, x0, x5);
		let t55 = splat(12u32);
		let t56 = x4 + t55;
		let t57 = words2(t56);
		stj_u32(live, t54, |j| (x1 as *mut u8).add(t57[j] as usize * 1));
		let t58 = splat(16u32);
		let t59 = x4 + t58;
		let t60 = words2(t59);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let mut t61 = Z2;
		let t62 = live & x8;
		let t63 = live & !x8;
		{
			t61 = bsl_r(t62, t8, t61);
		}
		{
			t61 = bsl_r(t63, t9, t61);
		}
		let t64 = splat(20u32);
		let t65 = x4 + t64;
		let t66 = words2(t65);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t66[j] as usize * 1));
		let t67 = splat(24u32);
		let t68 = x4 + t67;
		let t69 = words2(t68);
		stj_u32(live, x13, |j| (x1 as *mut u8).add(t69[j] as usize * 1));
		let t70 = splat(28u32);
		let t71 = x4 + t70;
		let t72 = words2(t71);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(32u32);
		let t74 = x4 + t73;
		let t75 = words2(t74);
		stj_u32(live, x21, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let t76 = splat(36u32);
		let t77 = x4 + t76;
		let t78 = words2(t77);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t78[j] as usize * 1));
		let t79 = splat(40u32);
		let t80 = x4 + t79;
		let t81 = splat(x3);
		let t82 = words2(t80);
		stj_u32(live, t81, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(44u32);
		let t84 = x4 + t83;
		let t85 = words2(t84);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		x22 = t55;
		x23 = t8;
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x26 = t25;
		x27 = t25;
		x28 = 0u32;
		let mut t86 = live;
		loop {
			let t87 = splat(x28);
			let t88 = clt_r(t87, x13);
			t86 = t86 & t88;
			if !any(&t86) { break; }
			let t89 = cne_r(x11, t1);
			let t90: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t89[r])));
			let t91 = t86 & t90;
			{
				x29 = bsl_r(t91, x11, x29);
			}
			let t92 = t86 & !t90;
			if any(&t92) {
				let t93 = i0549925605f7a87b(l, lid0, t92, x0, x5, x6, x24, x26, x27);
				x29 = bsl_r(t92, t93, x29);
				let t94 = ceq_r(x29, x11);
				let t95 = t92 & t94;
				if any(&t95) {
					let t96 = i13051206617fb895(l, lid0, t95, x0, x29);
					x26 = bsl_w(t95, t96, x26);
					let t97 = i01879d3765351561(l, lid0, t95, x0, x29);
					x27 = bsl_w(t95, t97, x27);
					let t98 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x24 = bsl_r(t95, t98, x24);
					let t99 = i0549925605f7a87b(l, lid0, t95, x0, x5, x6, x24, x26, x27);
					x29 = bsl_r(t95, t99, x29);
				}
				let t100 = i13051206617fb895(l, lid0, t92, x0, x29);
				x26 = bsl_w(t92, t100, x26);
				let t101 = i01879d3765351561(l, lid0, t92, x0, x29);
				x27 = bsl_w(t92, t101, x27);
				let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t92, t102, x24);
			}
			x30 = i13051206617fb895(l, lid0, t86, x0, x29);
			x31 = i01879d3765351561(l, lid0, t86, x0, x29);
			let t103 = splat(a2);
			x32 = ib22974c45b223b2c(l, lid0, t86, t5, t103, x29, t47);
			let t104 = splat(5u32);
			x33 = ib22974c45b223b2c(l, lid0, t86, t5, t103, x29, t104);
			x34 = id7b66d95f84bac58(l, lid0, t86, x0, x5, x6, x30, x31);
			let t105 = cne_r(x11, t1);
			x35 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x28 == 0u32 { u32::MAX } else { 0 }), t105[r])));
			let t106 = ceq_r(x11, t1);
			let t107 = eq64(x32, x9);
			let t108 = t106 | t107;
			let mut t109 = Z2;
			let t110 = t86 & t108;
			let t111 = t86 & !t108;
			{
				t109 = bsl_r(t110, t8, t109);
			}
			if any(&t111) {
				let mut t112 = Z2;
				let t113 = t111 & x35;
				let t114 = t111 & !x35;
				{
					t112 = bsl_r(t113, t10, t112);
				}
				if any(&t114) {
					let t115: R<2>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let t117 = words4(x30);
						let t118 = words4(x31);
						let t119 = words4(x14);
						let t120 = words4(x15);
						let mut t121 = [0u32; 8];
						let mut t122 = t116;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i71fc5231e12c376c(l, lid0, splat(u32::MAX), ((t117[8 + j] as u64) << 32 | t117[j] as u64) as i64, ((t118[8 + j] as u64) << 32 | t118[j] as u64) as i64, ((t119[8 + j] as u64) << 32 | t119[j] as u64) as i64, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
							t121[j] = if t123 { u32::MAX } else { 0 };
						}
						t115 = regs2(t121);
					} else {
						t115 = ic715c7a72311d0df(l, lid0, t114, x30, x31, x14, x15);
					}
					let mut t124 = Z2;
					let t125 = t114 & t115;
					let t126 = t114 & !t115;
					{
						t124 = bsl_r(t125, t8, t124);
					}
					{
						t124 = bsl_r(t126, t9, t124);
					}
					t112 = bsl_r(t114, t124, t112);
				}
				t109 = bsl_r(t111, t112, t109);
			}
			x36 = t109;
			x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x39 = 0u32;
			let mut t127 = t86;
			loop {
				let t128 = splat(x39);
				let t129 = clt_r(t128, x34);
				t127 = t127 & t129;
				if !any(&t127) { break; }
				let t130 = splat(x39);
				x40 = i49fdd61e589a0cc7(l, lid0, t127, x0, x5, x6, x30, x31, t130);
				let t131 = ceq_r(x40, t1);
				let t132 = t127 & t131;
				{
					res = bsl_r(t132, t51, res);
					live = live & !t132;
				}
				let t133 = t127 & live;
				if any(&t133) {
					let t134 = cat_w(lo(x40), Z2);
					x42 = if44a73ca49bbc741(l, lid0, t133, x0, x5, t134, &mut x41);
					let t135 = ceq_r(x42, t8);
					let t136 = t133 & t135;
					{
						res = bsl_r(t136, t51, res);
						live = live & !t136;
					}
					let t137 = t133 & live;
					if any(&t137) {
						let t138 = ceq_r(x42, t9);
						let t139 = t137 & t138;
						let mut t140: R<2> = t138;
						if any(&t139) {
							let t141: R<2>;
							let t142 = bits(&t139);
							if t142.count_ones() <= 2 {
								let t143 = words2(x4);
								let t144 = words2(x22);
								let t145 = words4(x41);
								let mut t146 = [0u32; 8];
								let mut t147 = t142;
								while t147 != 0 {
									let j = t147.trailing_zeros() as usize;
									t147 &= t147 - 1;
									let t148 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t143[j], t144[j], ((t145[8 + j] as u64) << 32 | t145[j] as u64) as i64);
									t146[j] = t148;
								}
								t141 = regs2(t146);
							} else {
								t141 = i54bcb1da4862f156(l, lid0, t139, x1, x4, x22, x41);
							}
							let t149 = ceq_r(t141, t1);
							t140 = bsl_r(t139, t149, t140);
						}
						let t150 = t137 & t140;
						{
							let t151 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x37 = bsl_r(t150, t151, x37);
						}
						let t152 = splat(6u32);
						let t153 = ceq_r(x42, t152);
						let t154 = t137 & t153;
						{
							let t155 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x38 = bsl_r(t154, t155, x38);
						}
					}
				}
				let t156 = t127 & live;
				let t157 = x39;
				x39 = x39.wrapping_add(1u32);
				t127 = t127 & live;
			}
			let t158 = t86 & live;
			if any(&t158) {
				let t159 = eq64(x32, x9);
				let mut t160 = Z2;
				let t161 = t158 & t159;
				let t162 = t158 & !t159;
				{
					t160 = bsl_r(t161, t1, t160);
				}
				if any(&t162) {
					let t163: R<2>;
					let t164 = bits(&t162);
					if t164.count_ones() <= 2 {
						let t165 = words4(x33);
						let t166 = words2(x34);
						let mut t167 = [0u32; 8];
						let mut t168 = t164;
						while t168 != 0 {
							let j = t168.trailing_zeros() as usize;
							t168 &= t168 - 1;
							let t169 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64, t166[j]);
							t167[j] = t169;
						}
						t163 = regs2(t167);
					} else {
						t163 = ia7d0f0f6849ad5f8(l, lid0, t162, x1, x33, x34);
					}
					t160 = bsl_r(t162, t163, t160);
				}
				x43 = t160;
				x46 = t8;
				let t170 = eq64(x32, x9);
				let t171 = t158 & t170;
				if any(&t171) {
					x47 = t1;
					x48 = 0u32;
					let mut t172 = t171;
					loop {
						let t173 = ceq_r(x47, t1);
						let t174: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x48 < 6u32 { u32::MAX } else { 0 }), t173[r])));
						t172 = t172 & t174;
						if !any(&t172) { break; }
						let t175: R<4>;
						let t176 = bits(&t172);
						if t176.count_ones() <= 2 {
							let mut t177 = [0u32; 16];
							let mut t178 = t176;
							while t178 != 0 {
								let j = t178.trailing_zeros() as usize;
								t178 &= t178 - 1;
								let t179 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
								let t180: u64 = t179 as u64;
								t177[j] = t180 as u32;
								t177[8 + j] = (t180 >> 32) as u32;
							}
							t175 = regs4(t177);
						} else {
							let t181 = i2d811dd0d40d6ed8(l, lid0, t172, x1, 7u32.wrapping_add(x48));
							t175 = splat64(t181 as u64);
						}
						let t182 = ne64(t175, splat64(0i64 as u64));
						let t183 = t172 & t182;
						let mut t184: R<2> = t182;
						if any(&t183) {
							let t185: R<4>;
							let t186 = bits(&t183);
							if t186.count_ones() <= 2 {
								let mut t187 = [0u32; 16];
								let mut t188 = t186;
								while t188 != 0 {
									let j = t188.trailing_zeros() as usize;
									t188 &= t188 - 1;
									let t189 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x48));
									let t190: u64 = t189 as u64;
									t187[j] = t190 as u32;
									t187[8 + j] = (t190 >> 32) as u32;
								}
								t185 = regs4(t187);
							} else {
								let t191 = i2d811dd0d40d6ed8(l, lid0, t183, x1, 7u32.wrapping_add(x48));
								t185 = splat64(t191 as u64);
							}
							let t192 = eq64(t185, x33);
							t184 = bsl_r(t183, t192, t184);
						}
						let t193 = t172 & t184;
						{
							let t194 = splat(x48);
							x47 = bsl_r(t193, t194, x47);
						}
						let t195 = t172 & live;
						let t196 = x48;
						x48 = x48.wrapping_add(1u32);
					}
					let t197 = ceq_r(x47, t1);
					let t198 = t171 & t197;
					{
						let t199 = splat(7u32);
						res = bsl_r(t198, t199, res);
						live = live & !t198;
					}
					let t200 = t171 & live;
					if any(&t200) {
						let t201 = x37 | x38;
						let t202 = t200 & t201;
						{
							res = bsl_r(t202, t104, res);
							live = live & !t202;
						}
						let t203 = t200 & live;
						if any(&t203) {
							x44 = bsl_r(t203, t104, x44);
							x45 = bsl_r(t203, x47, x45);
						}
					}
				}
				let t204 = t158 & !t170;
				if any(&t204) {
					let t205 = eq64(x32, x10);
					let t206 = t204 & t205;
					if any(&t206) {
						let t207 = !x35;
						let t208 = t207 & x37;
						let t209 = t206 & t208;
						{
							res = bsl_r(t209, t47, res);
							live = live & !t209;
						}
						let t210 = t206 & live;
						if any(&t210) {
							let mut t211 = Z2;
							let t212 = t210 & x35;
							let t213 = t210 & !x35;
							{
								t211 = bsl_r(t212, t9, t211);
							}
							{
								t211 = bsl_r(t213, t47, t211);
							}
							x44 = bsl_r(t210, t211, x44);
							let t214 = ceq_r(x43, t1);
							let mut t215 = Z2;
							let t216 = t210 & t214;
							let t217 = t210 & !t214;
							{
								let t218 = splat(255u32);
								t215 = bsl_r(t216, t218, t215);
							}
							{
								t215 = bsl_r(t217, x43, t215);
							}
							x45 = bsl_r(t210, t215, x45);
							x46 = bsl_r(t210, t9, x46);
						}
					}
					let t219 = t204 & !t205;
					if any(&t219) {
						let t220 = x37 & x25;
						let t221 = x35 | t220;
						let mut t222 = Z2;
						let t223 = t219 & t221;
						let t224 = t219 & !t221;
						{
							t222 = bsl_r(t223, t9, t222);
						}
						{
							let mut t225 = Z2;
							let t226 = t224 & x37;
							let t227 = t224 & !x37;
							{
								t225 = bsl_r(t226, t10, t225);
							}
							{
								let t228 = splat(3u32);
								t225 = bsl_r(t227, t228, t225);
							}
							t222 = bsl_r(t224, t225, t222);
						}
						x44 = bsl_r(t219, t222, x44);
						let t229 = ceq_r(x43, t1);
						let mut t230 = Z2;
						let t231 = t219 & t229;
						let t232 = t219 & !t229;
						{
							let t233 = splat(255u32);
							t230 = bsl_r(t231, t233, t230);
						}
						{
							t230 = bsl_r(t232, x43, t230);
						}
						x45 = bsl_r(t219, t230, x45);
					}
				}
				let t234 = t158 & live;
				if any(&t234) {
					x49 = t1;
					x50 = splat(255u32);
					let t235 = ceq_r(x44, t9);
					let t236 = ceq_r(x44, t10);
					let t237 = t235 | t236;
					let t238 = t234 & t237;
					if any(&t238) {
						let t239 = ceq_r(x43, t1);
						let mut t240 = Z2;
						let t241 = t238 & t239;
						let t242 = t238 & !t239;
						{
							t240 = bsl_r(t241, t1, t240);
						}
						if any(&t242) {
							let t243: R<2>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let t245 = words2(x43);
								let mut t246 = [0u32; 8];
								let mut t247 = t244;
								while t247 != 0 {
									let j = t247.trailing_zeros() as usize;
									t247 &= t247 - 1;
									let t248 = icf4397005e52595b(l, lid0, splat(u32::MAX), t245[j]);
									t246[j] = t248;
								}
								t243 = regs2(t246);
							} else {
								t243 = i85d1fdb37ae7eb81(l, lid0, t242, x43);
							}
							t240 = bsl_r(t242, t243, t240);
						}
						x51 = t240;
						x52 = t1;
						let t249 = cne_r(x51, t1);
						let t250 = t238 & t249;
						if any(&t250) {
							x53 = i49fdd61e589a0cc7(l, lid0, t250, x0, x5, x6, x30, x31, x51);
							let t251 = cne_r(x53, t1);
							let t252 = t250 & t251;
							let mut t253: R<2> = t251;
							if any(&t252) {
								let t254 = cat_w(lo(x53), Z2);
								let t255 = if44a73ca49bbc741(l, lid0, t252, x0, x5, t254, &mut x54);
								let t256 = ceq_r(t255, t9);
								t253 = bsl_r(t252, t256, t253);
							}
							let t257 = t250 & t253;
							if any(&t257) {
								let t258: R<2>;
								let t259 = bits(&t257);
								if t259.count_ones() <= 2 {
									let t260 = words2(x4);
									let t261 = words2(x22);
									let t262 = words4(x54);
									let mut t263 = [0u32; 8];
									let mut t264 = t259;
									while t264 != 0 {
										let j = t264.trailing_zeros() as usize;
										t264 &= t264 - 1;
										let t265 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t260[j], t261[j], ((t262[8 + j] as u64) << 32 | t262[j] as u64) as i64);
										t263[j] = t265;
									}
									t258 = regs2(t263);
								} else {
									t258 = i54bcb1da4862f156(l, lid0, t257, x1, x4, x22, x54);
								}
								x55 = t258;
								let t266 = cne_r(x55, t1);
								let t267 = t257 & t266;
								if any(&t267) {
									let t268 = x55 + t9;
									let t269 = t47 * t268;
									let t270 = x4 + t269;
									let t271 = ix_on(t267, t270);
									x56 = ld_u32(x1 as *const u8, t271, 1);
									let t272: R<2>;
									let t273 = bits(&t267);
									if t273.count_ones() <= 2 {
										let t274 = words2(x56);
										let mut t275 = [0u32; 8];
										let mut t276 = t273;
										while t276 != 0 {
											let j = t276.trailing_zeros() as usize;
											t276 &= t276 - 1;
											let t277 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t274[j]);
											t275[j] = t277;
										}
										t272 = regs2(t275);
									} else {
										t272 = i08a8dcbf66ebc119(l, lid0, t267, x56);
									}
									let t278 = splat(6u32);
									let t279 = clt_r(t272, t278);
									let t280 = t267 & t279;
									let mut t281: R<2> = t279;
									if any(&t280) {
										let t282: R<2>;
										let t283 = bits(&t280);
										if t283.count_ones() <= 2 {
											let t284 = words2(x56);
											let mut t285 = [0u32; 8];
											let mut t286 = t283;
											while t286 != 0 {
												let j = t286.trailing_zeros() as usize;
												t286 &= t286 - 1;
												let t287 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t284[j]);
												t285[j] = t287;
											}
											t282 = regs2(t285);
										} else {
											t282 = i573ef13bf854d876(l, lid0, t280, x56);
										}
										let t288: R<2>;
										let t289 = bits(&t280);
										if t289.count_ones() <= 2 {
											let t290 = words2(x56);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t290[j]);
												t291[j] = t293;
											}
											t288 = regs2(t291);
										} else {
											t288 = i08a8dcbf66ebc119(l, lid0, t280, x56);
										}
										let t294: R<2>;
										let t295 = bits(&t280);
										if t295.count_ones() <= 2 {
											let t296 = words2(t288);
											let mut t297 = [0u32; 8];
											let mut t298 = t295;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = icf4397005e52595b(l, lid0, splat(u32::MAX), t296[j]);
												t297[j] = t299;
											}
											t294 = regs2(t297);
										} else {
											t294 = i85d1fdb37ae7eb81(l, lid0, t280, t288);
										}
										let t300 = ceq_r(t282, t294);
										t281 = bsl_r(t280, t300, t281);
									}
									let t301 = t267 & t281;
									{
										x52 = bsl_r(t301, x56, x52);
									}
								}
							}
						}
						let t302 = cne_r(x52, t1);
						let t303 = t238 & t302;
						{
							let t304: R<2>;
							let t305 = bits(&t303);
							if t305.count_ones() <= 2 {
								let t306 = words2(x52);
								let mut t307 = [0u32; 8];
								let mut t308 = t305;
								while t308 != 0 {
									let j = t308.trailing_zeros() as usize;
									t308 &= t308 - 1;
									let t309 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t306[j]);
									t307[j] = t309;
								}
								t304 = regs2(t307);
							} else {
								t304 = ia483ae27748a776f(l, lid0, t303, x52);
							}
							x50 = bsl_r(t303, t304, x50);
						}
						let t310 = t238 & !t302;
						{
							let t311 = splat(6u32);
							let t312 = ceq_r(x43, t311);
							let t313 = x8 & t312;
							let t314 = !t313;
							let t315 = t314 | x35;
							let t316 = t310 & t315;
							{
								x49 = bsl_r(t316, x23, x49);
								x50 = bsl_r(t316, x23, x50);
								let t317 = x23;
								x23 = x23 - t316;
							}
						}
					}
					let t318 = t47 * x22;
					let t319 = x4 + t318;
					let t320 = words2(t319);
					stj_u32(t234, x44, |j| (x1 as *mut u8).add(t320[j] as usize * 1));
					let t321: R<2> = lo(x33);
					let t322 = x22 + t9;
					let t323 = t47 * t322;
					let t324 = x4 + t323;
					let t325 = words2(t324);
					stj_u32(t234, t321, |j| (x1 as *mut u8).add(t325[j] as usize * 1));
					let t326 = x22 + t10;
					let t327 = t47 * t326;
					let t328 = x4 + t327;
					let t329 = words2(t328);
					stj_u32(t234, x34, |j| (x1 as *mut u8).add(t329[j] as usize * 1));
					let t330: R<2> = R(core::array::from_fn(|r| vshlq_u32(x36[r], vdupq_n_s32((8u32 & 31) as i32))));
					let t331 = x45 | t330;
					let t332: R<2> = R(core::array::from_fn(|r| vshlq_u32(x46[r], vdupq_n_s32((16u32 & 31) as i32))));
					let t333 = t331 | t332;
					let t334 = splat(3u32);
					let t335 = x22 + t334;
					let t336 = t47 * t335;
					let t337 = x4 + t336;
					let t338 = words2(t337);
					stj_u32(t234, t333, |j| (x1 as *mut u8).add(t338[j] as usize * 1));
					let t339: R<2> = lo(x30);
					let t340 = x22 + t47;
					let t341 = t47 * t340;
					let t342 = x4 + t341;
					let t343 = words2(t342);
					stj_u32(t234, t339, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344: R<2> = lo(x31);
					let t345 = x22 + t104;
					let t346 = t47 * t345;
					let t347 = x4 + t346;
					let t348 = words2(t347);
					stj_u32(t234, t344, |j| (x1 as *mut u8).add(t348[j] as usize * 1));
					let t349 = splat(6u32);
					let t350 = x22 + t349;
					let t351 = t47 * t350;
					let t352 = x4 + t351;
					let t353 = words2(t352);
					stj_u32(t234, x49, |j| (x1 as *mut u8).add(t353[j] as usize * 1));
					x57 = t8;
					x58 = 0u32;
					let mut t354 = t234;
					loop {
						let t355 = splat(x58);
						let t356 = clt_r(t355, x34);
						t354 = t354 & t356;
						if !any(&t354) { break; }
						let t357 = splat(x58);
						x59 = i49fdd61e589a0cc7(l, lid0, t354, x0, x5, x6, x30, x31, t357);
						let t358 = cat_w(lo(x59), Z2);
						x61 = if44a73ca49bbc741(l, lid0, t354, x0, x5, t358, &mut x60);
						x62 = t8;
						let t359 = x22 + t51;
						let t360 = splat(4u32.wrapping_mul(x58));
						x63 = t359 + t360;
						let t361 = t47 * x63;
						let t362 = x4 + t361;
						let t363 = words2(t362);
						stj_u32(t354, t8, |j| (x1 as *mut u8).add(t363[j] as usize * 1));
						let t364 = ceq_r(x61, t9);
						let t365 = t354 & t364;
						if any(&t365) {
							let t366: R<2>;
							let t367 = bits(&t365);
							if t367.count_ones() <= 2 {
								let t368 = words2(x4);
								let t369 = words2(x63);
								let t370 = words4(x60);
								let mut t371 = [0u32; 8];
								let mut t372 = t367;
								while t372 != 0 {
									let j = t372.trailing_zeros() as usize;
									t372 &= t372 - 1;
									let t373 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t368[j], t369[j], ((t370[8 + j] as u64) << 32 | t370[j] as u64) as i64);
									t371[j] = t373;
								}
								t366 = regs2(t371);
							} else {
								t366 = i54bcb1da4862f156(l, lid0, t365, x1, x4, x63, x60);
							}
							x64 = t366;
							let t374 = cne_r(x64, t1);
							let t375 = cge_r(x64, x22);
							let t376 = t374 & t375;
							let t377 = t365 & t376;
							if any(&t377) {
								x61 = bsl_r(t377, t334, x61);
								let t378 = x64 + t9;
								let t379 = t47 * t378;
								let t380 = x4 + t379;
								let t381 = ix_on(t377, t380);
								let t382 = ld_u32(x1 as *const u8, t381, 1);
								x62 = bsl_r(t377, t382, x62);
							}
							let t383 = t365 & !t376;
							if any(&t383) {
								let t384 = cne_r(x64, t1);
								let t385 = t383 & t384;
								if any(&t385) {
									x61 = bsl_r(t385, t10, x61);
									let t386 = x64 + t9;
									let t387 = t47 * t386;
									let t388 = x4 + t387;
									let t389 = ix_on(t385, t388);
									let t390 = ld_u32(x1 as *const u8, t389, 1);
									x62 = bsl_r(t385, t390, x62);
								}
								let t391 = t383 & !t384;
								{
									let t392 = cne_r(x43, t1);
									let t393 = x8 & t392;
									let t394 = splat(if x58 == 0u32 { u32::MAX } else { 0 });
									let t395 = t393 & t394;
									let t396 = t391 & t395;
									{
										let t397: R<2>;
										let t398 = bits(&t396);
										if t398.count_ones() <= 2 {
											let mut t399 = [0u32; 8];
											let mut t400 = t398;
											while t400 != 0 {
												let j = t400.trailing_zeros() as usize;
												t400 &= t400 - 1;
												let t401 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
												t399[j] = t401;
											}
											t397 = regs2(t399);
										} else {
											let t402 = i1810c14a5cd977f1(l, lid0, t396, 255u32, 255u32, 0u32);
											t397 = splat(t402);
										}
										x62 = bsl_r(t396, t397, x62);
									}
									let t403 = t391 & !t395;
									{
										let t404 = ceq_r(x43, t1);
										let mut t405 = Z2;
										let t406 = t403 & t404;
										let t407 = t403 & !t404;
										{
											let t408 = splat(254u32);
											t405 = bsl_r(t406, t408, t405);
										}
										{
											t405 = bsl_r(t407, x43, t405);
										}
										let t409: R<2>;
										let t410 = bits(&t403);
										if t410.count_ones() <= 2 {
											let t411 = words2(x50);
											let t412 = words2(t405);
											let mut t413 = [0u32; 8];
											let mut t414 = t410;
											while t414 != 0 {
												let j = t414.trailing_zeros() as usize;
												t414 &= t414 - 1;
												let t415 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t411[j], t412[j], x58);
												t413[j] = t415;
											}
											t409 = regs2(t413);
										} else {
											t409 = ice59b9c68fba87dd(l, lid0, t403, x50, t405, x58);
										}
										x62 = bsl_r(t403, t409, x62);
									}
								}
							}
						}
						let t416 = ceq_r(x61, t10);
						let t417 = ceq_r(x61, t47);
						let t418 = t416 | t417;
						let t419 = ceq_r(x61, t104);
						let t420 = t418 | t419;
						let t421 = t354 & t420;
						{
							let t422 = splat(1u32.wrapping_shl(x58 as u32));
							let t423 = x57 | t422;
							x57 = bsl_r(t421, t423, x57);
						}
						let t424 = t47 * x63;
						let t425 = x4 + t424;
						let t426 = words2(t425);
						stj_u32(t354, x61, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
						let t427 = x63 + t9;
						let t428 = t47 * t427;
						let t429 = x4 + t428;
						let t430 = words2(t429);
						stj_u32(t354, x62, |j| (x1 as *mut u8).add(t430[j] as usize * 1));
						let t431: R<2> = lo(x60);
						let t432 = x63 + t10;
						let t433 = t47 * t432;
						let t434 = x4 + t433;
						let t435 = words2(t434);
						stj_u32(t354, t431, |j| (x1 as *mut u8).add(t435[j] as usize * 1));
						let t436 = shr64(x60, 32u64 as u32);
						let t437: R<2> = lo(t436);
						let t438 = x63 + t334;
						let t439 = t47 * t438;
						let t440 = x4 + t439;
						let t441 = words2(t440);
						stj_u32(t354, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442 = t354 & live;
						let t443 = x58;
						x58 = x58.wrapping_add(1u32);
					}
					let t444 = splat(7u32);
					let t445 = x22 + t444;
					let t446 = t47 * t445;
					let t447 = x4 + t446;
					let t448 = words2(t447);
					stj_u32(t234, x57, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449 = t47 * x34;
					let t450 = t51 + t449;
					let t451 = x22 + t450;
					x22 = bsl_r(t234, t451, x22);
					let t452 = ne64(x32, x9);
					let t453 = t234 & t452;
					{
						let t454 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x25 = bsl_r(t453, t454, x25);
					}
				}
			}
			let t455 = t86 & live;
			let t456 = x28;
			x28 = x28.wrapping_add(1u32);
			t86 = t86 & live;
		}
		if any(&live) {
			let t457 = t47 * x22;
			let t458 = x4 + t457;
			let t459 = splat(6u32);
			let t460 = words2(t458);
			stj_u32(live, t459, |j| (x1 as *mut u8).add(t460[j] as usize * 1));
			let t461: R<2> = lo(x7);
			let t462 = x22 + t9;
			let t463 = t47 * t462;
			let t464 = x4 + t463;
			let t465 = words2(t464);
			stj_u32(live, t461, |j| (x1 as *mut u8).add(t465[j] as usize * 1));
			let t466 = x22 + t10;
			let t467 = t47 * t466;
			let t468 = x4 + t467;
			let t469 = words2(t468);
			stj_u32(live, x21, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
			let t470 = splat(3u32);
			let t471 = x22 + t470;
			let t472 = t47 * t471;
			let t473 = x4 + t472;
			let t474 = splat(255u32);
			let t475 = words2(t473);
			stj_u32(live, t474, |j| (x1 as *mut u8).add(t475[j] as usize * 1));
			let t476 = x22 + t47;
			let t477 = t47 * t476;
			let t478 = x4 + t477;
			let t479 = words2(t478);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
			let t480 = splat(5u32);
			let t481 = x22 + t480;
			let t482 = t47 * t481;
			let t483 = x4 + t482;
			let t484 = words2(t483);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
			let t485 = x22 + t459;
			let t486 = t47 * t485;
			let t487 = x4 + t486;
			let t488 = words2(t487);
			stj_u32(live, t1, |j| (x1 as *mut u8).add(t488[j] as usize * 1));
			x65 = t8;
			x66 = 0u32;
			let mut t489 = live;
			loop {
				let t490 = splat(x66);
				let t491 = clt_r(t490, x21);
				t489 = t489 & t491;
				if !any(&t489) { break; }
				let t492 = splat64(((-1i32) as i64) as u64);
				let t493 = splat64(((-1i32) as i64) as u64);
				let t494 = splat(x66);
				x67 = i49fdd61e589a0cc7(l, lid0, t489, x0, x5, x6, t492, t493, t494);
				let t495 = ceq_r(x67, t1);
				let t496 = t489 & t495;
				{
					res = bsl_r(t496, t51, res);
					live = live & !t496;
				}
				let t497 = t489 & live;
				if any(&t497) {
					let t498 = cat_w(lo(x67), Z2);
					x69 = if44a73ca49bbc741(l, lid0, t497, x0, x5, t498, &mut x68);
					x70 = t8;
					let t499 = x22 + t51;
					let t500 = splat(4u32.wrapping_mul(x66));
					x71 = t499 + t500;
					let t501 = ceq_r(x69, t9);
					let t502 = t497 & t501;
					if any(&t502) {
						let t503: R<2>;
						let t504 = bits(&t502);
						if t504.count_ones() <= 2 {
							let t505 = words2(x4);
							let t506 = words2(x22);
							let t507 = words4(x68);
							let mut t508 = [0u32; 8];
							let mut t509 = t504;
							while t509 != 0 {
								let j = t509.trailing_zeros() as usize;
								t509 &= t509 - 1;
								let t510 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t505[j], t506[j], ((t507[8 + j] as u64) << 32 | t507[j] as u64) as i64);
								t508[j] = t510;
							}
							t503 = regs2(t508);
						} else {
							t503 = i54bcb1da4862f156(l, lid0, t502, x1, x4, x22, x68);
						}
						x72 = t503;
						let t511 = ceq_r(x72, t1);
						let t512 = t502 & t511;
						{
							res = bsl_r(t512, t459, res);
							live = live & !t512;
						}
						let t513 = t502 & live;
						if any(&t513) {
							x69 = bsl_r(t513, t10, x69);
							let t514 = x72 + t9;
							let t515 = t47 * t514;
							let t516 = x4 + t515;
							let t517 = ix_on(t513, t516);
							let t518 = ld_u32(x1 as *const u8, t517, 1);
							x70 = bsl_r(t513, t518, x70);
						}
					}
					let t519 = t497 & !t501;
					if any(&t519) {
						let t520 = ceq_r(x69, t459);
						let t521 = t519 & t520;
						{
							res = bsl_r(t521, t459, res);
							live = live & !t521;
						}
						let t522 = t519 & !t520;
						if any(&t522) {
							let t523 = ceq_r(x69, t8);
							let t524 = t522 & t523;
							{
								res = bsl_r(t524, t51, res);
								live = live & !t524;
							}
						}
					}
					let t525 = t497 & live;
					if any(&t525) {
						let t526 = splat(1u32.wrapping_shl(x66 as u32));
						let t527 = x65 | t526;
						x65 = bsl_r(t525, t527, x65);
						let t528 = t47 * x71;
						let t529 = x4 + t528;
						let t530 = words2(t529);
						stj_u32(t525, x69, |j| (x1 as *mut u8).add(t530[j] as usize * 1));
						let t531 = x71 + t9;
						let t532 = t47 * t531;
						let t533 = x4 + t532;
						let t534 = words2(t533);
						stj_u32(t525, x70, |j| (x1 as *mut u8).add(t534[j] as usize * 1));
						let t535: R<2> = lo(x68);
						let t536 = x71 + t10;
						let t537 = t47 * t536;
						let t538 = x4 + t537;
						let t539 = words2(t538);
						stj_u32(t525, t535, |j| (x1 as *mut u8).add(t539[j] as usize * 1));
						let t540 = shr64(x68, 32u64 as u32);
						let t541: R<2> = lo(t540);
						let t542 = x71 + t470;
						let t543 = t47 * t542;
						let t544 = x4 + t543;
						let t545 = words2(t544);
						stj_u32(t525, t541, |j| (x1 as *mut u8).add(t545[j] as usize * 1));
					}
				}
				let t546 = t489 & live;
				let t547 = x66;
				x66 = x66.wrapping_add(1u32);
				t489 = t489 & live;
			}
			if any(&live) {
				let t548 = splat(7u32);
				let t549 = x22 + t548;
				let t550 = t47 * t549;
				let t551 = x4 + t550;
				let t552 = words2(t551);
				stj_u32(live, x65, |j| (x1 as *mut u8).add(t552[j] as usize * 1));
				let t553 = x4 + t70;
				let t554 = words2(t553);
				stj_u32(live, x23, |j| (x1 as *mut u8).add(t554[j] as usize * 1));
				res = bsl_r(live, t8, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `merge_enc_items_inner`.
pub(super) unsafe fn i50a171b2eeb0fee8(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i93201bea23c45f97(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i93201bea23c45f97(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `ch_view_arity`.
pub(super) unsafe fn i513bcf6c9d7ca284(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `wv_first`.
pub(super) unsafe fn i51f2c41b8f3cb64b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = ceq_r(x1, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(2u32);
		let t4 = ceq_r(x1, t3);
		let t5 = live & t4;
		if any(&t5) {
			let t6: R<2>;
			let t7 = bits(&t5);
			if t7.count_ones() <= 2 {
				let t8 = words4(x0);
				let t9 = words2(x2);
				let mut t10 = [0u32; 8];
				let mut t11 = t7;
				while t11 != 0 {
					let j = t11.trailing_zeros() as usize;
					t11 &= t11 - 1;
					let t12 = i9eb8b08daae6946a(l, lid0, splat(u32::MAX), ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, t9[j]);
					t10[j] = vgetq_lane_u32::<0>(t12[0]);
				}
				t6 = regs2(t10);
			} else {
				t6 = i72547d548afc46df(l, lid0, t5, x0, x2);
			}
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t13 = splat(3u32);
			let t14 = ceq_r(x1, t13);
			let t15 = live & t14;
			{
				let t16 = Z2;
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			if any(&live) {
				let t17 = splat(4294967295u32);
				res = bsl_r(live, t17, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `text_ok`.
pub(super) unsafe fn i51fcfb813d3d8df5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i06ea902436709e22(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z2;
		let t5 = cne_r(t3, t4);
		t2 = t2 & t5;
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = t2 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		t2 = t2 & live;
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = live & !live;
	}
	res
}

/// `wave_filter_write_items_inner`.
pub(super) unsafe fn i521ea8d7d90addf5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i9bad80cd06f410d0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i9bad80cd06f410d0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_join_write_items_n`.
#[inline]
pub(super) unsafe fn i5291b4b61331818a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `runs_sign`.
#[inline]
pub(super) unsafe fn i529b6981f76f2f69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(600usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned();
	return res;
}

/// `text_hex`.
pub(super) unsafe fn i529bc149396b3b04(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, mut x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = clt_r(x1, x2);
	let t1: R<2> = lo(x1);
	let t2 = x0 + cat_w(t1, Z2);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5 = ceq_r(t3, t4);
	let t6 = t0 & t5;
	let t7 = t6 & live;
	if any(&t7) {
		let t8 = splat(1u32);
		let t9 = x1 + t8;
		let t10 = x1;
		x1 = t9;
	}
	let t11 = ceq_r(x1, x2);
	let t12 = t11 & live;
	if any(&t12) {
		res = splat(4294967295u32);
		return res;
	}
	x3 = splat64(0u64);
	let mut t13 = live;
	loop {
		let t14 = clt_r(x1, x2);
		t13 = t13 & t14;
		if !any(&t13) { break; }
		let t15: R<2> = lo(x1);
		let t16 = x0 + cat_w(t15, Z2);
		x4 = lda_u8(t16, t13);
		let t17 = splat(48u32);
		let t18 = x4 - t17;
		let t19 = splat(10u32);
		let t20 = clt_r(t18, t19);
		let mut t21 = Z2;
		let t22 = t13 & t20;
		let t23 = t13 & !t20;
		{
			let t24 = x4 - t17;
			t21 = bsl_r(t22, t24, t21);
		}
		{
			let t25 = splat(32u32);
			let t26 = x4 | t25;
			let t27 = splat(97u32);
			let t28 = t26 - t27;
			let t29 = splat(6u32);
			let t30 = clt_r(t28, t29);
			let mut t31 = Z2;
			let t32 = t23 & t30;
			let t33 = t23 & !t30;
			{
				let t34 = x4 | t25;
				let t35 = t34 - t27;
				let t36 = t35 + t19;
				t31 = bsl_r(t32, t36, t31);
			}
			{
				let t37 = splat(16u32);
				t31 = bsl_r(t33, t37, t31);
			}
			t21 = bsl_r(t23, t31, t21);
		}
		x5 = t21;
		let t38 = splat(16u32);
		let t39 = ceq_r(x5, t38);
		let t40 = t39 & t13;
		if any(&t40) {
			let t41 = splat(4294967295u32);
			res = bsl_r(t13, t41, res);
			live = live & !t13;
		}
		let t42 = t13 & live;
		if any(&t42) {
			let t43 = x3 * splat64(16u64);
			let t44: R<2> = lo(x5);
			let t45 = t43 + cat_w(t44, Z2);
			x3 = bsl_w(t13, t45, x3);
			let t46 = lt64(splat64(4294967295u64), x3);
			let t47 = t46 & t13;
			if any(&t47) {
				let t48 = splat(4294967295u32);
				res = bsl_r(t13, t48, res);
				live = live & !t13;
			}
		}
		let t49 = t13 & live;
		let t50 = splat(1u32);
		let t51 = x1 + t50;
		let t52 = x1;
		x1 = t51;
		t13 = t13 & live;
	}
	if any(&live) {
		let t53: R<2> = lo(x3);
		res = bsl_r(live, t53, res);
		return res;
	}
	res
}

/// `runs_net_at`.
#[inline]
pub(super) unsafe fn i52b2d9e8950f5c65(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x1[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x1[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	res = ib6e985dd9d3ad122(l, lid0, live, t4);
	return res;
}

/// `square_map_inner`.
pub(super) unsafe fn i530d280061fd4d3c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u64 = 0;
	let mut x14 = Z4;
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
		x13 = (x11.wrapping_add(328usize) as *const u64).read_unaligned();
		(x12.wrapping_add(320usize) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(x13)));
		(x12.wrapping_add(328usize) as *mut u64).write_unaligned(x13);
		let t11 = (x11.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		let mut t12: R<4>;
		if all(&live) {
			let t13 = vld2q_u32((t11 as *const u32).add(0));
			let t14 = vld2q_u32((t11 as *const u32).add(8));
			t12 = R([t13.0, t14.0, t13.1, t14.1]);
		} else {
			let t15 = ix_on(live, t0);
			t12 = ld_u64(x11.wrapping_add(336usize) as *const u8, t15, 8);
		}
		x14 = t12;
		let t16 = x14 * x14;
		let t17 = (x12.wrapping_add(336usize) as *const u8).add((x10 as usize) * 8);
		if all(&live) {
			vst2q_u32((t17 as *mut u32).add(0), uint32x4x2_t(t16[0], t16[2]));
			vst2q_u32((t17 as *mut u32).add(8), uint32x4x2_t(t16[1], t16[3]));
		} else {
			stj_u64(live, t16, |j| (t17 as *mut u64).add(j) as *mut u8);
		}
	}
}

/// `side_a`.
pub(super) unsafe fn i53473e6930dfeb65(l: &Launch, lid0: u32, k: R<2>, arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (arg2 as *const u64).read_unaligned() as u32;
	x1_4 = (arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `ukl_atomic_add`.
#[inline]
pub(super) unsafe fn i53c6808f93654530(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i54046b606003e079(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t5, 184);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t9, 184);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t15, 184);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 184);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 184);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t30[j] as usize * 184));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t31, 184);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(184))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(184))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = ia6772a5b8340fdd2(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 184);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t45, 184);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t47, 184);
				let t49 = i1b286aa3d6087ca1(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50 = t42 & t49;
				{
					res = bsl_r(t50, x2, res);
					live = live & !t50;
				}
			}
			t3 = t3 & live;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52 = t51;
			loop {
				let t53 = iota(x0i);
				let t54 = ix_on(t52, t53);
				let t55 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t54, 184);
				let t56 = ix_on(t52, t53);
				let t57 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t56, 184);
				let t58 = clt_r(t55, t57);
				t52 = t52 & t58;
				if !any(&t52) { break; }
				let mut t59 = Z2;
				let t60 = ix_on(t52, t53);
				let t61 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t60, 184);
				let t62 = splat(1u32);
				let t63 = ceq_r(t61, t62);
				let mut t64 = Z2;
				let t65 = t52 & t63;
				let t66 = t52 & !t63;
				if any(&t65) {
					let t67 = ix_on(t65, t53);
					let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 184);
					let t69 = ix_on(t65, t53);
					let t70 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t69, 184);
					let t71 = ix_on(t65, t53);
					let t72 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t71, 184);
					let t73: R<2>;
					let t74 = bits(&t65);
					if t74.count_ones() <= 2 {
						let t75 = words4(t68);
						let t76 = words2(t70);
						let t77 = words2(t72);
						let mut t78 = [0u32; 8];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, 0u32, t76[j], t77[j]);
							t78[j] = t80;
						}
						t73 = regs2(t78);
					} else {
						t73 = i45359ba2581b44fa(l, lid0, t65, t68, 0u32, t70, t72);
					}
					t64 = bsl_r(t65, t73, t64);
				}
				if any(&t66) {
					let t81 = ix_on(t66, t53);
					let t82 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t81, 184);
					let t83 = splat(4u32);
					let t84 = ceq_r(t82, t83);
					let mut t85 = Z2;
					let t86 = t66 & t84;
					let t87 = t66 & !t84;
					if any(&t86) {
						let t88 = ix_on(t86, t53);
						let t89 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t88, 184);
						let t90: R<2>;
						let t91 = bits(&t86);
						if t91.count_ones() <= 2 {
							let t92 = words2(t89);
							let mut t93 = [0u32; 8];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i9d92004fb9cc832b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t92[j]);
								t93[j] = t95;
							}
							t90 = regs2(t93);
						} else {
							let t96: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
							let t97: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
							let t98 = cat_w(lo(t96), lo(t97));
							let t99 = splat64(x0b as usize as u64) + t98;
							let t100 = cat_w(lo(t99), hi(t99));
							t90 = iddad7c691db1281e(l, lid0, t86, t100, t89);
						}
						t85 = bsl_r(t86, t90, t85);
					}
					if any(&t87) {
						let t101 = ix_on(t87, t53);
						let t102 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t101, 184);
						let t103 = splat(5u32);
						let t104 = ceq_r(t102, t103);
						let mut t105 = Z2;
						let t106 = t87 & t104;
						let t107 = t87 & !t104;
						if any(&t106) {
							let t108 = ix_on(t106, t53);
							let t109 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t108, 184);
							let t110 = ix_on(t106, t53);
							let t111 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t110, 184);
							let t112 = ix_on(t106, t53);
							let t113 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t112, 184);
							let t114: R<2> = lo(t113);
							let t115 = t111 + cat_w(t114, Z2);
							let t116 = ix_on(t106, t53);
							let t117 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t116, 184);
							let t118: R<4>;
							let t119 = bits(&t106);
							if t119.count_ones() <= 2 {
								let t120 = words4(t115);
								let t121 = words2(t117);
								let mut t122 = [0u32; 16];
								let mut t123 = t119;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as u64 as usize as *const u8, t121[j]);
									let t125: u64 = t124 as u64;
									t122[j] = t125 as u32;
									t122[8 + j] = (t125 >> 32) as u32;
								}
								t118 = regs4(t122);
							} else {
								t118 = i9429ea1a8ac414d9(l, lid0, t106, t115, t117);
							}
							let t126: R<2> = lo(t118);
							let t127 = t109 + t126;
							t105 = bsl_r(t106, t127, t105);
						}
						if any(&t107) {
							let t128 = ix_on(t107, t53);
							let t129 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t128, 184);
							t105 = bsl_r(t107, t129, t105);
						}
						t85 = bsl_r(t87, t105, t85);
					}
					t64 = bsl_r(t66, t85, t64);
				}
				x3 = t64;
				let t130 = ix_on(t52, t53);
				let t131 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t130, 184);
				let t132 = t131;
				let t133 = t131 + t62;
				let t134 = words2(t53);
				stj_u32(t52, t133, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t134[j] as usize * 184));
				let t135 = ix_on(t52, t53);
				let t136 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t135, 184);
				let t137 = clt_r(x3, t136);
				let t138 = ix_on(t52, t53);
				let t139 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t138, 184);
				let t140 = cge_r(x3, t139);
				let t141 = t137 | t140;
				let t142 = t52 & t141;
				if any(&t142) {
					t59 = t59 | t142;
				}
				let t143: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t52[r], live[r]), t59[r])));
				if any(&t143) {
					let t144 = ix_on(t143, t53);
					let t145 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t144, 184);
					let t146 = Z2;
					let t147 = ceq_r(t145, t146);
					let t148 = t143 & t147;
					let mut t149: R<2> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t53);
						let t151 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t150, 184);
						let t152: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
						let t153: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
						let t154 = cat_w(lo(t152), lo(t153));
						let t155 = splat64(x0b as usize as u64) + t154;
						let t156 = cat_w(lo(t155), hi(t155));
						let t157 = ia6772a5b8340fdd2(l, lid0, t148, t156, x0b.wrapping_add(16u64 as usize), x0i, x3, t151);
						let t158 = splat(0i32 as u32);
						let t159 = cne_r(t157, t158);
						t149 = bsl_r(t148, t159, t149);
					}
					let t160 = t143 & t149;
					if any(&t160) {
						let t161 = ix_on(t160, t53);
						let t162 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t161, 184);
						let t163 = words2(t53);
						stj_u32(t160, t162, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t163[j] as usize * 184));
						t59 = t59 | t160;
					}
					let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t143[r], live[r]), t59[r])));
					if any(&t164) {
						let t165 = ix_on(t164, t53);
						let t166 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t165, 184);
						let t167: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
						let t168: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
						let t169 = cat_w(lo(t167), lo(t168));
						let t170 = splat64(x0b as usize as u64) + t169;
						let t171 = cat_w(lo(t170), hi(t170));
						let t172 = ia6772a5b8340fdd2(l, lid0, t164, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
						let t173 = splat(0i32 as u32);
						let t174 = cne_r(t172, t173);
						let t175 = t164 & t174;
						if any(&t175) {
							t59 = t59 | t175;
						}
						let t176: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t59[r])));
						if any(&t176) {
							let t177 = ix_on(t176, t53);
							let t178 = ld_u64(x0b as *const u8, t177, 184);
							let t179 = ix_on(t176, t53);
							let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 184);
							let t181 = ix_on(t176, t53);
							let t182 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t181, 184);
							let t183 = i1b286aa3d6087ca1(l, lid0, t176, t178, t180, t182, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t184 = t176 & t183;
							{
								res = bsl_r(t184, x3, res);
								live = live & !t184;
							}
						}
					}
				}
				t52 = t52 & live;
			}
			let t185: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t185) {
				let t186 = iota(x0i);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t187, 184);
				let t189 = splat(4294967295u32);
				let t190 = ceq_r(t188, t189);
				let t191 = t185 & t190;
				{
					res = bsl_r(t191, t189, res);
					live = live & !t191;
				}
				let t192: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t185[r], live[r]), t2[r])));
				if any(&t192) {
					let t193 = ix_on(t192, t186);
					let t194 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t193, 184);
					ie9434a105c88cc9e(l, lid0, t192, x0b, x0i, t194);
				}
			}
		}
		let t195 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `wv_val`.
pub(super) unsafe fn i541528b3b06e398c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: i64, x3: *const u8, x4: u32, x5: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0: R<4>;
	if (((x0.wrapping_add(((x5) as u64) as usize) as *const u32).read_unaligned()) == (2u32)) {
		t0 = i5b85cc81b04d7fdc(l, lid0, live, x0, x1, x2, x3, x4, (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	} else {
		let t1 = i9c44fd97a340ad79(l, lid0, live, x0, x5);
		t0 = splat64(t1 as u64);
	}
	res = t0;
	return res;
}

/// `entry_col`.
#[inline]
pub(super) unsafe fn i5420a553dc7525b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x1) as u64) as usize) as *const u16).read_unaligned() as u32;
	return res;
}

/// `enc_min`.
#[inline]
pub(super) unsafe fn i5448c2ef59dd0f74(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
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

/// `sk_decode_in`.
pub(super) unsafe fn i544b2f19d30962d2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
	let mut x5 = [0u8; 24];
	let mut x16 = [0u8; 24];
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: i64 = 0;
	let mut x19: u64 = 0;
	let mut x20: i64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 24); }
	((x5.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(x2);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(x3);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut bool).write_unaligned(1i32 != 0);
	let t0 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	if ((((t0) as u32)) != (1u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t1 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
	x6 = t1 as u32;
	iea1a89895a6ffe6b(l, lid0, x0);
	let t2 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	(x0 as *mut u64).write_unaligned(t2);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t3 = i0f21845251b93e01(l, lid0, x5.as_mut_ptr() as *const u8);
		(x0.wrapping_add(80usize).wrapping_add((x7 as u64) as usize) as *mut u8).write_unaligned(t3);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t5 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
		let t6 = i8b094cc3a77ea835(l, lid0, t5);
		(x0.wrapping_add(336usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut i32).write_unaligned(t6 as i32);
		let t7 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
	if !(((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned()) {
		res = 0i32 != 0;
		return res;
	}
	if ((x6) == (0u32)) {
		if ((x9) > (64u64)) {
			res = 0i32 != 0;
			return res;
		}
		x10 = 0u32;
		loop {
			if !((x10 as u64) < x9) { break; }
			let t8 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t9 = i8b094cc3a77ea835(l, lid0, t8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t9);
			let t10 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			(x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t10 as i64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(x10.wrapping_add(1u32) as u64);
			let t11 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		if ((x6) == (1u32)) {
			let t12 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
			let t13 = i8b094cc3a77ea835(l, lid0, t12);
			(x0.wrapping_add(24usize) as *mut i64).write_unaligned(t13);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					(x0.wrapping_add(2384usize).wrapping_add((x11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
					let t14 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			(x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64);
			(x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64);
			x12 = 0u64;
			x13 = 0u64;
			't15: loop {
				if !(x13 < x9) { break; }
				x14 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				x12 = x12.wrapping_add(x14);
				let mut t16: bool = x13 > 0u64;
				if t16 {
					t16 = x14 == 0u64;
				}
				let mut t17: bool = t16;
				if !t17 {
					t17 = x12 >= 4096u64;
				}
				if t17 {
					res = 0i32 != 0;
					return res;
				}
				x15 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
				(x0.wrapping_add(2384usize).wrapping_add(x12.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x15 as u32);
				let t18 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				(x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64));
				(x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(x15.wrapping_mul(x15)));
				let t19 = x13;
				x13 = x13.wrapping_add(1u64);
			}
			(x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64);
			(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
		} else {
			if ((x6) == (2u32)) {
				if true { core::ptr::copy(x5.as_mut_ptr() as *const u8, (x16.as_mut_ptr() as *const u8) as *mut u8, 24); }
				x17 = 0u64;
				't20: loop {
					if !(x17 < x9) { break; }
					let t21 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					x18 = t21 as i64;
					let t22 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
					let t23 = i19fcaa672e9c3893(l, lid0, splat(u32::MAX), x18);
					if !(t23) {
						res = 0i32 != 0;
						return res;
					}
					let t24 = x17;
					x17 = x17.wrapping_add(1u64);
				}
				let mut t25: bool = x9 > 1024u64;
				if !t25 {
					t25 = !((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
				}
				if t25 {
					res = 0i32 != 0;
					return res;
				}
				id84be3b65dfadb76(l, lid0, splat(u32::MAX), x0);
				x19 = 0u64;
				loop {
					if !(x19 < x9) { break; }
					let t26 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					x20 = t26 as i64;
					let t27 = i5ad7abb50c6bcaf2(l, lid0, x16.as_mut_ptr() as *const u8);
					i86f4914f715e4109(l, lid0, splat(u32::MAX), x0, x20, t27);
					let t28 = x19;
					x19 = x19.wrapping_add(1u64);
				}
			} else {
				if ((x6) == (3u32)) {
					if !(x4) {
						i7d8b1704d682291d(l, lid0, splat(u32::MAX), x0);
					}
					x21 = 0u64;
					x22 = 0u64;
					't29: loop {
						if !(x22 < x9) { break; }
						x23 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						x21 = x21.wrapping_add(x23);
						let mut t30: bool = x22 > 0u64;
						if t30 {
							t30 = x23 == 0u64;
						}
						let mut t31: bool = t30;
						if !t31 {
							t31 = x21 >= 8192u64;
						}
						if t31 {
							res = 0i32 != 0;
							return res;
						}
						let t32 = i5ad7abb50c6bcaf2(l, lid0, x5.as_mut_ptr() as *const u8);
						(x0.wrapping_add(51536usize).wrapping_add(x21.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t32 as u32);
						let t33 = x22;
						x22 = x22.wrapping_add(1u64);
					}
					(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
					(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
				} else {
					res = 0i32 != 0;
					return res;
				}
			}
		}
	}
	let mut t34: bool = ((x5.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const bool).read_unaligned();
	if t34 {
		t34 = ((x5.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const u32).read_unaligned() == x3;
	}
	res = t34;
	return res;
}

/// `refs_header_inner`.
pub(super) unsafe fn i5454dc71762dab82(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1d8114d53f61549b(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `phase_enc`.
pub(super) unsafe fn i545abd91cc59a365(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<4>; 6] = [Z4; 6];
	let mut x10: [R<4>; 6] = [Z4; 6];
	let mut x11: [R<4>; 6] = [Z4; 6];
	let mut x12: [R<4>; 6] = [Z4; 6];
	let mut x13: [R<4>; 6] = [Z4; 6];
	let mut x14: [R<4>; 6] = [Z4; 6];
	let mut x16: [R<4>; 6] = [Z4; 6];
	let mut x15: [R<4>; 6] = [Z4; 6];
	let mut x17: [R<4>; 6] = [Z4; 6];
	let mut x18: [R<2>; 6] = [Z2; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z2; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z4; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 184);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 184);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 184);
	x4 = ia873f8fd66bbafc9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, t9, x2);
	let t10 = Z2;
	let t11 = ceq_r(x4, t10);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(72u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 184);
		let t15 = splat(2u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat(128u32);
			let t21 = x3 * t20;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t21[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
			t17 = bsl_r(t18, t22, t17);
		}
		{
			t17 = bsl_r(t19, t10, t17);
		}
		let t23 = ic63f7646e8e2e8e9(l, lid0, live, x0b.wrapping_add(72u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25 = x3 * t24;
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = t25 - t28;
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31 = x6 + t24;
		x7 = i3fbb7c903d16894b(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = ceq_r(x4, t32);
		x19 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36 = t34 - t35;
		x21 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39 = t38 - t35;
		x22 = i6b492f5d116eee6d(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = cgt_r(x6, t10);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z4;
		let t41 = live & x23;
		let t42 = live & !x23;
		if any(&t41) {
			let t43 = x6 - t35;
			let t44 = iae6bf2aa31b99726(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = bsl_w(t41, t44, t40);
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = bsl_w(t42, t45, t40);
		}
		x25 = t40;
		let mut t46 = Z4;
		let t47 = live & x23;
		let t48 = live & !x23;
		if any(&t47) {
			let t49 = x6 - t35;
			let t50 = i6b492f5d116eee6d(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = bsl_w(t47, t50, t46);
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = bsl_w(t48, t51, t46);
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54 = clt_r(t53, x4);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x19);
				let t58 = words4(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x27);
				t55 = i442736a7501b38d7(l, lid0, t52, t63, x19, x20);
			}
			let t64 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x9[t64] = bsl_w(t52, t55, x9[t64]);
			let t65 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t66: R<4>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = words4(x21);
				let t69 = words4(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				let t74 = splat(x27);
				t66 = i442736a7501b38d7(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<4>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = words4(x9[t65]);
				let t80 = words4(t66);
				let t81 = words2(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = regs4(t82);
			} else {
				t77 = ib8bc61976d86f639(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x10[t86] = bsl_w(t52, t77, x10[t86]);
			let t87 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = bsl_w(t52, t88, x11[t87]);
			let t89 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = bsl_w(t52, t90, x12[t89]);
			let t91: R<4>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = words4(x25);
				let t94 = words4(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = regs4(t95);
			} else {
				let t99 = splat(x27);
				t91 = i442736a7501b38d7(l, lid0, t52, t99, x25, x26);
			}
			let t100 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			x13[t100] = bsl_w(t52, t91, x13[t100]);
			let t101 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t102 = splat64(!0u64);
			x14[t101] = bsl_w(t52, t102, x14[t101]);
			let t103 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = bsl_w(t52, t104, x16[t103]);
			let t105 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t106 = splat64(0u64);
			x15[t105] = bsl_w(t52, t106, x15[t105]);
			let t107 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = bsl_w(t52, t108, x17[t107]);
			let t109 = (x27 as u64).wrapping_mul(4u64) as usize / 4;
			x18[t109] = bsl_r(t52, t10, x18[t109]);
			let t110 = t52 & live;
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113 = clt_r(x28, x7);
			t112 = t112 & t113;
			if !any(&t112) { break; }
			x29 = iae6bf2aa31b99726(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i6b492f5d116eee6d(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118 = x8 & t117;
			let t119 = x24 | t118;
			x24 = bsl_r(t112, t119, x24);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122 = clt_r(t121, x4);
				t120 = t120 & t122;
				if !any(&t120) { break; }
				let t123: R<4>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = words4(x29);
					let t126 = words4(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = regs4(t127);
				} else {
					let t131 = splat(x32);
					t123 = i442736a7501b38d7(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z4;
				let t135 = t120 & t133;
				let t136 = t120 & !t133;
				{
					t134 = bsl_w(t135, x33, t134);
				}
				{
					let t137 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t134 = bsl_w(t136, x11[t137], t134);
				}
				let t138 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x11[t138] = bsl_w(t120, t134, x11[t138]);
				let t139 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z4;
				let t142 = t120 & t140;
				let t143 = t120 & !t140;
				{
					t141 = bsl_w(t142, x33, t141);
				}
				{
					let t144 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
					t141 = bsl_w(t143, x12[t144], t141);
				}
				let t145 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x12[t145] = bsl_w(t120, t141, x12[t145]);
				let t146 = (x32 as u64).wrapping_mul(4u64) as usize / 4;
				let t147 = !x23;
				let t148 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t149 = ne64(x33, x13[t148]);
				let t150 = t147 | t149;
				let mut t151 = Z2;
				let t152 = t120 & t150;
				let t153 = t120 & !t150;
				{
					t151 = bsl_r(t152, t35, t151);
				}
				{
					t151 = bsl_r(t153, t10, t151);
				}
				let t154 = x18[t146] + t151;
				x18[t146] = bsl_r(t120, t154, x18[t146]);
				let t155 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x13[t155] = bsl_w(t120, x33, x13[t155]);
				let t156 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t157 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				let t158 = i3d2399c3f172273a(l, lid0, t120, x33, x9[t156], x28, x10[t157]);
				let t159 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_0 = x14[t159];
				let t160 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x35_8 = x16[t160];
				let t161 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_0 = x15[t161];
				let t162 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x36_8 = x17[t162];
				let mut t163 = [[0u8; 16]; 8];
				let t164 = words4(x35_0);
				let t165 = words4(x35_8);
				for j in 0..8 { (t163[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t164[8 + j] as u64) << 32 | t164[j] as u64); (t163[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t165[8 + j] as u64) << 32 | t165[j] as u64) as i64); }
				let t166 = i9d36d878d8d1dbaf(l, lid0, t120, t163.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t167 = ix_on(t120, t26);
				x35_0 = ld_u64((t166.as_ptr() as *const u8) as *const u8, t167, 16);
				let t168 = ix_on(t120, t26);
				x35_8 = ld_u64((t166.as_ptr() as *const u8).wrapping_add(8) as *const u8, t168, 16);
				let mut t169 = [[0u8; 16]; 8];
				let t170 = words4(x36_0);
				let t171 = words4(x36_8);
				for j in 0..8 { (t169[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t170[8 + j] as u64) << 32 | t170[j] as u64); (t169[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64); }
				let t172 = i1d982a365fc955e1(l, lid0, t120, t169.as_ptr() as *const u8, 0u32, t158.as_ptr() as *const u8, 0u32);
				let t173 = ix_on(t120, t26);
				x36_0 = ld_u64((t172.as_ptr() as *const u8) as *const u8, t173, 16);
				let t174 = ix_on(t120, t26);
				x36_8 = ld_u64((t172.as_ptr() as *const u8).wrapping_add(8) as *const u8, t174, 16);
				let t175 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x14[t175] = bsl_w(t120, x35_0, x14[t175]);
				let t176 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x16[t176] = bsl_w(t120, x35_8, x16[t176]);
				let t177 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x15[t177] = bsl_w(t120, x36_0, x15[t177]);
				let t178 = (x32 as u64).wrapping_mul(8u64) as usize / 8;
				x17[t178] = bsl_w(t120, x36_8, x17[t178]);
				let t179 = t120 & live;
				let t180 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t181 = t112 & live;
			let t182 = x28 + t35;
			let t183 = x28;
			x28 = t182;
		}
		x37 = 0u32;
		let mut t184 = live;
		loop {
			let t185 = splat(x37);
			let t186 = clt_r(t185, x4);
			t184 = t184 & t186;
			if !any(&t184) { break; }
			let t187: R<2>;
			let t188 = bits(&t184);
			if t188.count_ones() <= 2 {
				let t189 = words2(x2);
				let t190 = words2(x3);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(72u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184));
					let t194 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), t193, t189[j], t190[j], x37);
					t191[j] = t194;
				}
				t187 = regs2(t191);
			} else {
				let t195 = splat(x37);
				t187 = i9dc3d0eee19dc4fc(l, lid0, t184, x0b.wrapping_add(72u64 as usize), x0i, x2, x3, t195);
			}
			x38 = t187;
			let t196 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t197 = ix_on(t184, t0);
			let t198 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t197, 184);
			let t199: R<2> = lo(x38);
			let t200 = t198 + cat_w(t199, Z2);
			sta_u64(t200, t184, x11[t196]);
			let t201 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t202 = ix_on(t184, t0);
			let t203 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t202, 184);
			let t204 = splat(8u32);
			let t205 = x38 + t204;
			let t206: R<2> = lo(t205);
			let t207 = t203 + cat_w(t206, Z2);
			sta_u64(t207, t184, x12[t201]);
			let t208 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t209 = ix_on(t184, t0);
			let t210 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t209, 184);
			let t211 = splat(16u32);
			let t212 = x38 + t211;
			let t213: R<2> = lo(t212);
			let t214 = t210 + cat_w(t213, Z2);
			sta_u64(t214, t184, x14[t208]);
			let t215 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t216 = ix_on(t184, t0);
			let t217 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t216, 184);
			let t218 = splat(24u32);
			let t219 = x38 + t218;
			let t220: R<2> = lo(t219);
			let t221 = t217 + cat_w(t220, Z2);
			sta_u64(t221, t184, x16[t215]);
			let t222 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t223 = ix_on(t184, t0);
			let t224 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t223, 184);
			let t225 = splat(32u32);
			let t226 = x38 + t225;
			let t227: R<2> = lo(t226);
			let t228 = t224 + cat_w(t227, Z2);
			sta_u64(t228, t184, x15[t222]);
			let t229 = (x37 as u64).wrapping_mul(8u64) as usize / 8;
			let t230 = ix_on(t184, t0);
			let t231 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t230, 184);
			let t232 = splat(40u32);
			let t233 = x38 + t232;
			let t234: R<2> = lo(t233);
			let t235 = t231 + cat_w(t234, Z2);
			sta_u64(t235, t184, x17[t229]);
			let t236 = (x37 as u64).wrapping_mul(4u64) as usize / 4;
			let t237: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[r])));
			let mut t238 = Z2;
			let t239 = t184 & t237;
			let t240 = t184 & !t237;
			{
				let t241 = splat(65536u32);
				t238 = bsl_r(t239, t241, t238);
			}
			{
				t238 = bsl_r(t240, t10, t238);
			}
			let t242 = x18[t236] | t238;
			let t243 = ix_on(t184, t0);
			let t244 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t243, 184);
			let t245 = splat(56u32);
			let t246 = x38 + t245;
			let t247: R<2> = lo(t246);
			let t248 = t244 + cat_w(t247, Z2);
			sta_u32(t248, t184, t242);
			let t249 = t184 & live;
			let t250 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `probe_next`.
pub(super) unsafe fn i548dc5770f533e4d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = iota(x0i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t5, 184);
			let t7 = splat(3u32);
			let t8 = ceq_r(t6, t7);
			let t9 = ix_on(t3, t4);
			let t10 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t9, 184);
			let t11 = Z2;
			let t12 = cne_r(t10, t11);
			let t13 = t8 & t12;
			t3 = t3 & t13;
			if !any(&t3) { break; }
			let mut t14 = Z2;
			let t15 = ix_on(t3, t4);
			let t16 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t15, 184);
			let t17 = splat(1u32);
			x1 = t16 - t17;
			let t18 = ix_on(t3, t4);
			let t19 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t18, 184);
			x2 = t19 + x1;
			let t20 = ix_on(t3, t4);
			let t21 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
			let t22 = ix_on(t3, t4);
			let t23 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t22, 184);
			let t24 = splat(4u32);
			let t25 = t24 * x1;
			let t26: R<2> = lo(t25);
			let t27 = t23 + cat_w(t26, Z2);
			let t28 = t21 + t27;
			let t29 = lda_u32(t28, t3);
			let t30 = words2(t4);
			stj_u32(t3, t29, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t30[j] as usize * 184));
			let t31 = ix_on(t3, t4);
			let t32 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t31, 184);
			let t33: R<2> = R(core::array::from_fn(|r| vmulq_u32(t4[r], vdupq_n_u32(184))));
			let t34: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t4[r], vdupq_n_u32(184))));
			let t35 = cat_w(lo(t33), lo(t34));
			let t36 = splat64(x0b as usize as u64) + t35;
			let t37 = cat_w(lo(t36), hi(t36));
			let t38 = id297b8632873c4f7(l, lid0, t3, t37, x0b.wrapping_add(16u64 as usize), x0i, x2, t32);
			let t39 = splat(0i32 as u32);
			let t40 = cne_r(t38, t39);
			let t41 = t3 & t40;
			if any(&t41) {
				t14 = t14 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t14[r])));
			if any(&t42) {
				let t43 = ix_on(t42, t4);
				let t44 = ld_u64(x0b as *const u8, t43, 184);
				let t45 = ix_on(t42, t4);
				let t46 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t45, 184);
				let t47 = ix_on(t42, t4);
				let t48 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t47, 184);
				let t49 = ibd68caeebbf35278(l, lid0, t42, t44, t46, t48, x0b.wrapping_add(16u64 as usize), x0i, x2);
				let t50 = t42 & t49;
				{
					res = bsl_r(t50, x2, res);
					live = live & !t50;
				}
			}
			t3 = t3 & live;
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52 = t51;
			loop {
				let t53 = iota(x0i);
				let t54 = ix_on(t52, t53);
				let t55 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t54, 184);
				let t56 = ix_on(t52, t53);
				let t57 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t56, 184);
				let t58 = clt_r(t55, t57);
				t52 = t52 & t58;
				if !any(&t52) { break; }
				let mut t59 = Z2;
				let t60 = ix_on(t52, t53);
				let t61 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t60, 184);
				let t62 = splat(1u32);
				let t63 = ceq_r(t61, t62);
				let mut t64 = Z2;
				let t65 = t52 & t63;
				let t66 = t52 & !t63;
				if any(&t65) {
					let t67 = ix_on(t65, t53);
					let t68 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t67, 184);
					let t69 = ix_on(t65, t53);
					let t70 = ld_u32(x0b.wrapping_add(152u64 as usize) as *const u8, t69, 184);
					let t71 = ix_on(t65, t53);
					let t72 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t71, 184);
					let t73: R<2>;
					let t74 = bits(&t65);
					if t74.count_ones() <= 2 {
						let t75 = words4(t68);
						let t76 = words2(t70);
						let t77 = words2(t72);
						let mut t78 = [0u32; 8];
						let mut t79 = t74;
						while t79 != 0 {
							let j = t79.trailing_zeros() as usize;
							t79 &= t79 - 1;
							let t80 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, 0u32, t76[j], t77[j]);
							t78[j] = t80;
						}
						t73 = regs2(t78);
					} else {
						t73 = i45359ba2581b44fa(l, lid0, t65, t68, 0u32, t70, t72);
					}
					t64 = bsl_r(t65, t73, t64);
				}
				if any(&t66) {
					let t81 = ix_on(t66, t53);
					let t82 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t81, 184);
					let t83 = splat(4u32);
					let t84 = ceq_r(t82, t83);
					let mut t85 = Z2;
					let t86 = t66 & t84;
					let t87 = t66 & !t84;
					if any(&t86) {
						let t88 = ix_on(t86, t53);
						let t89 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t88, 184);
						let t90: R<2>;
						let t91 = bits(&t86);
						if t91.count_ones() <= 2 {
							let t92 = words2(t89);
							let mut t93 = [0u32; 8];
							let mut t94 = t91;
							while t94 != 0 {
								let j = t94.trailing_zeros() as usize;
								t94 &= t94 - 1;
								let t95 = i9d92004fb9cc832b(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(184)), t92[j]);
								t93[j] = t95;
							}
							t90 = regs2(t93);
						} else {
							let t96: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
							let t97: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
							let t98 = cat_w(lo(t96), lo(t97));
							let t99 = splat64(x0b as usize as u64) + t98;
							let t100 = cat_w(lo(t99), hi(t99));
							t90 = iddad7c691db1281e(l, lid0, t86, t100, t89);
						}
						t85 = bsl_r(t86, t90, t85);
					}
					if any(&t87) {
						let t101 = ix_on(t87, t53);
						let t102 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t101, 184);
						let t103 = splat(5u32);
						let t104 = ceq_r(t102, t103);
						let mut t105 = Z2;
						let t106 = t87 & t104;
						let t107 = t87 & !t104;
						if any(&t106) {
							let t108 = ix_on(t106, t53);
							let t109 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t108, 184);
							let t110 = ix_on(t106, t53);
							let t111 = ld_u64(x0b.wrapping_add(16u64 as usize).wrapping_add(32u64 as usize) as *const u8, t110, 184);
							let t112 = ix_on(t106, t53);
							let t113 = ld_u32(x0b.wrapping_add(168u64 as usize) as *const u8, t112, 184);
							let t114: R<2> = lo(t113);
							let t115 = t111 + cat_w(t114, Z2);
							let t116 = ix_on(t106, t53);
							let t117 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t116, 184);
							let t118: R<4>;
							let t119 = bits(&t106);
							if t119.count_ones() <= 2 {
								let t120 = words4(t115);
								let t121 = words2(t117);
								let mut t122 = [0u32; 16];
								let mut t123 = t119;
								while t123 != 0 {
									let j = t123.trailing_zeros() as usize;
									t123 &= t123 - 1;
									let t124 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as u64 as usize as *const u8, t121[j]);
									let t125: u64 = t124 as u64;
									t122[j] = t125 as u32;
									t122[8 + j] = (t125 >> 32) as u32;
								}
								t118 = regs4(t122);
							} else {
								t118 = i9429ea1a8ac414d9(l, lid0, t106, t115, t117);
							}
							let t126: R<2> = lo(t118);
							let t127 = t109 + t126;
							t105 = bsl_r(t106, t127, t105);
						}
						if any(&t107) {
							let t128 = ix_on(t107, t53);
							let t129 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t128, 184);
							t105 = bsl_r(t107, t129, t105);
						}
						t85 = bsl_r(t87, t105, t85);
					}
					t64 = bsl_r(t66, t85, t64);
				}
				x3 = t64;
				let t130 = ix_on(t52, t53);
				let t131 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t130, 184);
				let t132 = t131;
				let t133 = t131 + t62;
				let t134 = words2(t53);
				stj_u32(t52, t133, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t134[j] as usize * 184));
				let t135 = ix_on(t52, t53);
				let t136 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(44u64 as usize) as *const u8, t135, 184);
				let t137 = clt_r(x3, t136);
				let t138 = ix_on(t52, t53);
				let t139 = ld_u32(x0b.wrapping_add(16u64 as usize).wrapping_add(48u64 as usize) as *const u8, t138, 184);
				let t140 = cge_r(x3, t139);
				let t141 = t137 | t140;
				let t142 = t52 & t141;
				if any(&t142) {
					t59 = t59 | t142;
				}
				let t143: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t52[r], live[r]), t59[r])));
				if any(&t143) {
					let t144 = ix_on(t143, t53);
					let t145 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t144, 184);
					let t146 = Z2;
					let t147 = ceq_r(t145, t146);
					let t148 = t143 & t147;
					let mut t149: R<2> = t147;
					if any(&t148) {
						let t150 = ix_on(t148, t53);
						let t151 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t150, 184);
						let t152: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
						let t153: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
						let t154 = cat_w(lo(t152), lo(t153));
						let t155 = splat64(x0b as usize as u64) + t154;
						let t156 = cat_w(lo(t155), hi(t155));
						let t157 = id297b8632873c4f7(l, lid0, t148, t156, x0b.wrapping_add(16u64 as usize), x0i, x3, t151);
						let t158 = splat(0i32 as u32);
						let t159 = cne_r(t157, t158);
						t149 = bsl_r(t148, t159, t149);
					}
					let t160 = t143 & t149;
					if any(&t160) {
						let t161 = ix_on(t160, t53);
						let t162 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t161, 184);
						let t163 = words2(t53);
						stj_u32(t160, t162, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t163[j] as usize * 184));
						t59 = t59 | t160;
					}
					let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t143[r], live[r]), t59[r])));
					if any(&t164) {
						let t165 = ix_on(t164, t53);
						let t166 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t165, 184);
						let t167: R<2> = R(core::array::from_fn(|r| vmulq_u32(t53[r], vdupq_n_u32(184))));
						let t168: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t53[r], vdupq_n_u32(184))));
						let t169 = cat_w(lo(t167), lo(t168));
						let t170 = splat64(x0b as usize as u64) + t169;
						let t171 = cat_w(lo(t170), hi(t170));
						let t172 = id297b8632873c4f7(l, lid0, t164, t171, x0b.wrapping_add(16u64 as usize), x0i, x3, t166);
						let t173 = splat(0i32 as u32);
						let t174 = cne_r(t172, t173);
						let t175 = t164 & t174;
						if any(&t175) {
							t59 = t59 | t175;
						}
						let t176: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t59[r])));
						if any(&t176) {
							let t177 = ix_on(t176, t53);
							let t178 = ld_u64(x0b as *const u8, t177, 184);
							let t179 = ix_on(t176, t53);
							let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 184);
							let t181 = ix_on(t176, t53);
							let t182 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t181, 184);
							let t183 = ibd68caeebbf35278(l, lid0, t176, t178, t180, t182, x0b.wrapping_add(16u64 as usize), x0i, x3);
							let t184 = t176 & t183;
							{
								res = bsl_r(t184, x3, res);
								live = live & !t184;
							}
						}
					}
				}
				t52 = t52 & live;
			}
			let t185: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t185) {
				let t186 = iota(x0i);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t187, 184);
				let t189 = splat(4294967295u32);
				let t190 = ceq_r(t188, t189);
				let t191 = t185 & t190;
				{
					res = bsl_r(t191, t189, res);
					live = live & !t191;
				}
				let t192: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t185[r], live[r]), t2[r])));
				if any(&t192) {
					let t193 = ix_on(t192, t186);
					let t194 = ld_u32(x0b.wrapping_add(144u64 as usize) as *const u8, t193, 184);
					i7276a2d8e7686386(l, lid0, t192, x0b, x0i, t194);
				}
			}
		}
		let t195 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `ch_bound`.
pub(super) unsafe fn i54bcb1da4862f156(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(12u32);
	let mut t0 = live;
	loop {
		let t1 = clt_r(x4, x2);
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(2u32);
		let t3 = x4 + t2;
		let t4 = splat(4u32);
		let t5 = t4 * t3;
		let t6 = x1 + t5;
		let t7 = ix_on(t0, t6);
		x5 = ld_u32(x0 as *const u8, t7, 1);
		x6 = 0u32;
		let mut t8 = t0;
		loop {
			let t9 = splat(x6);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11 = splat(8u32);
			let t12 = x4 + t11;
			let t13 = splat(4u32.wrapping_mul(x6));
			x7 = t12 + t13;
			let t14 = cge_r(x7, x2);
			let t15 = t8 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t8 & live;
			if any(&t17) {
				let t18 = t4 * x7;
				let t19 = x1 + t18;
				let t20 = ix_on(t17, t19);
				let t21 = ld_u32(x0 as *const u8, t20, 1);
				let t22 = splat(1u32);
				let t23 = ceq_r(t21, t22);
				let t24 = t17 & t23;
				let mut t25: R<2> = t23;
				if any(&t24) {
					let t26 = x7 + t2;
					let t27: R<4>;
					let t28 = bits(&t24);
					if t28.count_ones() <= 2 {
						let t29 = words2(x1);
						let t30 = words2(t26);
						let mut t31 = [0u32; 16];
						let mut t32 = t28;
						while t32 != 0 {
							let j = t32.trailing_zeros() as usize;
							t32 &= t32 - 1;
							let t33 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x0, t29[j], t30[j]);
							let t34: u64 = t33 as u64;
							t31[j] = t34 as u32;
							t31[8 + j] = (t34 >> 32) as u32;
						}
						t27 = regs4(t31);
					} else {
						t27 = i89189c3cbb151930(l, lid0, t24, x0, x1, t26);
					}
					let t35 = eq64(t27, x3);
					t25 = bsl_r(t24, t35, t25);
				}
				let t36 = t17 & t25;
				{
					res = bsl_r(t36, x7, res);
					live = live & !t36;
				}
			}
			let t37 = t8 & live;
			let t38 = x6;
			x6 = x6.wrapping_add(1u32);
			t8 = t8 & live;
		}
		let t39 = t0 & live;
		if any(&t39) {
			let t40 = t4 * x5;
			let t41 = splat(8u32);
			let t42 = t41 + t40;
			x4 = x4 + t42;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t43 = splat(4294967295u32);
		res = bsl_r(live, t43, res);
		live = live & !live;
	}
	res
}

/// `k0_is_statement`.
pub(super) unsafe fn i54e2463060880eb8(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let mut t0 = splat(if x1 != 0u32 { u32::MAX } else { 0 });
	if (((x1) != (0u32))) {
		let t1 = ib8e24ae35c41914d(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
		let t2 = Z2;
		t0 = ceq_r(t1, t2);
	}
	let mut t3: R<2> = t0;
	if any(&t0) {
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i634a554b1170625f(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = i634a554b1170625f(l, lid0, t0, x0, x1);
		}
		t3 = bsl_r(t0, t4, t3);
	}
	res = t3;
	return res;
}

/// `member_kills`.
pub(super) unsafe fn i54ef49fc9387b7c1(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ia9be802e42a25c01(l, lid0, t5, x0b, x0i, x1b, x1i, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = i2479ca07a84346ca(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

