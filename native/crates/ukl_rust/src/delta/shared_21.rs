//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i82163203d4d1ae50(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x28: u32 = 0;
	let mut x35: u32 = 0;
	let mut x47: u32 = 0;
	let mut x56: u32 = 0;
	let mut x67: u32 = 0;
	let mut x75: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x27, mut x29, mut x31, mut x32, mut x33, mut x34, mut x36, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x64, mut x65, mut x66, mut x68, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x78, mut x79, mut x80, mut x81] = [Z2; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x25, mut x26, mut x30, mut x37, mut x38, mut x39, mut x40, mut x49, mut x63, mut x69, mut x77] = [Z4; 18];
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
		x8 = i24915af74eb3b828(l, lid0, live, x0, x1, x5, x6);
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
		x18 = ib54a4efc33764f11(l, lid0, live, x0, x5, x6, t26, t25, t25);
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
			x18 = ib54a4efc33764f11(l, lid0, t40, x0, x5, x6, t41, x16, x17);
		}
		let t42 = !x8;
		let t43 = x14 + t9;
		let t44 = splat(x3);
		let t45 = ceq_r(t44, t43);
		x19 = t42 & t45;
		let t46 = splat64(((-1i32) as i64) as u64);
		let t47 = splat64(((-1i32) as i64) as u64);
		x20 = ib3c07048ba9bbcec(l, lid0, live, x0, x5, x6, t46, t47);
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
		let t59 = i99ddd22952378858(l, lid0, live, x0, x5);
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
				x29 = iddea39a3432d0a27(l, lid0, t132, x0, x5, x6, t135, t136, t137);
				let t138 = ceq_r(x29, t1);
				let t139 = t132 & t138;
				{
					res = bsl_r(t139, t56, res);
					live = live & !t139;
				}
				let t140 = t132 & live;
				if any(&t140) {
					let t141 = cat_w(lo(x29), Z2);
					x31 = ice247759345a403d(l, lid0, t140, x0, x5, t141, &mut x30);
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
					let t220 = ib54a4efc33764f11(l, lid0, t219, x0, x5, x6, x23, x25, x26);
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
						let t226 = ib54a4efc33764f11(l, lid0, t222, x0, x5, x6, x23, x25, x26);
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
				x41 = ib3c07048ba9bbcec(l, lid0, t213, x0, x5, x6, x37, x38);
				let t232 = cne_r(x11, t1);
				x42 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t232[r])));
				let t233 = ceq_r(x11, t1);
				let t234 = splat(if x35 == 0u32 { u32::MAX } else { 0 });
				let t235 = t233 | t234;
				let mut t236 = Z2;
				let t237 = t213 & t235;
				let t238 = t213 & !t235;
				{
					let t239 = splat(x35);
					t236 = bsl_r(t237, t239, t236);
				}
				{
					let t240 = splat(x35);
					let t241 = cgt_r(t240, x12);
					let mut t242 = Z2;
					let t243 = t238 & t241;
					let t244 = t238 & !t241;
					{
						t242 = bsl_r(t243, t9, t242);
					}
					{
						t242 = bsl_r(t244, t8, t242);
					}
					let t245 = splat(x35.wrapping_sub(1u32));
					let t246 = t245 + t242;
					t236 = bsl_r(t238, t246, t236);
				}
				x43 = t236;
				let t247 = ceq_r(x11, t1);
				let t248 = eq64(x39, x9);
				let t249 = t247 | t248;
				let mut t250 = Z2;
				let t251 = t213 & t249;
				let t252 = t213 & !t249;
				{
					t250 = bsl_r(t251, t8, t250);
				}
				{
					let mut t253 = Z2;
					let t254 = t252 & x42;
					let t255 = t252 & !x42;
					{
						t253 = bsl_r(t254, t10, t253);
					}
					{
						let t256 = clt_r(x43, x12);
						let mut t257 = Z2;
						let t258 = t255 & t256;
						let t259 = t255 & !t256;
						{
							t257 = bsl_r(t258, t52, t257);
						}
						{
							let t260 = splat(3u32);
							t257 = bsl_r(t259, t260, t257);
						}
						t253 = bsl_r(t255, t257, t253);
					}
					t250 = bsl_r(t252, t253, t250);
				}
				x44 = t250;
				x45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = 0u32;
				let mut t261 = t213;
				loop {
					let t262 = splat(x47);
					let t263 = clt_r(t262, x41);
					t261 = t261 & t263;
					if !any(&t261) { break; }
					let t264 = splat(x47);
					x48 = iddea39a3432d0a27(l, lid0, t261, x0, x5, x6, x37, x38, t264);
					let t265 = ceq_r(x48, t1);
					let t266 = t261 & t265;
					{
						res = bsl_r(t266, t56, res);
						live = live & !t266;
					}
					let t267 = t261 & live;
					if any(&t267) {
						let t268 = cat_w(lo(x48), Z2);
						x50 = ice247759345a403d(l, lid0, t267, x0, x5, t268, &mut x49);
						let t269 = ceq_r(x50, t8);
						let t270 = t267 & t269;
						{
							res = bsl_r(t270, t56, res);
							live = live & !t270;
						}
						let t271 = t267 & live;
						if any(&t271) {
							let t272 = ceq_r(x50, t9);
							let t273 = t271 & t272;
							let mut t274: R<2> = t272;
							if any(&t273) {
								let t275: R<2>;
								let t276 = bits(&t273);
								if t276.count_ones() <= 2 {
									let t277 = words2(x4);
									let t278 = words2(x21);
									let t279 = words4(x49);
									let mut t280 = [0u32; 8];
									let mut t281 = t276;
									while t281 != 0 {
										let j = t281.trailing_zeros() as usize;
										t281 &= t281 - 1;
										let t282 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t277[j], t278[j], ((t279[8 + j] as u64) << 32 | t279[j] as u64) as i64);
										t280[j] = t282;
									}
									t275 = regs2(t280);
								} else {
									t275 = i54bcb1da4862f156(l, lid0, t273, x1, x4, x21, x49);
								}
								let t283 = ceq_r(t275, t1);
								t274 = bsl_r(t273, t283, t274);
							}
							let t284 = t271 & t274;
							{
								let t285 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x45 = bsl_r(t284, t285, x45);
							}
							let t286 = splat(6u32);
							let t287 = ceq_r(x50, t286);
							let t288 = t271 & t287;
							{
								let t289 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = bsl_r(t288, t289, x46);
							}
						}
					}
					let t290 = t261 & live;
					let t291 = x47;
					x47 = x47.wrapping_add(1u32);
					t261 = t261 & live;
				}
				let t292 = t213 & live;
				if any(&t292) {
					let t293 = eq64(x39, x9);
					let mut t294 = Z2;
					let t295 = t292 & t293;
					let t296 = t292 & !t293;
					{
						t294 = bsl_r(t295, t1, t294);
					}
					if any(&t296) {
						let t297: R<2>;
						let t298 = bits(&t296);
						if t298.count_ones() <= 2 {
							let t299 = words4(x40);
							let t300 = words2(x41);
							let mut t301 = [0u32; 8];
							let mut t302 = t298;
							while t302 != 0 {
								let j = t302.trailing_zeros() as usize;
								t302 &= t302 - 1;
								let t303 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t299[8 + j] as u64) << 32 | t299[j] as u64) as i64, t300[j]);
								t301[j] = t303;
							}
							t297 = regs2(t301);
						} else {
							t297 = ia7d0f0f6849ad5f8(l, lid0, t296, x1, x40, x41);
						}
						t294 = bsl_r(t296, t297, t294);
					}
					x51 = t294;
					x54 = t8;
					let t304 = eq64(x39, x9);
					let t305 = t292 & t304;
					if any(&t305) {
						x55 = t1;
						x56 = 0u32;
						let mut t306 = t305;
						loop {
							let t307 = ceq_r(x55, t1);
							let t308: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x56 < 6u32 { u32::MAX } else { 0 }), t307[r])));
							t306 = t306 & t308;
							if !any(&t306) { break; }
							let t309: R<4>;
							let t310 = bits(&t306);
							if t310.count_ones() <= 2 {
								let mut t311 = [0u32; 16];
								let mut t312 = t310;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
									let t314: u64 = t313 as u64;
									t311[j] = t314 as u32;
									t311[8 + j] = (t314 >> 32) as u32;
								}
								t309 = regs4(t311);
							} else {
								let t315 = i2d811dd0d40d6ed8(l, lid0, t306, x1, 7u32.wrapping_add(x56));
								t309 = splat64(t315 as u64);
							}
							let t316 = ne64(t309, splat64(0i64 as u64));
							let t317 = t306 & t316;
							let mut t318: R<2> = t316;
							if any(&t317) {
								let t319: R<4>;
								let t320 = bits(&t317);
								if t320.count_ones() <= 2 {
									let mut t321 = [0u32; 16];
									let mut t322 = t320;
									while t322 != 0 {
										let j = t322.trailing_zeros() as usize;
										t322 &= t322 - 1;
										let t323 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x56));
										let t324: u64 = t323 as u64;
										t321[j] = t324 as u32;
										t321[8 + j] = (t324 >> 32) as u32;
									}
									t319 = regs4(t321);
								} else {
									let t325 = i2d811dd0d40d6ed8(l, lid0, t317, x1, 7u32.wrapping_add(x56));
									t319 = splat64(t325 as u64);
								}
								let t326 = eq64(t319, x40);
								t318 = bsl_r(t317, t326, t318);
							}
							let t327 = t306 & t318;
							{
								let t328 = splat(x56);
								x55 = bsl_r(t327, t328, x55);
							}
							let t329 = t306 & live;
							let t330 = x56;
							x56 = x56.wrapping_add(1u32);
						}
						let t331 = ceq_r(x55, t1);
						let t332 = t305 & t331;
						{
							let t333 = splat(7u32);
							res = bsl_r(t332, t333, res);
							live = live & !t332;
						}
						let t334 = t305 & live;
						if any(&t334) {
							let t335 = x45 | x46;
							let t336 = t334 & t335;
							{
								res = bsl_r(t336, t231, res);
								live = live & !t336;
							}
							let t337 = t334 & live;
							if any(&t337) {
								x52 = bsl_r(t337, t231, x52);
								x53 = bsl_r(t337, x55, x53);
							}
						}
					}
					let t338 = t292 & !t304;
					if any(&t338) {
						let t339 = eq64(x39, x10);
						let t340 = t338 & t339;
						if any(&t340) {
							let t341 = !x42;
							let t342 = t341 & x45;
							let t343 = t340 & t342;
							{
								res = bsl_r(t343, t52, res);
								live = live & !t343;
							}
							let t344 = t340 & live;
							if any(&t344) {
								let mut t345 = Z2;
								let t346 = t344 & x42;
								let t347 = t344 & !x42;
								{
									t345 = bsl_r(t346, t9, t345);
								}
								{
									t345 = bsl_r(t347, t52, t345);
								}
								x52 = bsl_r(t344, t345, x52);
								let t348 = ceq_r(x51, t1);
								let mut t349 = Z2;
								let t350 = t344 & t348;
								let t351 = t344 & !t348;
								{
									let t352 = splat(255u32);
									t349 = bsl_r(t350, t352, t349);
								}
								{
									t349 = bsl_r(t351, x51, t349);
								}
								x53 = bsl_r(t344, t349, x53);
								x54 = bsl_r(t344, t9, x54);
							}
						}
						let t353 = t338 & !t339;
						if any(&t353) {
							let t354 = !x8;
							let t355 = x46 & t354;
							let t356 = !x19;
							let t357 = t355 & t356;
							let t358 = x45 | t357;
							let t359 = t353 & !t358;
							let mut t360: R<2> = t358;
							if any(&t359) {
								let t361 = !x8;
								let t362 = t359 & t361;
								let mut t363: R<2> = t361;
								if any(&t362) {
									let t364 = eq64(x40, x7);
									let t365 = t362 & !t364;
									let mut t366: R<2> = t364;
									if any(&t365) {
										let t367 = i716b424fdf467c2e(l, lid0, t365, x0, x40);
										t366 = bsl_r(t365, t367, t366);
									}
									t363 = bsl_r(t362, t366, t363);
								}
								t360 = bsl_r(t359, t363, t360);
							}
							x57 = t360;
							let t368 = x57 & x24;
							let t369 = x42 | t368;
							let mut t370 = Z2;
							let t371 = t353 & t369;
							let t372 = t353 & !t369;
							{
								t370 = bsl_r(t371, t9, t370);
							}
							{
								let mut t373 = Z2;
								let t374 = t372 & x57;
								let t375 = t372 & !x57;
								{
									t373 = bsl_r(t374, t10, t373);
								}
								{
									let t376 = splat(3u32);
									t373 = bsl_r(t375, t376, t373);
								}
								t370 = bsl_r(t372, t373, t370);
							}
							x52 = bsl_r(t353, t370, x52);
							let t377 = ceq_r(x51, t1);
							let mut t378 = Z2;
							let t379 = t353 & t377;
							let t380 = t353 & !t377;
							{
								let t381 = splat(255u32);
								t378 = bsl_r(t379, t381, t378);
							}
							{
								t378 = bsl_r(t380, x51, t378);
							}
							x53 = bsl_r(t353, t378, x53);
						}
					}
					let t382 = t292 & live;
					if any(&t382) {
						x58 = t1;
						x59 = splat(255u32);
						let t383 = ceq_r(x52, t9);
						let t384 = ceq_r(x52, t10);
						let t385 = t383 | t384;
						let t386 = t382 & t385;
						if any(&t386) {
							let t387 = ceq_r(x51, t1);
							let mut t388 = Z2;
							let t389 = t386 & t387;
							let t390 = t386 & !t387;
							{
								t388 = bsl_r(t389, t1, t388);
							}
							if any(&t390) {
								let t391: R<2>;
								let t392 = bits(&t390);
								if t392.count_ones() <= 2 {
									let t393 = words2(x51);
									let mut t394 = [0u32; 8];
									let mut t395 = t392;
									while t395 != 0 {
										let j = t395.trailing_zeros() as usize;
										t395 &= t395 - 1;
										let t396 = icf4397005e52595b(l, lid0, splat(u32::MAX), t393[j]);
										t394[j] = t396;
									}
									t391 = regs2(t394);
								} else {
									t391 = i85d1fdb37ae7eb81(l, lid0, t390, x51);
								}
								t388 = bsl_r(t390, t391, t388);
							}
							x60 = t388;
							x61 = t1;
							let t397 = cne_r(x60, t1);
							let t398 = t386 & t397;
							if any(&t398) {
								x62 = iddea39a3432d0a27(l, lid0, t398, x0, x5, x6, x37, x38, x60);
								let t399 = cne_r(x62, t1);
								let t400 = t398 & t399;
								let mut t401: R<2> = t399;
								if any(&t400) {
									let t402 = cat_w(lo(x62), Z2);
									let t403 = ice247759345a403d(l, lid0, t400, x0, x5, t402, &mut x63);
									let t404 = ceq_r(t403, t9);
									t401 = bsl_r(t400, t404, t401);
								}
								let t405 = t398 & t401;
								if any(&t405) {
									let t406: R<2>;
									let t407 = bits(&t405);
									if t407.count_ones() <= 2 {
										let t408 = words2(x4);
										let t409 = words2(x21);
										let t410 = words4(x63);
										let mut t411 = [0u32; 8];
										let mut t412 = t407;
										while t412 != 0 {
											let j = t412.trailing_zeros() as usize;
											t412 &= t412 - 1;
											let t413 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t408[j], t409[j], ((t410[8 + j] as u64) << 32 | t410[j] as u64) as i64);
											t411[j] = t413;
										}
										t406 = regs2(t411);
									} else {
										t406 = i54bcb1da4862f156(l, lid0, t405, x1, x4, x21, x63);
									}
									x64 = t406;
									let t414 = cne_r(x64, t1);
									let t415 = t405 & t414;
									if any(&t415) {
										let t416 = x64 + t9;
										let t417 = t52 * t416;
										let t418 = x4 + t417;
										let t419 = ix_on(t415, t418);
										x65 = ld_u32(x1 as *const u8, t419, 1);
										let t420: R<2>;
										let t421 = bits(&t415);
										if t421.count_ones() <= 2 {
											let t422 = words2(x65);
											let mut t423 = [0u32; 8];
											let mut t424 = t421;
											while t424 != 0 {
												let j = t424.trailing_zeros() as usize;
												t424 &= t424 - 1;
												let t425 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t422[j]);
												t423[j] = t425;
											}
											t420 = regs2(t423);
										} else {
											t420 = i08a8dcbf66ebc119(l, lid0, t415, x65);
										}
										let t426 = splat(6u32);
										let t427 = clt_r(t420, t426);
										let t428 = t415 & t427;
										let mut t429: R<2> = t427;
										if any(&t428) {
											let t430: R<2>;
											let t431 = bits(&t428);
											if t431.count_ones() <= 2 {
												let t432 = words2(x65);
												let mut t433 = [0u32; 8];
												let mut t434 = t431;
												while t434 != 0 {
													let j = t434.trailing_zeros() as usize;
													t434 &= t434 - 1;
													let t435 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t432[j]);
													t433[j] = t435;
												}
												t430 = regs2(t433);
											} else {
												t430 = i573ef13bf854d876(l, lid0, t428, x65);
											}
											let t436: R<2>;
											let t437 = bits(&t428);
											if t437.count_ones() <= 2 {
												let t438 = words2(x65);
												let mut t439 = [0u32; 8];
												let mut t440 = t437;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t438[j]);
													t439[j] = t441;
												}
												t436 = regs2(t439);
											} else {
												t436 = i08a8dcbf66ebc119(l, lid0, t428, x65);
											}
											let t442: R<2>;
											let t443 = bits(&t428);
											if t443.count_ones() <= 2 {
												let t444 = words2(t436);
												let mut t445 = [0u32; 8];
												let mut t446 = t443;
												while t446 != 0 {
													let j = t446.trailing_zeros() as usize;
													t446 &= t446 - 1;
													let t447 = icf4397005e52595b(l, lid0, splat(u32::MAX), t444[j]);
													t445[j] = t447;
												}
												t442 = regs2(t445);
											} else {
												t442 = i85d1fdb37ae7eb81(l, lid0, t428, t436);
											}
											let t448 = ceq_r(t430, t442);
											t429 = bsl_r(t428, t448, t429);
										}
										let t449 = t415 & t429;
										{
											x61 = bsl_r(t449, x65, x61);
										}
									}
								}
							}
							let t450 = cne_r(x61, t1);
							let t451 = t386 & t450;
							{
								let t452: R<2>;
								let t453 = bits(&t451);
								if t453.count_ones() <= 2 {
									let t454 = words2(x61);
									let mut t455 = [0u32; 8];
									let mut t456 = t453;
									while t456 != 0 {
										let j = t456.trailing_zeros() as usize;
										t456 &= t456 - 1;
										let t457 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t454[j]);
										t455[j] = t457;
									}
									t452 = regs2(t455);
								} else {
									t452 = ia483ae27748a776f(l, lid0, t451, x61);
								}
								x59 = bsl_r(t451, t452, x59);
							}
							let t458 = t386 & !t450;
							{
								let t459 = splat(6u32);
								let t460 = ceq_r(x51, t459);
								let t461 = x8 & t460;
								let t462 = !t461;
								let t463 = t462 | x42;
								let t464 = t458 & t463;
								{
									x58 = bsl_r(t464, x22, x58);
									x59 = bsl_r(t464, x22, x59);
									let t465 = x22;
									x22 = x22 - t464;
								}
							}
						}
						let t466 = t52 * x21;
						let t467 = x4 + t466;
						let t468 = words2(t467);
						stj_u32(t382, x52, |j| (x1 as *mut u8).add(t468[j] as usize * 1));
						let t469: R<2> = lo(x40);
						let t470 = x21 + t9;
						let t471 = t52 * t470;
						let t472 = x4 + t471;
						let t473 = words2(t472);
						stj_u32(t382, t469, |j| (x1 as *mut u8).add(t473[j] as usize * 1));
						let t474 = x21 + t10;
						let t475 = t52 * t474;
						let t476 = x4 + t475;
						let t477 = words2(t476);
						stj_u32(t382, x41, |j| (x1 as *mut u8).add(t477[j] as usize * 1));
						let t478: R<2> = R(core::array::from_fn(|r| vshlq_u32(x44[r], vdupq_n_s32((8u32 & 31) as i32))));
						let t479 = x53 | t478;
						let t480: R<2> = R(core::array::from_fn(|r| vshlq_u32(x54[r], vdupq_n_s32((16u32 & 31) as i32))));
						let t481 = t479 | t480;
						let t482 = splat(3u32);
						let t483 = x21 + t482;
						let t484 = t52 * t483;
						let t485 = x4 + t484;
						let t486 = words2(t485);
						stj_u32(t382, t481, |j| (x1 as *mut u8).add(t486[j] as usize * 1));
						let t487: R<2> = lo(x37);
						let t488 = x21 + t52;
						let t489 = t52 * t488;
						let t490 = x4 + t489;
						let t491 = words2(t490);
						stj_u32(t382, t487, |j| (x1 as *mut u8).add(t491[j] as usize * 1));
						let t492: R<2> = lo(x38);
						let t493 = x21 + t231;
						let t494 = t52 * t493;
						let t495 = x4 + t494;
						let t496 = words2(t495);
						stj_u32(t382, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
						let t497 = splat(6u32);
						let t498 = x21 + t497;
						let t499 = t52 * t498;
						let t500 = x4 + t499;
						let t501 = words2(t500);
						stj_u32(t382, x58, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
						x66 = t8;
						x67 = 0u32;
						let mut t502 = t382;
						loop {
							let t503 = splat(x67);
							let t504 = clt_r(t503, x41);
							t502 = t502 & t504;
							if !any(&t502) { break; }
							let t505 = splat(x67);
							x68 = iddea39a3432d0a27(l, lid0, t502, x0, x5, x6, x37, x38, t505);
							let t506 = cat_w(lo(x68), Z2);
							x70 = ice247759345a403d(l, lid0, t502, x0, x5, t506, &mut x69);
							x71 = t8;
							let t507 = x21 + t56;
							let t508 = splat(4u32.wrapping_mul(x67));
							x72 = t507 + t508;
							let t509 = t52 * x72;
							let t510 = x4 + t509;
							let t511 = words2(t510);
							stj_u32(t502, t8, |j| (x1 as *mut u8).add(t511[j] as usize * 1));
							let t512 = ceq_r(x70, t9);
							let t513 = t502 & t512;
							if any(&t513) {
								let t514: R<2>;
								let t515 = bits(&t513);
								if t515.count_ones() <= 2 {
									let t516 = words2(x4);
									let t517 = words2(x72);
									let t518 = words4(x69);
									let mut t519 = [0u32; 8];
									let mut t520 = t515;
									while t520 != 0 {
										let j = t520.trailing_zeros() as usize;
										t520 &= t520 - 1;
										let t521 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t516[j], t517[j], ((t518[8 + j] as u64) << 32 | t518[j] as u64) as i64);
										t519[j] = t521;
									}
									t514 = regs2(t519);
								} else {
									t514 = i54bcb1da4862f156(l, lid0, t513, x1, x4, x72, x69);
								}
								x73 = t514;
								let t522 = cne_r(x73, t1);
								let t523 = cge_r(x73, x21);
								let t524 = t522 & t523;
								let t525 = t513 & t524;
								if any(&t525) {
									x70 = bsl_r(t525, t482, x70);
									let t526 = x73 + t9;
									let t527 = t52 * t526;
									let t528 = x4 + t527;
									let t529 = ix_on(t525, t528);
									let t530 = ld_u32(x1 as *const u8, t529, 1);
									x71 = bsl_r(t525, t530, x71);
								}
								let t531 = t513 & !t524;
								if any(&t531) {
									let t532 = cne_r(x73, t1);
									let t533 = t531 & t532;
									if any(&t533) {
										x70 = bsl_r(t533, t10, x70);
										let t534 = x73 + t9;
										let t535 = t52 * t534;
										let t536 = x4 + t535;
										let t537 = ix_on(t533, t536);
										let t538 = ld_u32(x1 as *const u8, t537, 1);
										x71 = bsl_r(t533, t538, x71);
									}
									let t539 = t531 & !t532;
									{
										let t540 = cne_r(x51, t1);
										let t541 = x8 & t540;
										let t542 = splat(if x67 == 0u32 { u32::MAX } else { 0 });
										let t543 = t541 & t542;
										let t544 = t539 & t543;
										{
											let t545: R<2>;
											let t546 = bits(&t544);
											if t546.count_ones() <= 2 {
												let mut t547 = [0u32; 8];
												let mut t548 = t546;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t547[j] = t549;
												}
												t545 = regs2(t547);
											} else {
												let t550 = i1810c14a5cd977f1(l, lid0, t544, 255u32, 255u32, 0u32);
												t545 = splat(t550);
											}
											x71 = bsl_r(t544, t545, x71);
										}
										let t551 = t539 & !t543;
										{
											let t552 = ceq_r(x51, t1);
											let mut t553 = Z2;
											let t554 = t551 & t552;
											let t555 = t551 & !t552;
											{
												let t556 = splat(254u32);
												t553 = bsl_r(t554, t556, t553);
											}
											{
												t553 = bsl_r(t555, x51, t553);
											}
											let t557: R<2>;
											let t558 = bits(&t551);
											if t558.count_ones() <= 2 {
												let t559 = words2(x59);
												let t560 = words2(t553);
												let mut t561 = [0u32; 8];
												let mut t562 = t558;
												while t562 != 0 {
													let j = t562.trailing_zeros() as usize;
													t562 &= t562 - 1;
													let t563 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t559[j], t560[j], x67);
													t561[j] = t563;
												}
												t557 = regs2(t561);
											} else {
												t557 = ice59b9c68fba87dd(l, lid0, t551, x59, t553, x67);
											}
											x71 = bsl_r(t551, t557, x71);
										}
									}
								}
							}
							let t564 = ceq_r(x70, t10);
							let t565 = ceq_r(x70, t52);
							let t566 = t564 | t565;
							let t567 = ceq_r(x70, t231);
							let t568 = t566 | t567;
							let t569 = t502 & t568;
							{
								let t570 = splat(1u32.wrapping_shl(x67 as u32));
								let t571 = x66 | t570;
								x66 = bsl_r(t569, t571, x66);
							}
							let t572 = t52 * x72;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t502, x70, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = x72 + t9;
							let t576 = t52 * t575;
							let t577 = x4 + t576;
							let t578 = words2(t577);
							stj_u32(t502, x71, |j| (x1 as *mut u8).add(t578[j] as usize * 1));
							let t579: R<2> = lo(x69);
							let t580 = x72 + t10;
							let t581 = t52 * t580;
							let t582 = x4 + t581;
							let t583 = words2(t582);
							stj_u32(t502, t579, |j| (x1 as *mut u8).add(t583[j] as usize * 1));
							let t584 = shr64(x69, 32u64 as u32);
							let t585: R<2> = lo(t584);
							let t586 = x72 + t482;
							let t587 = t52 * t586;
							let t588 = x4 + t587;
							let t589 = words2(t588);
							stj_u32(t502, t585, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
							let t590 = t502 & live;
							let t591 = x67;
							x67 = x67.wrapping_add(1u32);
						}
						let t592 = splat(7u32);
						let t593 = x21 + t592;
						let t594 = t52 * t593;
						let t595 = x4 + t594;
						let t596 = words2(t595);
						stj_u32(t382, x66, |j| (x1 as *mut u8).add(t596[j] as usize * 1));
						let t597 = t52 * x41;
						let t598 = t56 + t597;
						let t599 = x21 + t598;
						x21 = bsl_r(t382, t599, x21);
						let t600 = ne64(x39, x9);
						let t601 = t382 & t600;
						{
							let t602 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x24 = bsl_r(t601, t602, x24);
						}
					}
				}
				let t603 = t213 & live;
				let t604 = x35;
				x35 = x35.wrapping_add(1u32);
				t213 = t213 & live;
			}
			if any(&live) {
				let t605 = live & x19;
				if any(&t605) {
					let t606 = t52 * x21;
					let t607 = x4 + t606;
					let t608 = words2(t607);
					stj_u32(t605, t56, |j| (x1 as *mut u8).add(t608[j] as usize * 1));
					let t609: R<2> = lo(x7);
					let t610 = x21 + t9;
					let t611 = t52 * t610;
					let t612 = x4 + t611;
					let t613 = words2(t612);
					stj_u32(t605, t609, |j| (x1 as *mut u8).add(t613[j] as usize * 1));
					let t614 = x21 + t10;
					let t615 = t52 * t614;
					let t616 = x4 + t615;
					let t617 = words2(t616);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t617[j] as usize * 1));
					let t618 = splat(3u32);
					let t619 = x21 + t618;
					let t620 = t52 * t619;
					let t621 = x4 + t620;
					let t622 = splat(255u32);
					let t623 = words2(t621);
					stj_u32(t605, t622, |j| (x1 as *mut u8).add(t623[j] as usize * 1));
					let t624 = x21 + t52;
					let t625 = t52 * t624;
					let t626 = x4 + t625;
					let t627 = words2(t626);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t627[j] as usize * 1));
					let t628 = splat(5u32);
					let t629 = x21 + t628;
					let t630 = t52 * t629;
					let t631 = x4 + t630;
					let t632 = words2(t631);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t632[j] as usize * 1));
					let t633 = splat(6u32);
					let t634 = x21 + t633;
					let t635 = t52 * t634;
					let t636 = x4 + t635;
					let t637 = words2(t636);
					stj_u32(t605, t1, |j| (x1 as *mut u8).add(t637[j] as usize * 1));
					let t638 = splat(7u32);
					let t639 = x21 + t638;
					let t640 = t52 * t639;
					let t641 = x4 + t640;
					let t642 = words2(t641);
					stj_u32(t605, t8, |j| (x1 as *mut u8).add(t642[j] as usize * 1));
					let t643 = x4 + t82;
					let t644 = words2(t643);
					stj_u32(t605, x22, |j| (x1 as *mut u8).add(t644[j] as usize * 1));
					res = bsl_r(t605, t8, res);
					live = live & !t605;
				}
				if any(&live) {
					let t645 = t52 * x21;
					let t646 = x4 + t645;
					let t647 = splat(6u32);
					let t648 = words2(t646);
					stj_u32(live, t647, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649: R<2> = lo(x7);
					let t650 = x21 + t9;
					let t651 = t52 * t650;
					let t652 = x4 + t651;
					let t653 = words2(t652);
					stj_u32(live, t649, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = x21 + t10;
					let t655 = t52 * t654;
					let t656 = x4 + t655;
					let t657 = words2(t656);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t657[j] as usize * 1));
					let t658 = splat(3u32);
					let t659 = x21 + t658;
					let t660 = t52 * t659;
					let t661 = x4 + t660;
					let t662 = splat(255u32);
					let t663 = words2(t661);
					stj_u32(live, t662, |j| (x1 as *mut u8).add(t663[j] as usize * 1));
					let t664 = x21 + t52;
					let t665 = t52 * t664;
					let t666 = x4 + t665;
					let t667 = words2(t666);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
					let t668 = splat(5u32);
					let t669 = x21 + t668;
					let t670 = t52 * t669;
					let t671 = x4 + t670;
					let t672 = words2(t671);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t672[j] as usize * 1));
					let t673 = x21 + t647;
					let t674 = t52 * t673;
					let t675 = x4 + t674;
					let t676 = words2(t675);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t676[j] as usize * 1));
					x74 = t8;
					x75 = 0u32;
					let mut t677 = live;
					loop {
						let t678 = splat(x75);
						let t679 = clt_r(t678, x20);
						t677 = t677 & t679;
						if !any(&t677) { break; }
						let t680 = splat64(((-1i32) as i64) as u64);
						let t681 = splat64(((-1i32) as i64) as u64);
						let t682 = splat(x75);
						x76 = iddea39a3432d0a27(l, lid0, t677, x0, x5, x6, t680, t681, t682);
						let t683 = ceq_r(x76, t1);
						let t684 = t677 & t683;
						{
							res = bsl_r(t684, t56, res);
							live = live & !t684;
						}
						let t685 = t677 & live;
						if any(&t685) {
							let t686 = cat_w(lo(x76), Z2);
							x78 = ice247759345a403d(l, lid0, t685, x0, x5, t686, &mut x77);
							x79 = t8;
							let t687 = x21 + t56;
							let t688 = splat(4u32.wrapping_mul(x75));
							x80 = t687 + t688;
							let t689 = ceq_r(x78, t9);
							let t690 = t685 & t689;
							if any(&t690) {
								let t691: R<2>;
								let t692 = bits(&t690);
								if t692.count_ones() <= 2 {
									let t693 = words2(x4);
									let t694 = words2(x21);
									let t695 = words4(x77);
									let mut t696 = [0u32; 8];
									let mut t697 = t692;
									while t697 != 0 {
										let j = t697.trailing_zeros() as usize;
										t697 &= t697 - 1;
										let t698 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t693[j], t694[j], ((t695[8 + j] as u64) << 32 | t695[j] as u64) as i64);
										t696[j] = t698;
									}
									t691 = regs2(t696);
								} else {
									t691 = i54bcb1da4862f156(l, lid0, t690, x1, x4, x21, x77);
								}
								x81 = t691;
								let t699 = ceq_r(x81, t1);
								let t700 = t690 & t699;
								{
									res = bsl_r(t700, t647, res);
									live = live & !t700;
								}
								let t701 = t690 & live;
								if any(&t701) {
									x78 = bsl_r(t701, t10, x78);
									let t702 = x81 + t9;
									let t703 = t52 * t702;
									let t704 = x4 + t703;
									let t705 = ix_on(t701, t704);
									let t706 = ld_u32(x1 as *const u8, t705, 1);
									x79 = bsl_r(t701, t706, x79);
								}
							}
							let t707 = t685 & !t689;
							if any(&t707) {
								let t708 = ceq_r(x78, t647);
								let t709 = t707 & t708;
								{
									res = bsl_r(t709, t647, res);
									live = live & !t709;
								}
								let t710 = t707 & !t708;
								if any(&t710) {
									let t711 = ceq_r(x78, t8);
									let t712 = t710 & t711;
									{
										res = bsl_r(t712, t56, res);
										live = live & !t712;
									}
								}
							}
							let t713 = t685 & live;
							if any(&t713) {
								let t714 = splat(1u32.wrapping_shl(x75 as u32));
								let t715 = x74 | t714;
								x74 = bsl_r(t713, t715, x74);
								let t716 = t52 * x80;
								let t717 = x4 + t716;
								let t718 = words2(t717);
								stj_u32(t713, x78, |j| (x1 as *mut u8).add(t718[j] as usize * 1));
								let t719 = x80 + t9;
								let t720 = t52 * t719;
								let t721 = x4 + t720;
								let t722 = words2(t721);
								stj_u32(t713, x79, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
								let t723: R<2> = lo(x77);
								let t724 = x80 + t10;
								let t725 = t52 * t724;
								let t726 = x4 + t725;
								let t727 = words2(t726);
								stj_u32(t713, t723, |j| (x1 as *mut u8).add(t727[j] as usize * 1));
								let t728 = shr64(x77, 32u64 as u32);
								let t729: R<2> = lo(t728);
								let t730 = x80 + t658;
								let t731 = t52 * t730;
								let t732 = x4 + t731;
								let t733 = words2(t732);
								stj_u32(t713, t729, |j| (x1 as *mut u8).add(t733[j] as usize * 1));
							}
						}
						let t734 = t677 & live;
						let t735 = x75;
						x75 = x75.wrapping_add(1u32);
						t677 = t677 & live;
					}
					if any(&live) {
						let t736 = splat(7u32);
						let t737 = x21 + t736;
						let t738 = t52 * t737;
						let t739 = x4 + t738;
						let t740 = words2(t739);
						stj_u32(live, x74, |j| (x1 as *mut u8).add(t740[j] as usize * 1));
						let t741 = x4 + t82;
						let t742 = words2(t741);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t742[j] as usize * 1));
						res = bsl_r(live, t8, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn i8230cc0335ced432(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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

/// `runs_slot`.
#[inline]
pub(super) unsafe fn i82bd232b6bfb46f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x0.wrapping_add(608usize) as *const u64).read_unaligned().wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_hash`.
#[inline]
pub(super) unsafe fn i82d5e9f9a24ae36f(l: &Launch, lid0: u32, k: R<2>, x0: i64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i8e2182a05471c889(l, lid0, live, 0u64 as u64 as usize as *const u8, 0u32, x0 as u64);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn i82f47eb9807485e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(472u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	x4 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7 = t6 + x2;
	let t8: R<2> = lo(t7);
	let t9 = x0 + cat_w(t8, Z2);
	let t10 = lda_u8(t9, live);
	let t11 = Z2;
	let t12 = cne_r(t10, t11);
	let t13 = t12 & live;
	if any(&t13) {
		let t14 = t0 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u64(t17, live, x3);
	} else {
		let t18: R<2> = lo(x3);
		let t19 = splat(4u32);
		let t20 = t19 * x1;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23 = x0 + t22;
		sta_u32(t23, live, t18);
	}
}

/// `clif_t_hop`.
pub(super) unsafe fn i82fb0a6a0a57f8c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x2 + x3;
	let t1 = splat(1u32);
	let t2 = x2 + t1;
	let t3 = i5e81ecd502428075(l, lid0, live, t0, t2);
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = if09668606600aa7b(l, lid0, live, t3, t5);
	let t7 = x2 + t1;
	res = i5e81ecd502428075(l, lid0, live, t6, t7);
	return res;
}

/// `probe_of_key`.
pub(super) unsafe fn i836bba4754d32ae0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 184]; 8] {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	x5 = splat64(0u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x4);
				let mut x4_j: u32 = t3[j];
				let t4 = words4(x5);
				let mut x5_j: u64 = (t4[8 + j] as u64) << 32 | t4[j] as u64;
				let mut x6_j: u32 = x6;
				loop {
					if !(x6_j < x4_j) { break; }
					x5_j = x5_j | (x6_j as u64).wrapping_shl((4u32.wrapping_mul(x6_j) as u64) as u32);
					let t5 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t6 = words4(x5);
				t6[j] = x5_j as u32;
				t6[8 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs4(t6);
			}
			break;
		}
		let t7 = splat(x6);
		let t8 = clt_r(t7, x4);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = x5 | splat64((x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32));
		x5 = bsl_w(t0, t9, x5);
		let t10 = t0 & live;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12 = ia602481efd3718ca(l, lid0, live, x0, x1, x2, x3, x5, x4);
	for j in 0..8 { { res[j] = (((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `clif_f16_start`.
pub(super) unsafe fn i83c91bf0d058a1d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8761ef5d4acfda15(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `wv_xvalue`.
pub(super) unsafe fn i83c9cc1e9f81adc3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = x1 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x3 = t1 & t0;
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t5, 88);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 88);
	let t11 = Z2;
	let t12 = i3440cf059c1b5924(l, lid0, live, t8, t10, t11);
	let t13: R<2> = lo(t12);
	let t14 = t6 + cat_w(t13, Z2);
	let t15 = lda_u32(t14, live);
	x4 = i67def9cfcde437ab(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 88);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 88);
	let t20 = id903ea0259d66032(l, lid0, live, t19, x4);
	x5 = i1a46d011370c78c3(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 88);
	let t23 = i781c451ddbdf025e(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25 = ceq_r(t23, t24);
	let mut t26 = Z2;
	let t27 = live & t25;
	let t28 = live & !t25;
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t29, 88);
		let t31: R<2>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = words4(t30);
			let t34 = words2(x5);
			let mut t35 = [0u32; 8];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t38 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = regs2(t35);
		} else {
			t31 = iefb6063232ccadc4(l, lid0, t27, t30, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		t26 = bsl_r(t27, t31, t26);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = bsl_r(t28, t39, t26);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41 = cne_r(x6, t40);
	let t42 = live & t41;
	if any(&t42) {
		let t43 = ix_on(t42, t2);
		let t44 = ld_u64(x0b as *const u8, t43, 88);
		let t45: R<4>;
		let t46 = bits(&t42);
		if t46.count_ones() <= 2 {
			let t47 = words4(t44);
			let t48 = words2(x6);
			let mut t49 = [0u32; 16];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t52 = i1ad727a5708afe63(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t51, t48[j]);
				let t53: u64 = t52 as usize as u64;
				t49[j] = t53 as u32;
				t49[8 + j] = (t53 >> 32) as u32;
			}
			t45 = regs4(t49);
		} else {
			t45 = ie66122626463e28e(l, lid0, t42, t44, x0b.wrapping_add(40u64 as usize), x0i, x6);
		}
		let t54 = ix_on(t42, t2);
		let t55 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t54, 88);
		let t56 = ix_on(t42, t2);
		let t57 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t56, 88);
		let t58 = ix_on(t42, t2);
		let t59 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t58, 88);
		let t60 = splat(4u32);
		let t61 = t60 + x2;
		let t62: R<2>;
		let t63 = bits(&t42);
		if t63.count_ones() <= 2 {
			let t64 = words4(t57);
			let t65 = words2(t59);
			let t66 = words2(t61);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = regs2(t67);
		} else {
			t62 = i3440cf059c1b5924(l, lid0, t42, t57, t59, t61);
		}
		let t70: R<2> = lo(t62);
		let t71 = t55 + cat_w(t70, Z2);
		let t72 = lda_u32(t71, t42);
		let t73: R<4>;
		let t74 = bits(&t42);
		if t74.count_ones() <= 2 {
			let t75 = words4(t45);
			let t76 = words2(t72);
			let t77 = words2(x3);
			let mut t78 = [0u32; 16];
			let mut t79 = t74;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], t77[j]);
				let t81: u64 = t80 as u64;
				t78[j] = t81 as u32;
				t78[8 + j] = (t81 >> 32) as u32;
			}
			t73 = regs4(t78);
		} else {
			t73 = i1c5ec8f209decd30(l, lid0, t42, t45, t72, x3);
		}
		res = bsl_w(t42, t73, res);
		live = live & !t42;
	}
	if any(&live) {
		let t82 = ix_on(live, t2);
		let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 88);
		let t84 = ix_on(live, t2);
		let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 88);
		let t86 = ix_on(live, t2);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 88);
		let t88: R<2>;
		let t89 = bits(&live);
		if t89.count_ones() <= 2 {
			let t90 = words4(t85);
			let t91 = words2(t87);
			let mut t92 = [0u32; 8];
			let mut t93 = t89;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
				t92[j] = t94;
			}
			t88 = regs2(t92);
		} else {
			t88 = i3440cf059c1b5924(l, lid0, live, t85, t87, t24);
		}
		let t95: R<2> = lo(t88);
		let t96 = t83 + cat_w(t95, Z2);
		x7 = lda_u32(t96, live);
		let t97 = ix_on(live, t2);
		let t98 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t97, 88);
		let t99: R<2>;
		let t100 = bits(&live);
		if t100.count_ones() <= 2 {
			let t101 = words4(t98);
			let t102 = words2(x4);
			let mut t103 = [0u32; 8];
			let mut t104 = t100;
			while t104 != 0 {
				let j = t104.trailing_zeros() as usize;
				t104 &= t104 - 1;
				let t105 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j]);
				t103[j] = t105;
			}
			t99 = regs2(t103);
		} else {
			t99 = i781c451ddbdf025e(l, lid0, live, t98, x4);
		}
		let t106 = ceq_r(t99, t24);
		let t107 = live & t106;
		let mut t108: R<2> = t106;
		if any(&t107) {
			let t109 = ix_on(t107, t2);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 88);
			let t111: R<2>;
			let t112 = bits(&t107);
			if t112.count_ones() <= 2 {
				let t113 = words4(t110);
				let t114 = words2(x4);
				let mut t115 = [0u32; 8];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t111 = regs2(t115);
			} else {
				t111 = i263e13c2604cb973(l, lid0, t107, t110, x4);
			}
			t108 = bsl_r(t107, t111, t108);
		}
		let t118 = live & t108;
		{
			let t119: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[r])))));
			x7 = bsl_r(t118, t119, x7);
		}
		let t120 = ix_on(live, t2);
		let t121 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t120, 88);
		let t122 = ix_on(live, t2);
		let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 88);
		let t124 = ix_on(live, t2);
		let t125 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t124, 88);
		let t126 = splat(4u32);
		let t127 = t126 + x2;
		let t128: R<2>;
		let t129 = bits(&live);
		if t129.count_ones() <= 2 {
			let t130 = words4(t123);
			let t131 = words2(t125);
			let t132 = words2(t127);
			let mut t133 = [0u32; 8];
			let mut t134 = t129;
			while t134 != 0 {
				let j = t134.trailing_zeros() as usize;
				t134 &= t134 - 1;
				let t135 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j]);
				t133[j] = t135;
			}
			t128 = regs2(t133);
		} else {
			t128 = i3440cf059c1b5924(l, lid0, live, t123, t125, t127);
		}
		let t136: R<2> = lo(t128);
		let t137 = t121 + cat_w(t136, Z2);
		x8 = lda_u32(t137, live);
		let t138 = ix_on(live, t2);
		let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 88);
		let t140: R<2>;
		let t141 = bits(&live);
		if t141.count_ones() <= 2 {
			let t142 = words4(t139);
			let t143 = words2(x5);
			let mut t144 = [0u32; 8];
			let mut t145 = t141;
			while t145 != 0 {
				let j = t145.trailing_zeros() as usize;
				t145 &= t145 - 1;
				let t146: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t147 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t142[8 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t146, t143[j]);
				t144[j] = t147;
			}
			t140 = regs2(t144);
		} else {
			t140 = ie2683c70c839e9cc(l, lid0, live, t139, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		x9 = t140;
		let t148 = splat(2147483648u32);
		let t149 = x8 & t148;
		let t150 = cne_r(t149, t11);
		let t151 = cne_r(x9, t40);
		let t152 = t150 & t151;
		let t153 = live & t152;
		if any(&t153) {
			let t154 = ix_on(t153, t2);
			let t155 = ld_u64(x0b as *const u8, t154, 88);
			let t156: R<4>;
			let t157 = bits(&t153);
			if t157.count_ones() <= 2 {
				let t158 = words4(t155);
				let t159 = words2(x9);
				let t160 = words2(x8);
				let t161 = words2(x3);
				let mut t162 = [0u32; 16];
				let mut t163 = t157;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t165 = i4a68c04089fb9f83(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t164, t159[j], t160[j], t161[j]);
					let t166: u64 = t165 as u64;
					t162[j] = t166 as u32;
					t162[8 + j] = (t166 >> 32) as u32;
				}
				t156 = regs4(t162);
			} else {
				t156 = i25c72e91d9e8b47e(l, lid0, t153, t155, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
			}
			res = bsl_w(t153, t156, res);
			live = live & !t153;
		}
		if any(&live) {
			let t167 = ix_on(live, t2);
			let t168 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t167, 88);
			let t169: R<2>;
			let t170 = bits(&live);
			if t170.count_ones() <= 2 {
				let t171 = words4(t168);
				let t172 = words2(x4);
				let mut t173 = [0u32; 8];
				let mut t174 = t170;
				while t174 != 0 {
					let j = t174.trailing_zeros() as usize;
					t174 &= t174 - 1;
					let t175 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t171[8 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8, t172[j]);
					t173[j] = t175;
				}
				t169 = regs2(t173);
			} else {
				t169 = i781c451ddbdf025e(l, lid0, live, t168, x4);
			}
			let t176: R<2>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = words2(x5);
				let t179 = words2(t169);
				let t180 = words2(x7);
				let mut t181 = [0u32; 8];
				let mut t182 = t177;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t178[j], t179[j], t180[j] as i32);
					t181[j] = t183;
				}
				t176 = regs2(t181);
			} else {
				t176 = i8e04424586032415(l, lid0, live, x0b, x0i, x5, t169, x7);
			}
			x10 = t176;
			let t184 = ix_on(live, t2);
			let t185 = ld_u64(x0b as *const u8, t184, 88);
			let t186 = ix_on(live, t2);
			let t187 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t186, 88);
			let t188 = i5369cc88dbea5df7(l, lid0, live, t185, t187, x5, x10, x8, x3);
			res = bsl_w(live, t188, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_xval`.
pub(super) unsafe fn i841616723aeb124d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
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
		let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
		let t13 = splat(4u32);
		let t14 = x1 + t13;
		let t15: R<2> = lo(t14);
		let t16 = t12 + cat_w(t15, Z2);
		let t17 = lda_u32(t16, t9);
		let t18 = i68849678b66cfa89(l, lid0, t9, x0b, x0i, t17);
		t8 = bsl_w(t9, t18, t8);
	}
	if any(&t10) {
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 88);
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

