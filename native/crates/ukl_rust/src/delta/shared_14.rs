//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i685e3d869d06ecc0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x46: u32 = 0;
	let mut x55: u32 = 0;
	let mut x65: u32 = 0;
	let mut x73: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x47, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x56, mut x57, mut x58, mut x59, mut x60, mut x62, mut x63, mut x64, mut x66, mut x68, mut x69, mut x70, mut x71, mut x72, mut x74, mut x76, mut x77, mut x78, mut x79] = [Z2; 50];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x48, mut x61, mut x67, mut x75] = [Z4; 18];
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
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x18 = i0549925605f7a87b(l, lid0, live, x0, x5, x6, t26, t25, t25);
		let mut t27 = live;
		loop {
			let t28 = cne_r(x18, t1);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			x16 = i13051206617fb895(l, lid0, t27, x0, x18);
			x17 = i01879d3765351561(l, lid0, t27, x0, x18);
			x15 = 0i32 != 0;
			let t29 = splat(a2);
			let t30 = splat(4u32);
			let t31 = ib22974c45b223b2c(l, lid0, t27, t5, t29, x18, t30);
			let t32 = ne64(t31, x9);
			let t33 = t27 & t32;
			{
				let t34 = x14;
				x14 = x14 - t33;
				let t35 = splat(x3);
				let t36 = ceq_r(x14, t35);
				let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t36[r])));
				let t38 = t33 & t37;
				{
					x11 = bsl_r(t38, x18, x11);
					x12 = bsl_r(t38, x13, x12);
				}
			}
			let t39 = x13;
			x13 = x13 - t27;
			let t40 = t27 & live;
			let t41 = splat(if x15 { u32::MAX } else { 0 });
			x18 = i0549925605f7a87b(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42 = !x8;
		let t43 = x14 + t9;
		let t44 = splat(x3);
		let t45 = ceq_r(t44, t43);
		x19 = t42 & t45;
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = id7b66d95f84bac58(l, lid0, live, x0, x5, x6, t46, t47);
		let t48: R<2> = lo(x5);
		let t49 = x4 + t8;
		let t50 = words2(t49);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t50[j] as usize * 1));
		let t51: R<2> = lo(x6);
		let t52 = splat(4u32);
		let t53 = x4 + t52;
		let t54 = words2(t53);
		stj_u32(live, t51, |j| (x1 as *mut u8).add(t54[j] as usize * 1));
		let t55: R<2> = lo(x7);
		let t56 = splat(8u32);
		let t57 = x4 + t56;
		let t58 = words2(t57);
		stj_u32(live, t55, |j| (x1 as *mut u8).add(t58[j] as usize * 1));
		let t59 = i9c55bd4f44cc2fd3(l, lid0, live, x0, x5);
		let t60 = splat(12u32);
		let t61 = x4 + t60;
		let t62 = words2(t61);
		stj_u32(live, t59, |j| (x1 as *mut u8).add(t62[j] as usize * 1));
		let t63 = splat(16u32);
		let t64 = x4 + t63;
		let t65 = words2(t64);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t65[j] as usize * 1));
		let mut t66 = Z2;
		let t67 = live & x8;
		let t68 = live & !x8;
		{
			t66 = bsl_r(t67, t8, t66);
		}
		{
			let mut t69 = Z2;
			let t70 = t68 & x19;
			let t71 = t68 & !x19;
			{
				t69 = bsl_r(t70, t10, t69);
			}
			{
				t69 = bsl_r(t71, t9, t69);
			}
			t66 = bsl_r(t68, t69, t66);
		}
		let t72 = splat(20u32);
		let t73 = x4 + t72;
		let t74 = words2(t73);
		stj_u32(live, t66, |j| (x1 as *mut u8).add(t74[j] as usize * 1));
		let mut t75 = Z2;
		let t76 = live & x19;
		let t77 = live & !x19;
		{
			t75 = bsl_r(t76, t9, t75);
		}
		{
			t75 = bsl_r(t77, t8, t75);
		}
		let t78 = x13 + t75;
		let t79 = splat(24u32);
		let t80 = x4 + t79;
		let t81 = words2(t80);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t81[j] as usize * 1));
		let t82 = splat(28u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = splat(32u32);
		let t86 = x4 + t85;
		let t87 = words2(t86);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t87[j] as usize * 1));
		let t88 = splat(36u32);
		let t89 = x4 + t88;
		let t90 = words2(t89);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(40u32);
		let t92 = x4 + t91;
		let t93 = splat(x3);
		let t94 = words2(t92);
		stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(44u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		x21 = t60;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x25 = t25;
		x26 = t25;
		let t98 = live & x19;
		if any(&t98) {
			let t99 = t52 * x21;
			let t100 = x4 + t99;
			let t101 = splat(7u32);
			let t102 = words2(t100);
			stj_u32(t98, t101, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
			let t103: R<2> = lo(x7);
			let t104 = x21 + t9;
			let t105 = t52 * t104;
			let t106 = x4 + t105;
			let t107 = words2(t106);
			stj_u32(t98, t103, |j| (x1 as *mut u8).add(t107[j] as usize * 1));
			let t108 = x21 + t10;
			let t109 = t52 * t108;
			let t110 = x4 + t109;
			let t111 = words2(t110);
			stj_u32(t98, x20, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112 = splat(3u32);
			let t113 = x21 + t112;
			let t114 = t52 * t113;
			let t115 = x4 + t114;
			let t116 = splat(511u32);
			let t117 = words2(t115);
			stj_u32(t98, t116, |j| (x1 as *mut u8).add(t117[j] as usize * 1));
			let t118 = x21 + t52;
			let t119 = t52 * t118;
			let t120 = x4 + t119;
			let t121 = words2(t120);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t121[j] as usize * 1));
			let t122 = splat(5u32);
			let t123 = x21 + t122;
			let t124 = t52 * t123;
			let t125 = x4 + t124;
			let t126 = words2(t125);
			stj_u32(t98, t1, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = splat(6u32);
			let t128 = x21 + t127;
			let t129 = t52 * t128;
			let t130 = x4 + t129;
			let t131 = words2(t130);
			stj_u32(t98, t8, |j| (x1 as *mut u8).add(t131[j] as usize * 1));
			x27 = t8;
			x28 = 0u32;
			let mut t132 = t98;
			loop {
				let t133 = splat(x28);
				let t134 = clt_r(t133, x20);
				t132 = t132 & t134;
				if !any(&t132) { break; }
				let t135 = splat64(((-1i32) as i64) as u64);
				let t136 = splat64(((-1i32) as i64) as u64);
				let t137 = splat(x28);
				x29 = i49fdd61e589a0cc7(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138 = ceq_r(x29, t1);
				let t139 = t132 & t138;
				{
					res = bsl_r(t139, t56, res);
					live = live & !t139;
				}
				let t140 = t132 & live;
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z2);
					x31 = if44a73ca49bbc741(l, lid0, t140, x0, x5, t141, &mut x30);
					x32 = t8;
					let t142 = x21 + t56;
					let t143 = splat(4u32.wrapping_mul(x28));
					x33 = t142 + t143;
					let t144 = t52 * x33;
					let t145 = x4 + t144;
					let t146 = words2(t145);
					stj_u32(t140, t8, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
					let t147 = ceq_r(x31, t9);
					let t148 = t140 & t147;
					if any(&t148) {
						let t149: R<2>;
						let t150 = bits(&t148);
						if t150.count_ones() <= 2 {
							let t151 = words2(x4);
							let t152 = words2(x33);
							let t153 = words4(x30);
							let mut t154 = [0u32; 8];
							let mut t155 = t150;
							while t155 != 0 {
								let j = t155.trailing_zeros() as usize;
								t155 &= t155 - 1;
								let t156 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t151[j], t152[j], ((t153[8 + j] as u64) << 32 | t153[j] as u64) as i64);
								t154[j] = t156;
							}
							t149 = regs2(t154);
						} else {
							t149 = i54bcb1da4862f156(l, lid0, t148, x1, x4, x33, x30);
						}
						x34 = t149;
						let t157 = cne_r(x34, t1);
						let t158 = t148 & t157;
						if any(&t158) {
							x31 = bsl_r(t158, t112, x31);
							let t159 = x34 + t9;
							let t160 = t52 * t159;
							let t161 = x4 + t160;
							let t162 = ix_on(t158, t161);
							let t163 = ld_u32(x1 as *const u8, t162, 1);
							x32 = bsl_r(t158, t163, x32);
						}
						let t164 = t148 & !t157;
						{
							let t165: R<2>;
							let t166 = bits(&t164);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x28);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = i1810c14a5cd977f1(l, lid0, t164, 0u32, 254u32, x28);
								t165 = splat(t170);
							}
							x32 = bsl_r(t164, t165, x32);
						}
					}
					let t171 = t140 & !t147;
					if any(&t171) {
						let t172 = ceq_r(x31, t127);
						let t173 = t171 & t172;
						{
							res = bsl_r(t173, t127, res);
							live = live & !t173;
						}
						let t174 = t171 & !t172;
						if any(&t174) {
							let t175 = ceq_r(x31, t8);
							let t176 = t174 & t175;
							{
								res = bsl_r(t176, t56, res);
								live = live & !t176;
							}
						}
					}
					let t177 = t140 & live;
					if any(&t177) {
						let t178 = ceq_r(x31, t52);
						let t179 = ceq_r(x31, t122);
						let t180 = t178 | t179;
						let t181 = t177 & t180;
						{
							let t182 = splat(1u32.wrapping_shl(x28 as u32));
							let t183 = x27 | t182;
							x27 = bsl_r(t181, t183, x27);
						}
						let t184 = t52 * x33;
						let t185 = x4 + t184;
						let t186 = words2(t185);
						stj_u32(t177, x31, |j| (x1 as *mut u8).add(t186[j] as usize * 1));
						let t187 = x33 + t9;
						let t188 = t52 * t187;
						let t189 = x4 + t188;
						let t190 = words2(t189);
						stj_u32(t177, x32, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
						let t191: R<2> = lo(x30);
						let t192 = x33 + t10;
						let t193 = t52 * t192;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t177, t191, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = shr64(x30, 32u64 as u32);
						let t197: R<2> = lo(t196);
						let t198 = x33 + t112;
						let t199 = t52 * t198;
						let t200 = x4 + t199;
						let t201 = words2(t200);
						stj_u32(t177, t197, |j| (x1 as *mut u8).add(t201[j] as usize * 1));
					}
				}
				let t202 = t132 & live;
				let t203 = x28;
				x28 = x28.wrapping_add(1u32);
				t132 = t132 & live;
			}
			let t204 = t98 & live;
			if any(&t204) {
				let t205 = x21 + t101;
				let t206 = t52 * t205;
				let t207 = x4 + t206;
				let t208 = words2(t207);
				stj_u32(t204, x27, |j| (x1 as *mut u8).add(t208[j] as usize * 1));
				let t209 = t52 * x20;
				let t210 = t56 + t209;
				let t211 = x21 + t210;
				x21 = bsl_r(t204, t211, x21);
				x22 = bsl_r(t204, t9, x22);
				let t212 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = bsl_r(t204, t212, x24);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t213 = live;
			loop {
				let t214 = splat(x35);
				let t215 = clt_r(t214, x13);
				t213 = t213 & t215;
				if !any(&t213) { break; }
				let t216 = cne_r(x11, t1);
				let t217: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t216[r])));
				let t218 = t213 & t217;
				{
					x36 = bsl_r(t218, x11, x36);
				}
				let t219 = t213 & !t217;
				if any(&t219) {
					let t220 = i0549925605f7a87b(l, lid0, t219, x0, x5, x6, x23, x25, x26);
					x36 = bsl_r(t219, t220, x36);
					let t221 = ceq_r(x36, x11);
					let t222 = t219 & t221;
					if any(&t222) {
						let t223 = i13051206617fb895(l, lid0, t222, x0, x36);
						x25 = bsl_w(t222, t223, x25);
						let t224 = i01879d3765351561(l, lid0, t222, x0, x36);
						x26 = bsl_w(t222, t224, x26);
						let t225 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x23 = bsl_r(t222, t225, x23);
						let t226 = i0549925605f7a87b(l, lid0, t222, x0, x5, x6, x23, x25, x26);
						x36 = bsl_r(t222, t226, x36);
					}
					let t227 = i13051206617fb895(l, lid0, t219, x0, x36);
					x25 = bsl_w(t219, t227, x25);
					let t228 = i01879d3765351561(l, lid0, t219, x0, x36);
					x26 = bsl_w(t219, t228, x26);
					let t229 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x23 = bsl_r(t219, t229, x23);
				}
				x37 = i13051206617fb895(l, lid0, t213, x0, x36);
				x38 = i01879d3765351561(l, lid0, t213, x0, x36);
				let t230 = splat(a2);
				x39 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t52);
				let t231 = splat(5u32);
				x40 = ib22974c45b223b2c(l, lid0, t213, t5, t230, x36, t231);
				x41 = id7b66d95f84bac58(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[r])));
				let t233 = ceq_r(x11, t1);
				let t234 = eq64(x39, x9);
				let t235 = t233 | t234;
				let mut t236 = Z2;
				let t237 = t213 & t235;
				let t238 = t213 & !t235;
				{
					t236 = bsl_r(t237, t8, t236);
				}
				{
					let mut t239 = Z2;
					let t240 = t238 & x42;
					let t241 = t238 & !x42;
					{
						t239 = bsl_r(t240, t10, t239);
					}
					{
						let t242 = splat(3u32);
						t239 = bsl_r(t241, t242, t239);
					}
					t236 = bsl_r(t238, t239, t236);
				}
				x43 = t236;
				x44 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = 0u32;
				let mut t243 = t213;
				loop {
					let t244 = splat(x46);
					let t245 = clt_r(t244, x41);
					t243 = t243 & t245;
					if !any(&t243) { break; }
					let t246 = splat(x46);
					x47 = i49fdd61e589a0cc7(l, lid0, t243, x0, x5, x6, x37, x38, t246);
					let t247 = ceq_r(x47, t1);
					let t248 = t243 & t247;
					{
						res = bsl_r(t248, t56, res);
						live = live & !t248;
					}
					let t249 = t243 & live;
					if any(&t249) {
						let t250 = cat_w(lo(x47), Z2);
						x49 = if44a73ca49bbc741(l, lid0, t249, x0, x5, t250, &mut x48);
						let t251 = ceq_r(x49, t8);
						let t252 = t249 & t251;
						{
							res = bsl_r(t252, t56, res);
							live = live & !t252;
						}
						let t253 = t249 & live;
						if any(&t253) {
							let t254 = ceq_r(x49, t9);
							let t255 = t253 & t254;
							let mut t256: R<2> = t254;
							if any(&t255) {
								let t257: R<2>;
								let t258 = bits(&t255);
								if t258.count_ones() <= 2 {
									let t259 = words2(x4);
									let t260 = words2(x21);
									let t261 = words4(x48);
									let mut t262 = [0u32; 8];
									let mut t263 = t258;
									while t263 != 0 {
										let j = t263.trailing_zeros() as usize;
										t263 &= t263 - 1;
										let t264 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t259[j], t260[j], ((t261[8 + j] as u64) << 32 | t261[j] as u64) as i64);
										t262[j] = t264;
									}
									t257 = regs2(t262);
								} else {
									t257 = i54bcb1da4862f156(l, lid0, t255, x1, x4, x21, x48);
								}
								let t265 = ceq_r(t257, t1);
								t256 = bsl_r(t255, t265, t256);
							}
							let t266 = t253 & t256;
							{
								let t267 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x44 = bsl_r(t266, t267, x44);
							}
							let t268 = splat(6u32);
							let t269 = ceq_r(x49, t268);
							let t270 = t253 & t269;
							{
								let t271 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t270, t271, x45);
							}
						}
					}
					let t272 = t243 & live;
					let t273 = x46;
					x46 = x46.wrapping_add(1u32);
					t243 = t243 & live;
				}
				let t274 = t213 & live;
				if any(&t274) {
					let t275 = eq64(x39, x9);
					let mut t276 = Z2;
					let t277 = t274 & t275;
					let t278 = t274 & !t275;
					{
						t276 = bsl_r(t277, t1, t276);
					}
					if any(&t278) {
						let t279: R<2>;
						let t280 = bits(&t278);
						if t280.count_ones() <= 2 {
							let t281 = words4(x40);
							let t282 = words2(x41);
							let mut t283 = [0u32; 8];
							let mut t284 = t280;
							while t284 != 0 {
								let j = t284.trailing_zeros() as usize;
								t284 &= t284 - 1;
								let t285 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t281[8 + j] as u64) << 32 | t281[j] as u64) as i64, t282[j]);
								t283[j] = t285;
							}
							t279 = regs2(t283);
						} else {
							t279 = ia7d0f0f6849ad5f8(l, lid0, t278, x1, x40, x41);
						}
						t276 = bsl_r(t278, t279, t276);
					}
					x50 = t276;
					x53 = t8;
					let t286 = eq64(x39, x9);
					let t287 = t274 & t286;
					if any(&t287) {
						x54 = t1;
						x55 = 0u32;
						let mut t288 = t287;
						loop {
							let t289 = ceq_r(x54, t1);
							let t290: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x55 < 6u32 { u32::MAX } else { 0 }), t289[r])));
							t288 = t288 & t290;
							if !any(&t288) { break; }
							let t291: R<4>;
							let t292 = bits(&t288);
							if t292.count_ones() <= 2 {
								let mut t293 = [0u32; 16];
								let mut t294 = t292;
								while t294 != 0 {
									let j = t294.trailing_zeros() as usize;
									t294 &= t294 - 1;
									let t295 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
									let t296: u64 = t295 as u64;
									t293[j] = t296 as u32;
									t293[8 + j] = (t296 >> 32) as u32;
								}
								t291 = regs4(t293);
							} else {
								let t297 = i2d811dd0d40d6ed8(l, lid0, t288, x1, 7u32.wrapping_add(x55));
								t291 = splat64(t297 as u64);
							}
							let t298 = ne64(t291, splat64(0i64 as u64));
							let t299 = t288 & t298;
							let mut t300: R<2> = t298;
							if any(&t299) {
								let t301: R<4>;
								let t302 = bits(&t299);
								if t302.count_ones() <= 2 {
									let mut t303 = [0u32; 16];
									let mut t304 = t302;
									while t304 != 0 {
										let j = t304.trailing_zeros() as usize;
										t304 &= t304 - 1;
										let t305 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x55));
										let t306: u64 = t305 as u64;
										t303[j] = t306 as u32;
										t303[8 + j] = (t306 >> 32) as u32;
									}
									t301 = regs4(t303);
								} else {
									let t307 = i2d811dd0d40d6ed8(l, lid0, t299, x1, 7u32.wrapping_add(x55));
									t301 = splat64(t307 as u64);
								}
								let t308 = eq64(t301, x40);
								t300 = bsl_r(t299, t308, t300);
							}
							let t309 = t288 & t300;
							{
								let t310 = splat(x55);
								x54 = bsl_r(t309, t310, x54);
							}
							let t311 = t288 & live;
							let t312 = x55;
							x55 = x55.wrapping_add(1u32);
						}
						let t313 = ceq_r(x54, t1);
						let t314 = t287 & t313;
						{
							let t315 = splat(7u32);
							res = bsl_r(t314, t315, res);
							live = live & !t314;
						}
						let t316 = t287 & live;
						if any(&t316) {
							let t317 = x44 | x45;
							let t318 = t316 & t317;
							{
								res = bsl_r(t318, t231, res);
								live = live & !t318;
							}
							let t319 = t316 & live;
							if any(&t319) {
								x51 = bsl_r(t319, t231, x51);
								x52 = bsl_r(t319, x54, x52);
							}
						}
					}
					let t320 = t274 & !t286;
					if any(&t320) {
						let t321 = eq64(x39, x10);
						let t322 = t320 & t321;
						if any(&t322) {
							let t323 = !x42;
							let t324 = t323 & x44;
							let t325 = t322 & t324;
							{
								res = bsl_r(t325, t52, res);
								live = live & !t325;
							}
							let t326 = t322 & live;
							if any(&t326) {
								let mut t327 = Z2;
								let t328 = t326 & x42;
								let t329 = t326 & !x42;
								{
									t327 = bsl_r(t328, t9, t327);
								}
								{
									t327 = bsl_r(t329, t52, t327);
								}
								x51 = bsl_r(t326, t327, x51);
								let t330 = ceq_r(x50, t1);
								let mut t331 = Z2;
								let t332 = t326 & t330;
								let t333 = t326 & !t330;
								{
									let t334 = splat(255u32);
									t331 = bsl_r(t332, t334, t331);
								}
								{
									t331 = bsl_r(t333, x50, t331);
								}
								x52 = bsl_r(t326, t331, x52);
								x53 = bsl_r(t326, t9, x53);
							}
						}
						let t335 = t320 & !t321;
						if any(&t335) {
							let t336 = x44 & x24;
							let t337 = x42 | t336;
							let mut t338 = Z2;
							let t339 = t335 & t337;
							let t340 = t335 & !t337;
							{
								t338 = bsl_r(t339, t9, t338);
							}
							{
								let mut t341 = Z2;
								let t342 = t340 & x44;
								let t343 = t340 & !x44;
								{
									t341 = bsl_r(t342, t10, t341);
								}
								{
									let t344 = splat(3u32);
									t341 = bsl_r(t343, t344, t341);
								}
								t338 = bsl_r(t340, t341, t338);
							}
							x51 = bsl_r(t335, t338, x51);
							let t345 = ceq_r(x50, t1);
							let mut t346 = Z2;
							let t347 = t335 & t345;
							let t348 = t335 & !t345;
							{
								let t349 = splat(255u32);
								t346 = bsl_r(t347, t349, t346);
							}
							{
								t346 = bsl_r(t348, x50, t346);
							}
							x52 = bsl_r(t335, t346, x52);
						}
					}
					let t350 = t274 & live;
					if any(&t350) {
						x56 = t1;
						x57 = splat(255u32);
						let t351 = ceq_r(x51, t9);
						let t352 = ceq_r(x51, t10);
						let t353 = t351 | t352;
						let t354 = t350 & t353;
						if any(&t354) {
							let t355 = ceq_r(x50, t1);
							let mut t356 = Z2;
							let t357 = t354 & t355;
							let t358 = t354 & !t355;
							{
								t356 = bsl_r(t357, t1, t356);
							}
							if any(&t358) {
								let t359: R<2>;
								let t360 = bits(&t358);
								if t360.count_ones() <= 2 {
									let t361 = words2(x50);
									let mut t362 = [0u32; 8];
									let mut t363 = t360;
									while t363 != 0 {
										let j = t363.trailing_zeros() as usize;
										t363 &= t363 - 1;
										let t364 = icf4397005e52595b(l, lid0, splat(u32::MAX), t361[j]);
										t362[j] = t364;
									}
									t359 = regs2(t362);
								} else {
									t359 = i85d1fdb37ae7eb81(l, lid0, t358, x50);
								}
								t356 = bsl_r(t358, t359, t356);
							}
							x58 = t356;
							x59 = t1;
							let t365 = cne_r(x58, t1);
							let t366 = t354 & t365;
							if any(&t366) {
								x60 = i49fdd61e589a0cc7(l, lid0, t366, x0, x5, x6, x37, x38, x58);
								let t367 = cne_r(x60, t1);
								let t368 = t366 & t367;
								let mut t369: R<2> = t367;
								if any(&t368) {
									let t370 = cat_w(lo(x60), Z2);
									let t371 = if44a73ca49bbc741(l, lid0, t368, x0, x5, t370, &mut x61);
									let t372 = ceq_r(t371, t9);
									t369 = bsl_r(t368, t372, t369);
								}
								let t373 = t366 & t369;
								if any(&t373) {
									let t374: R<2>;
									let t375 = bits(&t373);
									if t375.count_ones() <= 2 {
										let t376 = words2(x4);
										let t377 = words2(x21);
										let t378 = words4(x61);
										let mut t379 = [0u32; 8];
										let mut t380 = t375;
										while t380 != 0 {
											let j = t380.trailing_zeros() as usize;
											t380 &= t380 - 1;
											let t381 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t376[j], t377[j], ((t378[8 + j] as u64) << 32 | t378[j] as u64) as i64);
											t379[j] = t381;
										}
										t374 = regs2(t379);
									} else {
										t374 = i54bcb1da4862f156(l, lid0, t373, x1, x4, x21, x61);
									}
									x62 = t374;
									let t382 = cne_r(x62, t1);
									let t383 = t373 & t382;
									if any(&t383) {
										let t384 = x62 + t9;
										let t385 = t52 * t384;
										let t386 = x4 + t385;
										let t387 = ix_on(t383, t386);
										x63 = ld_u32(x1 as *const u8, t387, 1);
										let t388: R<2>;
										let t389 = bits(&t383);
										if t389.count_ones() <= 2 {
											let t390 = words2(x63);
											let mut t391 = [0u32; 8];
											let mut t392 = t389;
											while t392 != 0 {
												let j = t392.trailing_zeros() as usize;
												t392 &= t392 - 1;
												let t393 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t390[j]);
												t391[j] = t393;
											}
											t388 = regs2(t391);
										} else {
											t388 = i08a8dcbf66ebc119(l, lid0, t383, x63);
										}
										let t394 = splat(6u32);
										let t395 = clt_r(t388, t394);
										let t396 = t383 & t395;
										let mut t397: R<2> = t395;
										if any(&t396) {
											let t398: R<2>;
											let t399 = bits(&t396);
											if t399.count_ones() <= 2 {
												let t400 = words2(x63);
												let mut t401 = [0u32; 8];
												let mut t402 = t399;
												while t402 != 0 {
													let j = t402.trailing_zeros() as usize;
													t402 &= t402 - 1;
													let t403 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t400[j]);
													t401[j] = t403;
												}
												t398 = regs2(t401);
											} else {
												t398 = i573ef13bf854d876(l, lid0, t396, x63);
											}
											let t404: R<2>;
											let t405 = bits(&t396);
											if t405.count_ones() <= 2 {
												let t406 = words2(x63);
												let mut t407 = [0u32; 8];
												let mut t408 = t405;
												while t408 != 0 {
													let j = t408.trailing_zeros() as usize;
													t408 &= t408 - 1;
													let t409 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t406[j]);
													t407[j] = t409;
												}
												t404 = regs2(t407);
											} else {
												t404 = i08a8dcbf66ebc119(l, lid0, t396, x63);
											}
											let t410: R<2>;
											let t411 = bits(&t396);
											if t411.count_ones() <= 2 {
												let t412 = words2(t404);
												let mut t413 = [0u32; 8];
												let mut t414 = t411;
												while t414 != 0 {
													let j = t414.trailing_zeros() as usize;
													t414 &= t414 - 1;
													let t415 = icf4397005e52595b(l, lid0, splat(u32::MAX), t412[j]);
													t413[j] = t415;
												}
												t410 = regs2(t413);
											} else {
												t410 = i85d1fdb37ae7eb81(l, lid0, t396, t404);
											}
											let t416 = ceq_r(t398, t410);
											t397 = bsl_r(t396, t416, t397);
										}
										let t417 = t383 & t397;
										{
											x59 = bsl_r(t417, x63, x59);
										}
									}
								}
							}
							let t418 = cne_r(x59, t1);
							let t419 = t354 & t418;
							{
								let t420: R<2>;
								let t421 = bits(&t419);
								if t421.count_ones() <= 2 {
									let t422 = words2(x59);
									let mut t423 = [0u32; 8];
									let mut t424 = t421;
									while t424 != 0 {
										let j = t424.trailing_zeros() as usize;
										t424 &= t424 - 1;
										let t425 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t422[j]);
										t423[j] = t425;
									}
									t420 = regs2(t423);
								} else {
									t420 = ia483ae27748a776f(l, lid0, t419, x59);
								}
								x57 = bsl_r(t419, t420, x57);
							}
							let t426 = t354 & !t418;
							{
								let t427 = splat(6u32);
								let t428 = ceq_r(x50, t427);
								let t429 = x8 & t428;
								let t430 = !t429;
								let t431 = t430 | x42;
								let t432 = t426 & t431;
								{
									x56 = bsl_r(t432, x22, x56);
									x57 = bsl_r(t432, x22, x57);
									let t433 = x22;
									x22 = x22 - t432;
								}
							}
						}
						let t434 = t52 * x21;
						let t435 = x4 + t434;
						let t436 = words2(t435);
						stj_u32(t350, x51, |j| (x1 as *mut u8).add(t436[j] as usize * 1));
						let t437: R<2> = lo(x40);
						let t438 = x21 + t9;
						let t439 = t52 * t438;
						let t440 = x4 + t439;
						let t441 = words2(t440);
						stj_u32(t350, t437, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
						let t442 = x21 + t10;
						let t443 = t52 * t442;
						let t444 = x4 + t443;
						let t445 = words2(t444);
						stj_u32(t350, x41, |j| (x1 as *mut u8).add(t445[j] as usize * 1));
						let t446: R<2> = R(core::array::from_fn(|r| vshlq_u32(x43[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t447 = x52 | t446;
						let t448: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t449 = t447 | t448;
						let t450 = splat(3u32);
						let t451 = x21 + t450;
						let t452 = t52 * t451;
						let t453 = x4 + t452;
						let t454 = words2(t453);
						stj_u32(t350, t449, |j| (x1 as *mut u8).add(t454[j] as usize * 1));
						let t455: R<2> = lo(x37);
						let t456 = x21 + t52;
						let t457 = t52 * t456;
						let t458 = x4 + t457;
						let t459 = words2(t458);
						stj_u32(t350, t455, |j| (x1 as *mut u8).add(t459[j] as usize * 1));
						let t460: R<2> = lo(x38);
						let t461 = x21 + t231;
						let t462 = t52 * t461;
						let t463 = x4 + t462;
						let t464 = words2(t463);
						stj_u32(t350, t460, |j| (x1 as *mut u8).add(t464[j] as usize * 1));
						let t465 = splat(6u32);
						let t466 = x21 + t465;
						let t467 = t52 * t466;
						let t468 = x4 + t467;
						let t469 = words2(t468);
						stj_u32(t350, x56, |j| (x1 as *mut u8).add(t469[j] as usize * 1));
						x64 = t8;
						x65 = 0u32;
						let mut t470 = t350;
						loop {
							let t471 = splat(x65);
							let t472 = clt_r(t471, x41);
							t470 = t470 & t472;
							if !any(&t470) { break; }
							let t473 = splat(x65);
							x66 = i49fdd61e589a0cc7(l, lid0, t470, x0, x5, x6, x37, x38, t473);
							let t474 = cat_w(lo(x66), Z2);
							x68 = if44a73ca49bbc741(l, lid0, t470, x0, x5, t474, &mut x67);
							x69 = t8;
							let t475 = x21 + t56;
							let t476 = splat(4u32.wrapping_mul(x65));
							x70 = t475 + t476;
							let t477 = t52 * x70;
							let t478 = x4 + t477;
							let t479 = words2(t478);
							stj_u32(t470, t8, |j| (x1 as *mut u8).add(t479[j] as usize * 1));
							let t480 = ceq_r(x68, t9);
							let t481 = t470 & t480;
							if any(&t481) {
								let t482: R<2>;
								let t483 = bits(&t481);
								if t483.count_ones() <= 2 {
									let t484 = words2(x4);
									let t485 = words2(x70);
									let t486 = words4(x67);
									let mut t487 = [0u32; 8];
									let mut t488 = t483;
									while t488 != 0 {
										let j = t488.trailing_zeros() as usize;
										t488 &= t488 - 1;
										let t489 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t484[j], t485[j], ((t486[8 + j] as u64) << 32 | t486[j] as u64) as i64);
										t487[j] = t489;
									}
									t482 = regs2(t487);
								} else {
									t482 = i54bcb1da4862f156(l, lid0, t481, x1, x4, x70, x67);
								}
								x71 = t482;
								let t490 = cne_r(x71, t1);
								let t491 = cge_r(x71, x21);
								let t492 = t490 & t491;
								let t493 = t481 & t492;
								if any(&t493) {
									x68 = bsl_r(t493, t450, x68);
									let t494 = x71 + t9;
									let t495 = t52 * t494;
									let t496 = x4 + t495;
									let t497 = ix_on(t493, t496);
									let t498 = ld_u32(x1 as *const u8, t497, 1);
									x69 = bsl_r(t493, t498, x69);
								}
								let t499 = t481 & !t492;
								if any(&t499) {
									let t500 = cne_r(x71, t1);
									let t501 = t499 & t500;
									if any(&t501) {
										x68 = bsl_r(t501, t10, x68);
										let t502 = x71 + t9;
										let t503 = t52 * t502;
										let t504 = x4 + t503;
										let t505 = ix_on(t501, t504);
										let t506 = ld_u32(x1 as *const u8, t505, 1);
										x69 = bsl_r(t501, t506, x69);
									}
									let t507 = t499 & !t500;
									{
										let t508 = cne_r(x50, t1);
										let t509 = x8 & t508;
										let t510 = splat(if x65 == 0u32 { u32::MAX } else { 0 });
										let t511 = t509 & t510;
										let t512 = t507 & t511;
										{
											let t513: R<2>;
											let t514 = bits(&t512);
											if t514.count_ones() <= 2 {
												let mut t515 = [0u32; 8];
												let mut t516 = t514;
												while t516 != 0 {
													let j = t516.trailing_zeros() as usize;
													t516 &= t516 - 1;
													let t517 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t515[j] = t517;
												}
												t513 = regs2(t515);
											} else {
												let t518 = i1810c14a5cd977f1(l, lid0, t512, 255u32, 255u32, 0u32);
												t513 = splat(t518);
											}
											x69 = bsl_r(t512, t513, x69);
										}
										let t519 = t507 & !t511;
										{
											let t520 = ceq_r(x50, t1);
											let mut t521 = Z2;
											let t522 = t519 & t520;
											let t523 = t519 & !t520;
											{
												let t524 = splat(254u32);
												t521 = bsl_r(t522, t524, t521);
											}
											{
												t521 = bsl_r(t523, x50, t521);
											}
											let t525: R<2>;
											let t526 = bits(&t519);
											if t526.count_ones() <= 2 {
												let t527 = words2(x57);
												let t528 = words2(t521);
												let mut t529 = [0u32; 8];
												let mut t530 = t526;
												while t530 != 0 {
													let j = t530.trailing_zeros() as usize;
													t530 &= t530 - 1;
													let t531 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t527[j], t528[j], x65);
													t529[j] = t531;
												}
												t525 = regs2(t529);
											} else {
												t525 = ice59b9c68fba87dd(l, lid0, t519, x57, t521, x65);
											}
											x69 = bsl_r(t519, t525, x69);
										}
									}
								}
							}
							let t532 = ceq_r(x68, t10);
							let t533 = ceq_r(x68, t52);
							let t534 = t532 | t533;
							let t535 = ceq_r(x68, t231);
							let t536 = t534 | t535;
							let t537 = t470 & t536;
							{
								let t538 = splat(1u32.wrapping_shl(x65 as u32));
								let t539 = x64 | t538;
								x64 = bsl_r(t537, t539, x64);
							}
							let t540 = t52 * x70;
							let t541 = x4 + t540;
							let t542 = words2(t541);
							stj_u32(t470, x68, |j| (x1 as *mut u8).add(t542[j] as usize * 1));
							let t543 = x70 + t9;
							let t544 = t52 * t543;
							let t545 = x4 + t544;
							let t546 = words2(t545);
							stj_u32(t470, x69, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<2> = lo(x67);
							let t548 = x70 + t10;
							let t549 = t52 * t548;
							let t550 = x4 + t549;
							let t551 = words2(t550);
							stj_u32(t470, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552 = shr64(x67, 32u64 as u32);
							let t553: R<2> = lo(t552);
							let t554 = x70 + t450;
							let t555 = t52 * t554;
							let t556 = x4 + t555;
							let t557 = words2(t556);
							stj_u32(t470, t553, |j| (x1 as *mut u8).add(t557[j] as usize * 1));
							let t558 = t470 & live;
							let t559 = x65;
							x65 = x65.wrapping_add(1u32);
						}
						let t560 = splat(7u32);
						let t561 = x21 + t560;
						let t562 = t52 * t561;
						let t563 = x4 + t562;
						let t564 = words2(t563);
						stj_u32(t350, x64, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
						let t565 = t52 * x41;
						let t566 = t56 + t565;
						let t567 = x21 + t566;
						x21 = bsl_r(t350, t567, x21);
						let t568 = ne64(x39, x9);
						let t569 = t350 & t568;
						{
							let t570 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t569, t570, x24);
						}
					}
				}
				let t571 = t213 & live;
				let t572 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = t213 & live;
			}
			if any(&live) {
				let t573 = live & x19;
				if any(&t573) {
					let t574 = t52 * x21;
					let t575 = x4 + t574;
					let t576 = words2(t575);
					stj_u32(t573, t56, |j| (x1 as *mut u8).add(t576[j] as usize * 1));
					let t577: R<2> = lo(x7);
					let t578 = x21 + t9;
					let t579 = t52 * t578;
					let t580 = x4 + t579;
					let t581 = words2(t580);
					stj_u32(t573, t577, |j| (x1 as *mut u8).add(t581[j] as usize * 1));
					let t582 = x21 + t10;
					let t583 = t52 * t582;
					let t584 = x4 + t583;
					let t585 = words2(t584);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t585[j] as usize * 1));
					let t586 = splat(3u32);
					let t587 = x21 + t586;
					let t588 = t52 * t587;
					let t589 = x4 + t588;
					let t590 = splat(255u32);
					let t591 = words2(t589);
					stj_u32(t573, t590, |j| (x1 as *mut u8).add(t591[j] as usize * 1));
					let t592 = x21 + t52;
					let t593 = t52 * t592;
					let t594 = x4 + t593;
					let t595 = words2(t594);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t595[j] as usize * 1));
					let t596 = splat(5u32);
					let t597 = x21 + t596;
					let t598 = t52 * t597;
					let t599 = x4 + t598;
					let t600 = words2(t599);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t600[j] as usize * 1));
					let t601 = splat(6u32);
					let t602 = x21 + t601;
					let t603 = t52 * t602;
					let t604 = x4 + t603;
					let t605 = words2(t604);
					stj_u32(t573, t1, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
					let t606 = splat(7u32);
					let t607 = x21 + t606;
					let t608 = t52 * t607;
					let t609 = x4 + t608;
					let t610 = words2(t609);
					stj_u32(t573, t8, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
					let t611 = x4 + t82;
					let t612 = words2(t611);
					stj_u32(t573, x22, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
					res = bsl_r(t573, t8, res);
					live = live & !t573;
				}
				if any(&live) {
					let t613 = t52 * x21;
					let t614 = x4 + t613;
					let t615 = splat(6u32);
					let t616 = words2(t614);
					stj_u32(live, t615, |j| (x1 as *mut u8).add(t616[j] as usize * 1));
					let t617: R<2> = lo(x7);
					let t618 = x21 + t9;
					let t619 = t52 * t618;
					let t620 = x4 + t619;
					let t621 = words2(t620);
					stj_u32(live, t617, |j| (x1 as *mut u8).add(t621[j] as usize * 1));
					let t622 = x21 + t10;
					let t623 = t52 * t622;
					let t624 = x4 + t623;
					let t625 = words2(t624);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
					let t626 = splat(3u32);
					let t627 = x21 + t626;
					let t628 = t52 * t627;
					let t629 = x4 + t628;
					let t630 = splat(255u32);
					let t631 = words2(t629);
					stj_u32(live, t630, |j| (x1 as *mut u8).add(t631[j] as usize * 1));
					let t632 = x21 + t52;
					let t633 = t52 * t632;
					let t634 = x4 + t633;
					let t635 = words2(t634);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t635[j] as usize * 1));
					let t636 = splat(5u32);
					let t637 = x21 + t636;
					let t638 = t52 * t637;
					let t639 = x4 + t638;
					let t640 = words2(t639);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t640[j] as usize * 1));
					let t641 = x21 + t615;
					let t642 = t52 * t641;
					let t643 = x4 + t642;
					let t644 = words2(t643);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					x72 = t8;
					x73 = 0u32;
					let mut t645 = live;
					loop {
						let t646 = splat(x73);
						let t647 = clt_r(t646, x20);
						t645 = t645 & t647;
						if !any(&t645) { break; }
						let t648 = splat64(((-1i32) as i64) as u64);
						let t649 = splat64(((-1i32) as i64) as u64);
						let t650 = splat(x73);
						x74 = i49fdd61e589a0cc7(l, lid0, t645, x0, x5, x6, t648, t649, t650);
						let t651 = ceq_r(x74, t1);
						let t652 = t645 & t651;
						{
							res = bsl_r(t652, t56, res);
							live = live & !t652;
						}
						let t653 = t645 & live;
						if any(&t653) {
							let t654 = cat_w(lo(x74), Z2);
							x76 = if44a73ca49bbc741(l, lid0, t653, x0, x5, t654, &mut x75);
							x77 = t8;
							let t655 = x21 + t56;
							let t656 = splat(4u32.wrapping_mul(x73));
							x78 = t655 + t656;
							let t657 = ceq_r(x76, t9);
							let t658 = t653 & t657;
							if any(&t658) {
								let t659: R<2>;
								let t660 = bits(&t658);
								if t660.count_ones() <= 2 {
									let t661 = words2(x4);
									let t662 = words2(x21);
									let t663 = words4(x75);
									let mut t664 = [0u32; 8];
									let mut t665 = t660;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t661[j], t662[j], ((t663[8 + j] as u64) << 32 | t663[j] as u64) as i64);
										t664[j] = t666;
									}
									t659 = regs2(t664);
								} else {
									t659 = i54bcb1da4862f156(l, lid0, t658, x1, x4, x21, x75);
								}
								x79 = t659;
								let t667 = ceq_r(x79, t1);
								let t668 = t658 & t667;
								{
									res = bsl_r(t668, t615, res);
									live = live & !t668;
								}
								let t669 = t658 & live;
								if any(&t669) {
									x76 = bsl_r(t669, t10, x76);
									let t670 = x79 + t9;
									let t671 = t52 * t670;
									let t672 = x4 + t671;
									let t673 = ix_on(t669, t672);
									let t674 = ld_u32(x1 as *const u8, t673, 1);
									x77 = bsl_r(t669, t674, x77);
								}
							}
							let t675 = t653 & !t657;
							if any(&t675) {
								let t676 = ceq_r(x76, t615);
								let t677 = t675 & t676;
								{
									res = bsl_r(t677, t615, res);
									live = live & !t677;
								}
								let t678 = t675 & !t676;
								if any(&t678) {
									let t679 = ceq_r(x76, t8);
									let t680 = t678 & t679;
									{
										res = bsl_r(t680, t56, res);
										live = live & !t680;
									}
								}
							}
							let t681 = t653 & live;
							if any(&t681) {
								let t682 = splat(1u32.wrapping_shl(x73 as u32));
								let t683 = x72 | t682;
								x72 = bsl_r(t681, t683, x72);
								let t684 = t52 * x78;
								let t685 = x4 + t684;
								let t686 = words2(t685);
								stj_u32(t681, x76, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
								let t687 = x78 + t9;
								let t688 = t52 * t687;
								let t689 = x4 + t688;
								let t690 = words2(t689);
								stj_u32(t681, x77, |j| (x1 as *mut u8).add(t690[j] as usize * 1));
								let t691: R<2> = lo(x75);
								let t692 = x78 + t10;
								let t693 = t52 * t692;
								let t694 = x4 + t693;
								let t695 = words2(t694);
								stj_u32(t681, t691, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
								let t696 = shr64(x75, 32u64 as u32);
								let t697: R<2> = lo(t696);
								let t698 = x78 + t626;
								let t699 = t52 * t698;
								let t700 = x4 + t699;
								let t701 = words2(t700);
								stj_u32(t681, t697, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
							}
						}
						let t702 = t645 & live;
						let t703 = x73;
						x73 = x73.wrapping_add(1u32);
						t645 = t645 & live;
					}
					if any(&live) {
						let t704 = splat(7u32);
						let t705 = x21 + t704;
						let t706 = t52 * t705;
						let t707 = x4 + t706;
						let t708 = words2(t707);
						stj_u32(live, x72, |j| (x1 as *mut u8).add(t708[j] as usize * 1));
						let t709 = x4 + t82;
						let t710 = words2(t709);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `merge_passes_again_inner`.
pub(super) unsafe fn i68697950b0c84c94(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
						let t23 = i01e670ff6be8f649(l, lid0, arg0, t19, t20, x3, t21, t22);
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
								let t41 = ib95c0bf23d04638e(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = regs2(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ib95c0bf23d04638e(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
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

/// `enc_region`.
pub(super) unsafe fn i68732970d93581a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<2>, x5: u32, x6: R<2>, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(words2(x1)[j]);
	}
	let t1 = bits(&live);
	if t1 != 0 {
	    let j = 31 - t1.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(x2)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = bits(&live);
	if t2 != 0 {
	    let j = 31 - t2.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	let t3 = bits(&live);
	if t3 != 0 {
	    let j = 31 - t3.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(words2(x6)[j]);
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	let t4 = splat(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t5 = t4 + x2;
	let t6 = bits(&live);
	if t6 != 0 {
	    let j = 31 - t6.leading_zeros() as usize;
	    ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
	}
}

/// `sk_page_at`.
pub(super) unsafe fn i68763132ef77cfc5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2 = t0 & t1;
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4 = t2 & t3;
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8: R<2> = lo(x2);
		t5 = bsl_r(t6, t8, t5);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = bsl_r(t7, t9, t5);
	}
	res = t5;
	return res;
}

/// `cache_next`.
#[inline]
pub(super) unsafe fn i691bc2074e04df60(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add((x1.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
	res = x1.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x2).wrapping_add(7u32) & (!7u32)).wrapping_add(8u32.wrapping_mul(x3));
	return res;
}

/// `semi_change_semi_items_inner`.
pub(super) unsafe fn i69531842fd031137(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ifbc28ab93f782049(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ifbc28ab93f782049(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `src_item`.
pub(super) unsafe fn i696395b5cbe3b5a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i73e42819266dde6d(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = t1 & t2;
		if !any(&t1) { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t3: R<2>;
		let t4 = bits(&t1);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), x4.as_mut_ptr() as *const u8);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i90ec3571dd8c45c9(l, lid0, t1, x4.as_mut_ptr() as *const u8);
			t3 = splat(t8);
		}
		x7 = t3;
		let t9 = splat(x6);
		let t10 = t9 + x7;
		let t11 = clt_r(x1, t10);
		let t12 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t13 = t11 | t12;
		let t14 = t1 & t13;
		if any(&t14) {
			let t15 = splat(x6);
			let t16 = cge_r(x1, t15);
			(*x3) = bsl_r(t14, t16, *x3);
			let mut t17 = Z2;
			let t18 = t14 & (*x3);
			let t19 = t14 & !(*x3);
			if any(&t18) {
				let t20: R<2>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 8];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t25 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t24);
						t22[j] = t25;
					}
					t20 = regs2(t22);
				} else {
					let t26: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t27 = i155e2e3d3c310fd2(l, lid0, t18, t26);
					t20 = splat(t27);
				}
				let t28 = t20 + x1;
				let t29 = splat(x6);
				let t30 = t28 - t29;
				let t31: R<4>;
				let t32 = bits(&t18);
				if t32.count_ones() <= 2 {
					let t33 = words2(t30);
					let mut t34 = [0u32; 16];
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t37 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), t36, t33[j], 1u32);
						t34[j] = vgetq_lane_u32::<0>(t37[0]);
						t34[8 + j] = vgetq_lane_u32::<0>(t37[2]);
					}
					t31 = regs4(t34);
				} else {
					let t38: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t39 = splat64(t38 as usize as u64);
					let t40 = splat(1u32);
					t31 = iafb2cfadabd7f763(l, lid0, t18, t39, t30, t40);
				}
				let t41: R<2> = lo(t31);
				t17 = bsl_r(t18, t41, t17);
			}
			{
				let t42 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t43 = t42 + x1;
				t17 = bsl_r(t19, t43, t17);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t14, t17, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t44 = words2(t14);
			for j in 0..8 { if t44[j] != 0 { res[j] = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t14;
		}
		let t45 = t1 & live;
		if any(&t45) {
			let t46 = splat(x6);
			let t47 = t46 + x7;
			x1 = x1 - t47;
			let t48 = i73e42819266dde6d(l, lid0, t45, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
			if any(&t45) { core::ptr::copy(t48.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		}
		let t49 = t1 & live;
		let t50 = x5;
		x5 = x5.wrapping_add(1u32);
		t1 = t1 & live;
	}
	res
}

/// `cache_sizes`.
pub(super) unsafe fn i69825a8425b8a772(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i4cdfbbebd37ec974(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `enc_bits`.
#[inline]
pub(super) unsafe fn i69949aa638a9c874(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i0cfeab65699c236e(l, lid0, live, x0);
	let t1 = splat(64u32);
	res = t1 - t0;
	return res;
}

/// `sk_few_remove`.
pub(super) unsafe fn i69fb0dbee3ba0dd2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) -> R<4> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if (x3 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned() { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3 = ne64(splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x1);
		let t4 = t0 & t3;
		if any(&t4) {
			t2 = t2 | t4;
		}
		let t5: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t5) {
			if (((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
				let t6 = splat64(((-1i32) as i64) as u64);
				res = bsl_w(t5, t6, res);
				live = live & !t5;
			}
			let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t5[r], live[r]), t2[r])));
			if any(&t7) {
				let t8: i64;
				if ((((x0.wrapping_add(1360usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()).wrapping_sub(x2)) > (0i64)) {
					t8 = (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_sub(x2);
				} else {
					t8 = 0i64;
				}
				if any(&t7) { (x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(t8); }
				let t9 = splat64((x0.wrapping_add(1360usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64);
				res = bsl_w(t7, t9, res);
				live = live & !t7;
			}
		}
		let t10 = t0 & live;
		let t11 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat64(((-1i32) as i64) as u64);
		res = bsl_w(live, t12, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i6a4a96988d5c3e82(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ia743c294800091de(l, lid0, live, x0, &mut (*x1), 0u32, x2);
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i6a77f5b9a2577c76(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(48u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `delta_runs_slots`.
pub(super) unsafe fn i6a8e7296763d5c50(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i6ace19d42906bf5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x0, x1);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `enc_b`.
pub(super) unsafe fn i6b492f5d116eee6d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = x3 & t4;
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11 = t10 + x2;
		let t12 = i843ae6d3a7f54909(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = bsl_w(t7, t12, t6);
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = bsl_w(t8, t13, t6);
	}
	res = t6;
	return res;
}

/// `wv_holds`.
pub(super) unsafe fn i6bc203a7915a90af(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: u32, x5: R<2>) -> R<2> {
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = Z2;
	let t1 = ia1359a0fdae0f49b(l, lid0, live, x5, t0);
	let t2 = iota(x4);
	x6 = i93e420f144ec6cbe(l, lid0, live, x0, x1, x2, x3, t2, t1);
	let t3 = splat(1u32);
	let t4 = ia1359a0fdae0f49b(l, lid0, live, x5, t3);
	x7 = i93e420f144ec6cbe(l, lid0, live, x0, x1, x2, x3, t2, t4);
	let t5 = splat64(x0 as usize as u64);
	x8 = i64766a7a4af7cd88(l, lid0, live, t5, x5);
	let t6 = ceq_r(x8, t0);
	let t7 = live & t6;
	{
		let t8 = eq64(x6, x7);
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ceq_r(x8, t3);
		let t10 = live & t9;
		{
			let t11 = ne64(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13 = ceq_r(x8, t12);
			let t14 = live & t13;
			{
				let t15 = lt64s(x6, x7);
				res = bsl_r(t14, t15, res);
				live = live & !t14;
			}
			if any(&live) {
				let t16 = splat(3u32);
				let t17 = ceq_r(x8, t16);
				let t18 = live & t17;
				{
					let t19 = ge64s(x7, x6);
					res = bsl_r(t18, t19, res);
					live = live & !t18;
				}
				if any(&live) {
					let t20 = splat(4u32);
					let t21 = ceq_r(x8, t20);
					let t22 = live & t21;
					{
						let t23 = lt64s(x7, x6);
						res = bsl_r(t22, t23, res);
						live = live & !t22;
					}
					if any(&live) {
						let t24 = ge64s(x6, x7);
						res = bsl_r(live, t24, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn i6c144efc17215b7f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 304] {
	let mut x2 = [0u8; 304];
	let mut live = k;
	let mut res: [u8; 304] = [0u8; 304];
	if !any(&live) { return res; }
	let t0 = i506ec0c0a150216d(l, lid0, live, x0);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8) as *mut u8, 216); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *mut u32).write_unaligned(t1);
	let t2 = i84a6dbccb467aa3f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t2.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(232usize) as *mut u8, 72); }
	let t3 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(232usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(224usize) as *mut u32).write_unaligned((x1.wrapping_add((((x2.as_mut_ptr() as *const u8).wrapping_add(216usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(1u32);
	loop {
		if !(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned() < ((x2.as_mut_ptr() as *const u8).wrapping_add(220usize) as *const u32).read_unaligned()) { break; }
		((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *mut u32).write_unaligned(((x2.as_mut_ptr() as *const u8).wrapping_add(228usize) as *const u32).read_unaligned().wrapping_mul(2u32));
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 304]).read_unaligned();
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i6c6cbda842359405(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie527b10443531526(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `merge_header_items_inner`.
pub(super) unsafe fn i6c8d572715837901(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idfc176ee4725f05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idfc176ee4725f05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_stride`.
#[inline]
pub(super) unsafe fn i6c8d9ff3a92adc0d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = 4u32.wrapping_add((x0.wrapping_add(496usize) as *const u32).read_unaligned());
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn i6cd2522239985681(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = Z2;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i20806e5a1a1214f9(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `wv_step`.
pub(super) unsafe fn i6ce1f8fa7d5fa41e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i3235ebf0dfd9f4aa(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words4(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x4);
				let mut x4_j: u32 = t9[j];
				let t10 = words2(x5);
				let mut x5_j: u32 = t10[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t11: bool = x6_j < x2;
					if t11 {
						t11 = x6_j < x4_j;
					}
					if !t11 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t12 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t13 = words2(x5);
				t13[j] = x5_j as u32;
				x5 = regs2(t13);
			}
			break;
		}
		let t14 = splat(x6);
		let t15 = clt_r(t14, x4);
		let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x6 < x2 { u32::MAX } else { 0 }), t15[r])));
		t5 = t5 & t16;
		if !any(&t5) { break; }
		let t17 = splat(8u32);
		let t18 = x5 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		let t21 = lda_u32(t20, t5);
		let t22 = splat(4u32);
		let t23 = t22 * t21;
		let t24 = t17 + t23;
		let t25 = t22 * t24;
		let t26 = x5 + t25;
		x5 = bsl_r(t5, t26, x5);
		let t27 = t5 & live;
		let t28 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `phase_encplan`.
pub(super) unsafe fn i6d06b8ac7c86b3e6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
	let mut x18 = [0u8; 64];
	let mut x19 = [0u8; 64];
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let [mut x9, mut x29] = [Z2; 2];
	let [mut x25, mut x26, mut x24_0, mut x24_8] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = (x0.wrapping_add(32usize).wrapping_add(16usize) as *const *const u8).read_unaligned();
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(0u32);
	((x0.wrapping_add(72usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(72usize).wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
	x4 = 0u32;
	loop {
		if !(x4 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned()) { break; }
		x5 = 0u32;
		loop {
			if !(x5 < 2u32) { break; }
			let t0 = ib6441c6d05f1949b(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			let t1 = if8cd1d344a5c367a(l, lid0, live, x0.wrapping_add(72usize), x4, x5);
			i05eb755678f46d75(l, lid0, live, x0, t0.as_ptr(), t1);
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x6 = (x1.wrapping_add(392usize) as *const u64).read_unaligned() as u32;
	if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		x7 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(8u32), 4u32);
		x8 = 0u32;
		let mut t4 = live;
		loop {
			let t5 = splat(if x8 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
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
					let t10 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
					t8[j] = t10;
				}
				t6 = regs2(t8);
			} else {
				let t11 = ie0ed307f4b175115(l, lid0, t4, x1, x7.wrapping_add(x8.wrapping_mul(24u32)).wrapping_add(16u32), 8u32);
				t6 = splat(t11);
			}
			x9 = t6;
			x10 = 0u32;
			let mut t12 = t4;
			loop {
				let t13 = splat(if x10 < (x0.wrapping_add(72usize).wrapping_add(96usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = splat(x10.wrapping_mul(64u32));
				let t15 = x9 + t14;
				let t16: R<2>;
				let t17 = bits(&t12);
				if t17.count_ones() <= 2 {
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x8, x10, 0u32);
						t18[j] = t20;
					}
					t16 = regs2(t18);
				} else {
					let t21 = ic93a6a85e86a1c42(l, lid0, t12, x0.wrapping_add(72usize), x8, x10, 0u32);
					t16 = splat(t21);
				}
				let t22 = i0c792eab0a3eda2b(l, lid0, t12, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t16);
				let t23 = Z2;
				let t24 = i31152829ae00169e(l, lid0, t12, x1, x0.wrapping_add(72usize), t15, t22.as_ptr(), t23, x8, t23, x10, arg5);
				let t25 = !t24;
				let t26 = t12 & t25;
				{
					live = live & !t26;
				}
				let t27 = t12 & live;
				let t28 = x10;
				x10 = x10.wrapping_add(1u32);
				t12 = t12 & live;
			}
			let t29 = t4 & live;
			let t30 = x8;
			x8 = x8.wrapping_add(1u32);
			t4 = t4 & live;
		}
		if any(&live) {
			return;
		}
	}
	if any(&live) {
		x11 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(32u32), 8u32);
		x12 = ie0ed307f4b175115(l, lid0, live, x1, x6.wrapping_add(40u32), 8u32);
		x13 = 0u32;
		let mut t31 = live;
		loop {
			let t32 = splat(if x13 < (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			t31 = t31 & t32;
			if !any(&t31) { break; }
			let mut t33 = Z2;
			x14 = x11.wrapping_add(x13.wrapping_mul(136u32));
			if (((x0.wrapping_add(72usize).wrapping_add(72usize) as *const u32).read_unaligned()) == (3u32)) {
				x15 = (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned().wrapping_add(x13);
				let t34: R<2>;
				let t35 = bits(&t31);
				if t35.count_ones() <= 2 {
					let mut t36 = [0u32; 8];
					let mut t37 = t35;
					while t37 != 0 {
						let j = t37.trailing_zeros() as usize;
						t37 &= t37 - 1;
						let t38 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t36[j] = t38;
					}
					t34 = regs2(t36);
				} else {
					let t39 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t34 = splat(t39);
				}
				let t40 = iedf2deec86078285(l, lid0, t31, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t34);
				let t41: R<2>;
				let t42 = bits(&t31);
				if t42.count_ones() <= 2 {
					let mut t43 = [0u32; 8];
					let mut t44 = t42;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
						let t46 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t45, 0u32, 0u32);
						t43[j] = t46;
					}
					t41 = regs2(t43);
				} else {
					let t47: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(x15);
					let t48 = ic93a6a85e86a1c42(l, lid0, t31, x0.wrapping_add(72usize), t47, 0u32, 0u32);
					t41 = splat(t48);
				}
				let t49 = splat(56u32);
				let t50 = t41 + t49;
				let t51 = ix_on(t31, t50);
				let t52 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t51, 1);
				let t53 = i708b60f102502794(l, lid0, t31, t40.as_ptr(), t52);
				let t54 = iota(0u32);
				let t55 = ix_on(t31, t54);
				let t56 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t55, 64);
				let t57 = splat(5u32);
				let t58 = ceq_r(t56, t57);
				let mut t59 = Z2;
				let t60 = t31 & t58;
				let t61 = t31 & !t58;
				{
					let t62 = splat(2u32);
					t59 = bsl_r(t60, t62, t59);
				}
				{
					let t63 = Z2;
					t59 = bsl_r(t61, t63, t59);
				}
				let t64 = ix_on(t31, t54);
				let t65 = ld_u32((t53.as_ptr() as *const u8) as *const u8, t64, 64);
				let t66 = ceq_r(t65, t57);
				let mut t67 = Z2;
				let t68 = t31 & t66;
				let t69 = t31 & !t66;
				{
					let t70 = splat(x15);
					t67 = bsl_r(t68, t70, t67);
				}
				{
					let t71 = Z2;
					t67 = bsl_r(t69, t71, t67);
				}
				let t72 = splat(x14.wrapping_add(8u32));
				let t73 = i38547f50d150f692(l, lid0, t31, x1, x0.wrapping_add(72usize), t72, t53.as_ptr() as *const u8, 0u32, t59, x13, t67, 0u32, arg5);
				let t74 = !t73;
				let t75 = t31 & t74;
				{
					live = live & !t75;
				}
				let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
				if any(&t76) {
					t33 = t33 | t76;
				}
			}
			let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t31[r], live[r]), t33[r])));
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					let t83 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t78 = splat(t83);
				}
				let t84 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t78);
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
				if any(&t77) { core::ptr::copy(t84.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
				x20 = 0u32;
				x21 = 0u32;
				x22 = 0u32;
				x23 = 0u32;
				let t85: R<2>;
				let t86 = bits(&t77);
				if t86.count_ones() <= 2 {
					let mut t87 = [0u32; 8];
					let mut t88 = t86;
					while t88 != 0 {
						let j = t88.trailing_zeros() as usize;
						t88 &= t88 - 1;
						let t89 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
						t87[j] = t89;
					}
					t85 = regs2(t87);
				} else {
					let t90 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 0u32);
					t85 = splat(t90);
				}
				let t91 = iedf2deec86078285(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t85);
				let t92 = splat64((t91.as_ptr() as *const i64).read_unaligned() as u64);
				x24_0 = bsl_w(t77, t92, x24_0);
				let t93 = splat64((t91.as_ptr().wrapping_add(8) as *const i64).read_unaligned() as u64);
				x24_8 = bsl_w(t77, t93, x24_8);
				x25 = x24_8 - x24_0;
				let mut t94 = splat(if (x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned() >= 2u32 { u32::MAX } else { 0 });
				if ((((x0.wrapping_add(72usize).wrapping_add(64usize) as *const u32).read_unaligned()) >= (2u32))) {
					let t95 = lt64s(x24_8, x24_0);
					let mut t96 = Z2;
					let t97 = t77 & t95;
					let t98 = t77 & !t95;
					{
						let t99 = splat(0i32 as u32);
						t96 = bsl_r(t97, t99, t96);
					}
					{
						let t100 = ge64(x25, splat64(1u64.wrapping_shl(18u64 as u32)));
						let t101: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t100[r])));
						t96 = bsl_r(t98, t101, t96);
					}
					t94 = tst_r(t96, t96);
				}
				let t102 = t94 & t77;
				if any(&t102) {
					let t103: R<4>;
					let t104 = bits(&t77);
					if t104.count_ones() <= 2 {
						let mut t105 = [0u32; 16];
						let mut t106 = t104;
						while t106 != 0 {
							let j = t106.trailing_zeros() as usize;
							t106 &= t106 - 1;
							let t107 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
							let t108: u64 = t107;
							t105[j] = t108 as u32;
							t105[8 + j] = (t108 >> 32) as u32;
						}
						t103 = regs4(t105);
					} else {
						let t109 = i9c96b105f4263a37(l, lid0, t77, t84.as_ptr(), t84.as_ptr(), 0i32 != 0);
						t103 = splat64(t109);
					}
					x26 = bsl_w(t77, t103, x26);
					let t110: R<2>;
					let t111 = bits(&t77);
					if t111.count_ones() <= 2 {
						let mut t112 = [0u32; 8];
						let mut t113 = t111;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 1u32);
							t112[j] = t114;
						}
						t110 = regs2(t112);
					} else {
						let t115 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 1u32);
						t110 = splat(t115);
					}
					let t116 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t110);
					let t117: R<2>;
					let t118 = bits(&t77);
					if t118.count_ones() <= 2 {
						let mut t119 = [0u32; 8];
						let mut t120 = t118;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 2u32);
							t119[j] = t121;
						}
						t117 = regs2(t119);
					} else {
						let t122 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 2u32);
						t117 = splat(t122);
					}
					let t123 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t117);
					let t124: R<4>;
					let t125 = bits(&t77);
					if t125.count_ones() <= 2 {
						let mut t126 = [0u32; 16];
						let mut t127 = t125;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							let t129: u64 = t128;
							t126[j] = t129 as u32;
							t126[8 + j] = (t129 >> 32) as u32;
						}
						t124 = regs4(t126);
					} else {
						let t130 = i9c96b105f4263a37(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
						t124 = splat64(t130);
					}
					let t131 = lt64(t124, x26);
					let t132 = t131 & t77;
					if any(&t132) {
						let t133: R<4>;
						let t134 = bits(&t77);
						if t134.count_ones() <= 2 {
							let mut t135 = [0u32; 16];
							let mut t136 = t134;
							while t136 != 0 {
								let j = t136.trailing_zeros() as usize;
								t136 &= t136 - 1;
								let t137 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
								let t138: u64 = t137;
								t135[j] = t138 as u32;
								t135[8 + j] = (t138 >> 32) as u32;
							}
							t133 = regs4(t135);
						} else {
							let t139 = i9c96b105f4263a37(l, lid0, t77, t116.as_ptr(), t123.as_ptr(), 1i32 != 0);
							t133 = splat64(t139);
						}
						x26 = bsl_w(t77, t133, x26);
						if any(&t77) { core::ptr::copy(t116.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
						if any(&t77) { core::ptr::copy(t123.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
						x20 = 18u32;
						x22 = 1u32;
						x23 = 2u32;
					}
					let t140: R<2>;
					let t141 = bits(&t77);
					if t141.count_ones() <= 2 {
						let mut t142 = [0u32; 8];
						let mut t143 = t141;
						while t143 != 0 {
							let j = t143.trailing_zeros() as usize;
							t143 &= t143 - 1;
							let t144 = idafac2e6b2f1e769(l, lid0, splat(u32::MAX), x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
							t142[j] = t144;
						}
						t140 = regs2(t142);
					} else {
						let t145 = idafac2e6b2f1e769(l, lid0, t77, x3, (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned(), x13);
						t140 = splat(t145);
					}
					x29 = t140;
					let t146 = Z2;
					let t147 = cne_r(x29, t146);
					let t148 = t147 & t77;
					if any(&t148) {
						let t149 = splat(2u32);
						let t150 = ceq_r(x29, t149);
						let t151 = t77 & !t150;
						let mut t152: R<2> = t150;
						if any(&t151) {
							let t153: R<2>;
							let t154 = bits(&t151);
							if t154.count_ones() <= 2 {
								let mut t155 = [0u32; 8];
								let mut t156 = t154;
								while t156 != 0 {
									let j = t156.trailing_zeros() as usize;
									t156 &= t156 - 1;
									let t157 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 0u32);
									t155[j] = t157;
								}
								t153 = regs2(t155);
							} else {
								let t158 = ic93a6a85e86a1c42(l, lid0, t151, x0.wrapping_add(72usize), x13, 0u32, 0u32);
								t153 = splat(t158);
							}
							let t159 = splat(88u32);
							let t160 = t153 + t159;
							let t161 = ix_on(t151, t160);
							let t162 = ld_u32((x0.wrapping_add(72usize) as *const *const u8).read_unaligned() as *const u8, t161, 1);
							let t163 = ceq_r(t162, t146);
							t152 = bsl_r(t151, t163, t152);
						}
						let t164 = t152 & t77;
						if any(&t164) {
							let t165: R<2>;
							let t166 = bits(&t77);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 8];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 3u32);
									t167[j] = t169;
								}
								t165 = regs2(t167);
							} else {
								let t170 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 3u32);
								t165 = splat(t170);
							}
							let t171 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t165);
							let t172: R<4>;
							let t173 = bits(&t77);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									let t177: u64 = t176;
									t174[j] = t177 as u32;
									t174[8 + j] = (t177 >> 32) as u32;
								}
								t172 = regs4(t174);
							} else {
								let t178 = i9c96b105f4263a37(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
								t172 = splat64(t178);
							}
							let t179 = lt64(t172, x26);
							let t180 = t179 & t77;
							if any(&t180) {
								let t181: R<4>;
								let t182 = bits(&t77);
								if t182.count_ones() <= 2 {
									let mut t183 = [0u32; 16];
									let mut t184 = t182;
									while t184 != 0 {
										let j = t184.trailing_zeros() as usize;
										t184 &= t184 - 1;
										let t185 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
										let t186: u64 = t185;
										t183[j] = t186 as u32;
										t183[8 + j] = (t186 >> 32) as u32;
									}
									t181 = regs4(t183);
								} else {
									let t187 = i9c96b105f4263a37(l, lid0, t77, t171.as_ptr(), t171.as_ptr(), 0i32 != 0);
									t181 = splat64(t187);
								}
								x26 = bsl_w(t77, t181, x26);
								if any(&t77) { core::ptr::copy(t171.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
								x20 = 0u32;
								x21 = 1u32;
								x22 = 3u32;
							}
						}
						let t188: R<2>;
						let t189 = bits(&t77);
						if t189.count_ones() <= 2 {
							let mut t190 = [0u32; 8];
							let mut t191 = t189;
							while t191 != 0 {
								let j = t191.trailing_zeros() as usize;
								t191 &= t191 - 1;
								let t192 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 4u32);
								t190[j] = t192;
							}
							t188 = regs2(t190);
						} else {
							let t193 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 4u32);
							t188 = splat(t193);
						}
						let t194 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t188);
						let t195: R<2>;
						let t196 = bits(&t77);
						if t196.count_ones() <= 2 {
							let mut t197 = [0u32; 8];
							let mut t198 = t196;
							while t198 != 0 {
								let j = t198.trailing_zeros() as usize;
								t198 &= t198 - 1;
								let t199 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x13, 0u32, 5u32);
								t197[j] = t199;
							}
							t195 = regs2(t197);
						} else {
							let t200 = ic93a6a85e86a1c42(l, lid0, t77, x0.wrapping_add(72usize), x13, 0u32, 5u32);
							t195 = splat(t200);
						}
						let t201 = i0c792eab0a3eda2b(l, lid0, t77, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t195);
						let t202: R<4>;
						let t203 = bits(&t77);
						if t203.count_ones() <= 2 {
							let mut t204 = [0u32; 16];
							let mut t205 = t203;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i9c96b105f4263a37(l, lid0, splat(u32::MAX), t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
								let t207: u64 = t206;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t202 = regs4(t204);
						} else {
							let t208 = i9c96b105f4263a37(l, lid0, t77, t194.as_ptr(), t201.as_ptr(), 1i32 != 0);
							t202 = splat64(t208);
						}
						let t209 = lt64(t202, x26);
						let t210 = t209 & t77;
						if any(&t210) {
							if any(&t77) { core::ptr::copy(t194.as_ptr(), (x18.as_mut_ptr() as *const u8) as *mut u8, 64); }
							if any(&t77) { core::ptr::copy(t201.as_ptr(), (x19.as_mut_ptr() as *const u8) as *mut u8, 64); }
							x20 = 18u32;
							x21 = 1u32;
							x22 = 4u32;
							x23 = 5u32;
						}
					}
				}
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(0u32) as u64) as usize) as *mut u32).write_unaligned(x20); }
				if any(&t77) { (x1.wrapping_add((x14.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x21); }
				let t211 = i8ea6fdb270f5556f(l, lid0, t77, x1, x0.wrapping_add(72usize), x14.wrapping_add(8u32), x18.as_mut_ptr() as *const u8, 0u32, x13, x22, 0u32, arg5);
				let t212 = !t211;
				let t213 = t77 & t212;
				{
					live = live & !t213;
				}
				let t214: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t33[r])));
				if any(&t214) {
					let mut t215 = splat(if x20 != 0u32 { u32::MAX } else { 0 });
					if (((x20) != (0u32))) {
						let t216 = i8ea6fdb270f5556f(l, lid0, t214, x1, x0.wrapping_add(72usize), x14.wrapping_add(72u32), x19.as_mut_ptr() as *const u8, 0u32, x13, x23, 0u32, arg5);
						t215 = !t216;
					}
					let t217 = t214 & t215;
					{
						live = live & !t217;
					}
				}
			}
			let t218 = t31 & live;
			let t219 = x13;
			x13 = x13.wrapping_add(1u32);
			t31 = t31 & live;
		}
		if any(&live) {
			x33 = 0u32;
			let mut t220 = live;
			loop {
				let t221 = splat(if x33 < (x0.wrapping_add(72usize).wrapping_add(76usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t220 = t220 & t221;
				if !any(&t220) { break; }
				x34 = x12.wrapping_add(x33.wrapping_mul(200u32));
				let t222: R<2>;
				let t223 = bits(&t220);
				if t223.count_ones() <= 2 {
					let mut t224 = [0u32; 8];
					let mut t225 = t223;
					while t225 != 0 {
						let j = t225.trailing_zeros() as usize;
						t225 &= t225 - 1;
						let t226 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 0u32);
						t224[j] = t226;
					}
					t222 = regs2(t224);
				} else {
					let t227 = if8cd1d344a5c367a(l, lid0, t220, x0.wrapping_add(72usize), x33, 0u32);
					t222 = splat(t227);
				}
				let t228 = i0c792eab0a3eda2b(l, lid0, t220, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t222);
				let t229 = i8ea6fdb270f5556f(l, lid0, t220, x1, x0.wrapping_add(72usize), x34.wrapping_add(8u32), t228.as_ptr(), 1u32, x33, 0u32, 0u32, arg5);
				let t230 = !t229;
				let t231 = t220 & t230;
				{
					live = live & !t231;
				}
				let t232 = t220 & live;
				if any(&t232) {
					let t233: R<2>;
					let t234 = bits(&t232);
					if t234.count_ones() <= 2 {
						let mut t235 = [0u32; 8];
						let mut t236 = t234;
						while t236 != 0 {
							let j = t236.trailing_zeros() as usize;
							t236 &= t236 - 1;
							let t237 = if8cd1d344a5c367a(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), x33, 1u32);
							t235[j] = t237;
						}
						t233 = regs2(t235);
					} else {
						let t238 = if8cd1d344a5c367a(l, lid0, t232, x0.wrapping_add(72usize), x33, 1u32);
						t233 = splat(t238);
					}
					let t239 = i0c792eab0a3eda2b(l, lid0, t232, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t233);
					let t240 = i8ea6fdb270f5556f(l, lid0, t232, x1, x0.wrapping_add(72usize), x34.wrapping_add(72u32), t239.as_ptr(), 1u32, x33, 1u32, 0u32, arg5);
					let t241 = !t240;
					let t242 = t232 & t241;
					{
						live = live & !t242;
					}
					let t243 = t232 & live;
					if any(&t243) {
						let t244: R<2>;
						let t245 = bits(&t243);
						if t245.count_ones() <= 2 {
							let mut t246 = [0u32; 8];
							let mut t247 = t245;
							while t247 != 0 {
								let j = t247.trailing_zeros() as usize;
								t247 &= t247 - 1;
								let t248: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
								let t249 = ic93a6a85e86a1c42(l, lid0, splat(u32::MAX), x0.wrapping_add(72usize), t248, 0u32, 0u32);
								t246[j] = t249;
							}
							t244 = regs2(t246);
						} else {
							let t250: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
							let t251 = ic93a6a85e86a1c42(l, lid0, t243, x0.wrapping_add(72usize), t250, 0u32, 0u32);
							t244 = splat(t251);
						}
						let t252 = i0c792eab0a3eda2b(l, lid0, t243, (x0.wrapping_add(72usize) as *const *const u8).read_unaligned(), t244);
						let t253: u32 = (x0.wrapping_add(72usize).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(72usize).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_add(x33);
						let t254 = i8ea6fdb270f5556f(l, lid0, t243, x1, x0.wrapping_add(72usize), x34.wrapping_add(136u32), t252.as_ptr(), 0u32, t253, 0u32, 0u32, arg5);
						let t255 = !t254;
						let t256 = t243 & t255;
						{
							live = live & !t256;
						}
					}
				}
				let t257 = t220 & live;
				let t258 = x33;
				x33 = x33.wrapping_add(1u32);
				t220 = t220 & live;
			}
		}
	}
}

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i6d69a71eb8b38c81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	res = t2 & x1;
	return res;
}

/// `wave_seed_seed_items_inner`.
pub(super) unsafe fn i6d724d3fad823f96(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i96b6ac9c759197be(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i96b6ac9c759197be(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_enckeys_items_inner`.
pub(super) unsafe fn i6dd6a1cba3a21d0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i75b671ff745a6e9b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i75b671ff745a6e9b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