/// `clif_f16_number`.
pub(super) unsafe fn i84342b91e35797ad(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i27659de0b5698625(l, lid0, live, x0, &mut (*x1), 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), t1, t3, 1u32);
	x3 = lo(t4);
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7 = ia506212ae8d56a3e(l, lid0, live, x0, &mut (*x1), 0u32, x2);
		x5 = lo(t7);
		let t8 = x3 - x4;
		let t9 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 80u32);
		let t10 = t8 * t9;
		let t11 = x4 + t10;
		let t12 = t11 + x5;
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `own_get`.
pub(super) unsafe fn i843ae6d3a7f54909(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 184);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 184);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 184);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ib65330f6f2948d5c(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 184);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 184);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `enc_first_field`.
#[inline]
pub(super) unsafe fn i84708bc6268f454b(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0 as u64).wrapping_mul(64u64).checked_div(x1 as u64).unwrap_or(0) as u32;
	return res;
}

/// `own_of`.
pub(super) unsafe fn i84a6dbccb467aa3f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 72] {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 72];
	let mut live = k;
	let mut res: [u8; 72] = [0u8; 72];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 40); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 72]).read_unaligned();
	return res;
}

/// `text_it`.
pub(super) unsafe fn i84e508317d5a7390(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 40]; 8] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 8];
	let t9 = words2(x1_0);
	let t10 = words2(x1_4);
	let t11 = words2(x1_8);
	let t12 = words2(x1_12);
	let t13 = words2(x1_16);
	let t14 = words2(x1_20);
	let t15 = words2(x1_24);
	for j in 0..8 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..8 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `atoms_end`.
pub(super) unsafe fn i85189773dee835a0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ib161abb0e61ee47a(l, lid0, live, x0, 64u32, 8u32);
	let t1 = splat(8u32);
	let t2 = t1 * x1;
	let t3 = splat(t0);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32(a0 as *const u8, t5, 1);
	return res;
}

/// `desc_row`.
pub(super) unsafe fn i851c09288cf0ff52(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z2;
	x5 = x2;
	loop {
		let t4 = clt_r(x4, x5);
		let t5 = t4 & live;
		if !any(&t5) { break; }
		let t6 = x4 + x5;
		x6 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vdupq_n_s32(-1))));
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12 = clt_r(t11, x1);
		let t13 = t12 & live;
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = x6 + t14;
		} else {
			x5 = x6;
		}
	}
	let t15 = clt_r(x4, x2);
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
	let t17: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t15 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t27: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = bsl_w(t24, t29, t23);
	}
	{
		let t30 = splat64(0u64);
		t23 = bsl_w(t25, t30, t23);
	}
	res = t23;
	return res;
}

/// `phase_segments`.
pub(super) unsafe fn i8537b6efffc18ed5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t5, 64);
	x3 = ic7aab19cdb1ec431(l, lid0, live, t2, 12u32, t4, t6);
	let t7 = iota(x2);
	let t8 = Z2;
	let t9 = cgt_r(t7, t8);
	let t10 = live & t9;
	let mut t11: R<2> = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_sub(1u32).wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t15 = x3 + t14;
		let t16: R<2> = lo(t15);
		let t17 = t13 + cat_w(t16, Z2);
		let t18 = lda_u32(t17, t10);
		let t19 = ix_on(t10, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = t20 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t10);
		let t26 = ia893995ad5e9f059(l, lid0, t10, x0b, x0i, t18, t25);
		let t27 = splat(0i32 as u32);
		let t28 = ceq_r(t26, t27);
		t11 = bsl_r(t10, t28, t11);
	}
	let t29 = live & t11;
	if any(&t29) {
		let t30 = ix_on(t29, t0);
		let t31 = ld_u64(x1b as *const u8, t30, 64);
		let t32 = ix_on(t29, t0);
		let t33 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t32, 64);
		let t34: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t35 = t33 + t34;
		let t36: R<2> = lo(t35);
		let t37 = t31 + cat_w(t36, Z2);
		let t38 = splat(0i32 as u32);
		sta_u32(t37, t29, t38);
		live = live & !t29;
	}
	if any(&live) {
		let t39 = splat(0i32 as u32);
		x4 = t39;
		x5 = x2;
		let mut t40 = live;
		loop {
			let t41 = iota(x0i);
			let t42 = ix_on(t40, t41);
			let t43 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t42, 40);
			let t44 = iota(x5);
			let t45 = clt_r(t44, t43);
			let t46 = t40 & t45;
			let mut t47: R<2> = t45;
			if any(&t46) {
				let t48 = ceq_r(t44, t7);
				let t49 = t46 & !t48;
				let mut t50: R<2> = t48;
				if any(&t49) {
					let t51 = ix_on(t49, t0);
					let t52 = ld_u64(x1b as *const u8, t51, 64);
					let t53: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t54 = x3 + t53;
					let t55: R<2> = lo(t54);
					let t56 = t52 + cat_w(t55, Z2);
					let t57 = lda_u32(t56, t49);
					let t58 = ix_on(t49, t0);
					let t59 = ld_u64(x1b as *const u8, t58, 64);
					let t60: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
					let t61 = x3 + t60;
					let t62: R<2> = lo(t61);
					let t63 = t59 + cat_w(t62, Z2);
					let t64 = lda_u32(t63, t49);
					let t65 = ia893995ad5e9f059(l, lid0, t49, x0b, x0i, t57, t64);
					let t66 = ceq_r(t65, t39);
					t50 = bsl_r(t49, t66, t50);
				}
				t47 = bsl_r(t46, t50, t47);
			}
			t40 = t40 & t47;
			if !any(&t40) { break; }
			let t67 = ix_on(t40, t0);
			let t68 = ld_u64(x1b as *const u8, t67, 64);
			let t69: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t70 = x3 + t69;
			let t71: R<2> = lo(t70);
			let t72 = t68 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t40);
			let t74: R<2>;
			let t75 = bits(&t40);
			if t75.count_ones() <= 2 {
				let t76 = words2(t73);
				let mut t77 = [0u32; 8];
				let mut t78 = t75;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					let t79 = i62c9fa80473e30d6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t76[j]);
					t77[j] = vgetq_lane_u32::<0>(t79[0]);
				}
				t74 = regs2(t77);
			} else {
				t74 = ief14ea44ae8deec8(l, lid0, t40, x0b, x0i, t73);
			}
			let t80 = x4 + t74;
			x4 = bsl_r(t40, t80, x4);
			let t81 = t40 & live;
			x5 = x5.wrapping_add(1u32);
		}
		let t82 = splat((-1i32) as u32);
		let t83: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t82[r]))));
		let t84 = splat(1i32 as u32);
		let t85: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
		let t86 = t83 | t85;
		let t87 = live & t86;
		if any(&t87) {
			i146bee5e3689b34e(l, lid0, t87, x1b, x1i, 1u32);
		}
		let t88 = splat((-1i32) as u32);
		let t89: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t88[r]))));
		let mut t90 = Z2;
		let t91 = live & t89;
		let t92 = live & !t89;
		{
			let t93 = splat((-1i32) as u32);
			t90 = bsl_r(t91, t93, t90);
		}
		{
			let t94: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t84[r]))));
			let mut t95 = Z2;
			let t96 = t92 & t94;
			let t97 = t92 & !t94;
			{
				t95 = bsl_r(t96, t84, t95);
			}
			{
				t95 = bsl_r(t97, x4, t95);
			}
			t90 = bsl_r(t92, t95, t90);
		}
		let t98 = ix_on(live, t0);
		let t99 = ld_u64(x1b as *const u8, t98, 64);
		let t100 = ix_on(live, t0);
		let t101 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t100, 64);
		let t102: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t103 = t101 + t102;
		let t104: R<2> = lo(t103);
		let t105 = t99 + cat_w(t104, Z2);
		sta_u32(t105, live, t90);
	}
}

/// `ic_get`.
pub(super) unsafe fn i858d8ff0e83197a8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i64 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u64 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	x3 = (x0.wrapping_add(4usize) as *const u32).read_unaligned();
	x4 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	x5 = (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if ((x2) == (0u32)) {
		res = x5;
		return res;
	}
	if ((x2) == (1u32)) {
		let t0 = i4d701c88fb99c125(l, lid0, live, x0);
		let t1 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t2 = i2227fffacd1c5c72(l, lid0, live, t0, (x1 as u64).wrapping_mul(x3 as u64), t1);
		res = x5.wrapping_add(t2 as i64);
		return res;
	}
	if ((x2) == (2u32)) {
		x6 = 0u32;
		x7 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
		loop {
			if !(x7.wrapping_sub(x6) > 1u32) { break; }
			x8 = x6.wrapping_add(x7).checked_div(2u32).unwrap_or(0);
			let t3 = ia8b423c11546ccb5(l, lid0, live, x0, x8);
			if ((t3) <= (x1)) {
				x6 = x8;
			} else {
				x7 = x8;
			}
		}
		let t4 = i4d701c88fb99c125(l, lid0, live, x0);
		let t5 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		let t6 = i2227fffacd1c5c72(l, lid0, live, t4, (x6 as u64).wrapping_mul(x3 as u64), t5);
		res = x5.wrapping_add(t6 as i64);
		return res;
	}
	if ((x2) == (3u32)) {
		let t7: u64;
		if ((x3) == (0u32)) {
			t7 = 0u64;
		} else {
			let t8 = i4d701c88fb99c125(l, lid0, live, x0);
			let t9 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
			t7 = i2227fffacd1c5c72(l, lid0, live, t8, (x1 as u64).wrapping_mul(x3 as u64), t9);
		}
		x9 = t7;
		let t10 = i65def697ce86e620(l, lid0, live, x1, (x0.wrapping_add(32usize) as *const i64).read_unaligned());
		res = x5.wrapping_add(t10).wrapping_add((x0.wrapping_add(40usize) as *const i64).read_unaligned()).wrapping_add(x9 as i64);
		return res;
	}
	if ((x2) == (4u32)) {
		x10 = i29b115a976c7bf8e(l, lid0, live, x0);
		x11 = x1.wrapping_shr(7u32 as u32);
		let t11 = ic5274842bcb4f6c2(l, lid0, live, (x0.wrapping_add(16usize) as *const u32).read_unaligned() as u64, x3);
		x12 = t11.wrapping_mul(64u64);
		let t12 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
		x13 = i2227fffacd1c5c72(l, lid0, live, x10, (x11 as u64).wrapping_mul(x3 as u64), t12);
		let t13 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
		x14 = i2227fffacd1c5c72(l, lid0, live, x10, x12.wrapping_add((x11 as u64).wrapping_mul(x4 as u64)), t13);
		x15 = (x14 & 127u64) as u32;
		let t14 = i4d701c88fb99c125(l, lid0, live, x0);
		let t15 = i7f6e73bf88b6e7ad(l, lid0, live, x15);
		let t16: u64 = x14.wrapping_shr(7u64 as u32).wrapping_add(((x1 & 127u32) as u64).wrapping_mul(x15 as u64));
		x16 = i2227fffacd1c5c72(l, lid0, live, t14, t16, t15);
		res = x5.wrapping_add(x13 as i64).wrapping_add(x16 as i64);
		return res;
	}
	let t17 = i4d701c88fb99c125(l, lid0, live, x0);
	let t18 = i7f6e73bf88b6e7ad(l, lid0, live, x4);
	x17 = i2227fffacd1c5c72(l, lid0, live, t17, (x1 as u64).wrapping_mul(x4 as u64), t18);
	let t19 = i29b115a976c7bf8e(l, lid0, live, x0);
	let t20 = i7f6e73bf88b6e7ad(l, lid0, live, x3);
	let t21 = i2227fffacd1c5c72(l, lid0, live, t19, x17.wrapping_mul(x3 as u64), t20);
	res = x5.wrapping_add(t21 as i64);
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i85a42443cdd6af6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ia684d7ad60807054(l, lid0, live, x0, x1, x2);
	let t1 = i65a42414a609f36e(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `wv_run_bucket`.
pub(super) unsafe fn i85a7253fe0a51256(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z2; 5];
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 88);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	{
		let t7 = splat(4294967295u32);
		res = bsl_r(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 88);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 88);
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words4(t11);
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = regs2(t16);
		} else {
			t12 = ife986f66a3317ca9(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words2(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ifecf60dd9925c101(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = regs2(t23);
		} else {
			t20 = i74cc5bcae0ac2465(l, lid0, live, x4);
		}
		let t26: R<2> = lo(t20);
		let t27 = x5 + cat_w(t26, Z2);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30 = clt_r(t29, x9);
			let t31 = ceq_r(x7, t19);
			let t32 = t30 & t31;
			t28 = t28 & t32;
			if !any(&t28) { break; }
			let t33: R<2>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = words4(x5);
				let t36 = words2(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = regs2(t37);
			} else {
				let t40 = splat(x8);
				t33 = i67c4fd54a45ab1bb(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41 = ceq_r(t33, x2);
			let t42 = t28 & t41;
			let mut t43: R<2> = t41;
			if any(&t42) {
				let t44: R<2>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = words4(x5);
					let t47 = words2(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = regs2(t48);
				} else {
					let t51 = splat(x8);
					t44 = i67c4fd54a45ab1bb(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52 = ceq_r(t44, x6);
				t43 = bsl_r(t42, t52, t43);
			}
			let t53 = t28 & t43;
			{
				let t54 = splat(x8);
				x7 = bsl_r(t53, t54, x7);
			}
			let t55 = t28 & live;
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57 = ceq_r(x7, t19);
		let t58 = live & t57;
		{
			res = bsl_r(t58, t19, res);
			live = live & !t58;
		}
		if any(&live) {
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t60 = x2 | t59;
			let t61 = splat(2654435769u32);
			x10 = t61 ^ t60;
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 88);
				let t65: R<2>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = words4(t64);
					let t68 = words2(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = regs2(t69);
				} else {
					t65 = icbe997ebadc373c4(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73 = clt_r(t72, t65);
				t62 = t62 & t73;
				if !any(&t62) { break; }
				let t74: R<2> = R(core::array::from_fn(|r| vshlq_u32(x6[r], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))));
				let t75 = splat(1u32);
				let t76 = t74 & t75;
				let t77 = cne_r(t76, t4);
				let t78 = t62 & t77;
				if any(&t78) {
					let t79: R<2>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = words2(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i810d499c41928af9(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = regs2(t82);
					} else {
						let t85 = splat(x11);
						t79 = ia1359a0fdae0f49b(l, lid0, t78, x1, t85);
					}
					let t86 = ic1a111d6b43f154c(l, lid0, t78, x0b, x0i, t79);
					let t87: R<2>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = words2(x10);
						let t90 = words4(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = regs2(t91);
					} else {
						t87 = i025fb9e8d7c8f80d(l, lid0, t78, x10, t86);
					}
					x10 = bsl_r(t78, t87, x10);
				}
				let t94 = t62 & live;
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
			x10 = x10 ^ t96;
			let t97: R<2>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = words4(x5);
				let t100 = words2(x4);
				let t101 = words2(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = regs2(t102);
			} else {
				t97 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(live, t97, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
			let t105: R<2>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = words4(x5);
				let t108 = words2(x4);
				let t109 = words2(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = regs2(t110);
			} else {
				t105 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<2>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = words4(x5);
				let t116 = words2(x4);
				let t117 = words2(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = regs2(t118);
			} else {
				t113 = i67c4fd54a45ab1bb(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122 = t113 - t121;
			let t123 = x10 & t122;
			let t124 = splat(4u32);
			let t125 = t124 * t123;
			let t126 = t105 + t125;
			res = bsl_r(live, t126, res);
			live = live & !live;
		}
	}
	res
}

/// `n_add`.
pub(super) unsafe fn i85c279888c4e1613(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(4u64);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_node_col`.
pub(super) unsafe fn i85d1fdb37ae7eb81(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(2u32);
	let t1 = ceq_r(x0, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(3u32);
		let t7 = ceq_r(x0, t6);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, t0, t8);
		}
		{
			let t11 = splat(6u32);
			let t12 = ceq_r(x0, t11);
			let mut t13 = Z2;
			let t14 = t10 & t12;
			let t15 = t10 & !t12;
			{
				let t16 = splat(4294967295u32);
				t13 = bsl_r(t14, t16, t13);
			}
			{
				let t17 = splat(1u32);
				t13 = bsl_r(t15, t17, t13);
			}
			t8 = bsl_r(t10, t13, t8);
		}
		t2 = bsl_r(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `own_get`.
pub(super) unsafe fn i86475c2069432f04(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 112);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = ibb88135bdbfd5512(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 112);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 112);
		let t22: R<4>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = words4(t19);
			let t25 = words2(t21);
			let t26 = words2(x1);
			let t27 = words2(x2);
			let mut t28 = [0u32; 16];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2a7d88ba22bba310(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[8 + j] = vgetq_lane_u32::<0>(t30[2]);
			}
			t22 = regs4(t28);
		} else {
			t22 = i947fcedc5fa78b41(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = bsl_w(t6, t22, t4);
	}
	res = t4;
	return res;
}

/// `wv_owner`.
pub(super) unsafe fn i8651d39cc92f5b48(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, t0);
	let t2: u32;
	if t1 {
		t2 = 5u32;
	} else {
		let t3 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
		t2 = if32a785b3af23fd0(l, lid0, live, t3);
	}
	res = t2;
	return res;
}

/// `sk_clear_form`.
pub(super) unsafe fn i8658ba6f8ff7fb00(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3 = clt_r(t1, t2);
			if !all(&t3) { break; }
			let t4 = Z2;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			vst1q_u32(t5.add(4), t4[1]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9 = clt_r(t7, t8);
			t6 = t6 & t9;
			if !any(&t6) { break; }
			let t10 = Z2;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
				vst1q_u32(t11.add(4), t10[1]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12 = t6 & live;
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = Z2;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			vst1q_u32(t17.add(4), t16[1]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21 = clt_r(t19, t20);
			t18 = t18 & t21;
			if !any(&t18) { break; }
			let t22 = Z2;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
				vst1q_u32(t23.add(4), t22[1]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24 = t18 & live;
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `merge_digests_items_n`.
pub(super) unsafe fn i86b8e403b5c03004(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `bloom_words`.
pub(super) unsafe fn i86be5c68b4e5ff9a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	x2 = 1u32;
	loop {
		if !(x2 < x1) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i86d79f21cbc1c474(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4 = tst_r(t3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10 = x1 - t9;
		let t11: R<4>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(t7);
			let t14 = words2(t10);
			let t15 = words2(x2);
			let mut t16 = [0u32; 16];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[8 + j] = (t19 >> 32) as u32;
			}
			t11 = regs4(t16);
		} else {
			t11 = i1c5ec8f209decd30(l, lid0, t5, t7, t10, x2);
		}
		res = bsl_w(t5, t11, res);
		live = live & !t5;
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23 = live & t22;
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<4>;
			let t27 = bits(&t23);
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
				t26 = iafb2cfadabd7f763(l, lid0, t23, t25, x1, x2);
			}
			res = bsl_w(t23, t26, res);
			live = live & !t23;
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37 = ceq_r(t35, t36);
			let mut t38 = Z4;
			let t39 = live & t37;
			let t40 = live & !t37;
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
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
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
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

/// `replace_rows_replace_items_inner`.
pub(super) unsafe fn i86e0eb64b877d470(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					id0cf9d0055c9bfeb(l, lid0, arg0);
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
							let t24 = i0f7d46afe00846ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0f7d46afe00846ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_rel_get`.
pub(super) unsafe fn i86f245fc0d0797d7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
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
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = splat(8u32);
			let t12 = x10 + t11;
			let t13: R<2> = lo(t12);
			let t14 = x0 + cat_w(t13, Z2);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16 = x10 + t15;
			let t17: R<2> = lo(t16);
			let t18 = x0 + cat_w(t17, Z2);
			x13 = lda_u64(t18, t7);
			let t19 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t19[r])));
			let t20 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
			let t21 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t21[r], vdupq_n_u32(255))));
			let t22 = cne_r(x20, t4);
			let t23 = t7 & t22;
			if any(&t23) {
				let t24 = splat(4u32);
				let t25 = x10 + t24;
				let t26: R<2> = lo(t25);
				let t27 = x0 + cat_w(t26, Z2);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = x21 & t28;
				let t29 = cne_r(x22, t0);
				let mut t30 = Z2;
				let t31 = t23 & t29;
				let t32 = t23 & !t29;
				{
					let t33 = splat(x8);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					t30 = bsl_r(t32, x10, t30);
				}
				x23 = t30;
				let t34: R<2> = lo(x13);
				x24 = x23 + t34;
				let t35 = splat(152u32);
				let t36 = x10 + t35;
				let t37: R<2> = lo(t36);
				let t38 = x0 + cat_w(t37, Z2);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40 = x10 + t39;
				let t41: R<2> = lo(t40);
				let t42 = x0 + cat_w(t41, Z2);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t43[r])));
				let t44 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r])));
				let t45 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t45[r], vdupq_n_u32(255))));
				let t46: R<2> = lo(x25);
				x30 = x10 + t46;
				let t47 = cne_r(x29, t4);
				let mut t48 = Z2;
				let t49 = t23 & t47;
				let t50 = t23 & !t47;
				{
					t48 = bsl_r(t49, x30, t48);
				}
				{
					t48 = bsl_r(t50, x24, t48);
				}
				x31 = t48;
				x32 = x31;
				x10 = bsl_r(t23, x32, x10);
				t10 = t10 | t23;
			}
			let t51 = t7 & !t22;
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_r(t51, x33, x11);
				x12 = bsl_r(t51, x34, x12);
				t8 = t8 | t51;
			}
		}
		x35 = x6 - x12;
		let t52 = splat(40u32);
		x36 = x11 + t52;
		let t53: R<4>;
		let t54 = bits(&t6);
		if t54.count_ones() <= 2 {
			let t55 = words4(x0);
			let t56 = words2(x36);
			let t57 = words2(x35);
			let t58 = words2(x7);
			let mut t59 = [0u32; 16];
			let mut t60 = t54;
			while t60 != 0 {
				let j = t60.trailing_zeros() as usize;
				t60 &= t60 - 1;
				let t61 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t55[8 + j] as u64) << 32 | t55[j] as u64) as usize as *const u8, t56[j], t57[j], t58[j]);
				t59[j] = vgetq_lane_u32::<0>(t61[0]);
				t59[8 + j] = vgetq_lane_u32::<0>(t61[2]);
			}
			t53 = regs4(t59);
		} else {
			t53 = id99151583d553e8f(l, lid0, t6, x0, x36, x35, x7);
		}
		x37 = t53;
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t62 = live & !t5;
	if any(&t62) {
		let t63 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t63, t62);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u32);
		let t64: R<4>;
		let t65 = bits(&t62);
		if t65.count_ones() <= 2 {
			let t66 = words4(x0);
			let t67 = words2(x40);
			let t68 = words2(x7);
			let mut t69 = [0u32; 16];
			let mut t70 = t65;
			while t70 != 0 {
				let j = t70.trailing_zeros() as usize;
				t70 &= t70 - 1;
				let t71 = i6480e056465cad7e(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, x41, t67[j], t68[j]);
				t69[j] = vgetq_lane_u32::<0>(t71[0]);
				t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
			}
			t64 = regs4(t69);
		} else {
			let t72 = splat(x41);
			t64 = id99151583d553e8f(l, lid0, t62, x0, t72, x40, x7);
		}
		x42 = t64;
		x43 = x42;
		x9 = bsl_w(t62, x43, x9);
	}
	res = x9;
	return res;
}

/// `sk_label_put`.
pub(super) unsafe fn i86f4914f715e4109(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

