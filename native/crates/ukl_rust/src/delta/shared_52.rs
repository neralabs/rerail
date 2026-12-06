//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn if96c81a25e91d9b8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x27: u32 = 0;
	let mut x38: u32 = 0;
	let mut x45: u32 = 0;
	let mut x48: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x55: u32 = 0;
	let mut x69: u32 = 0;
	let mut x77: u32 = 0;
	let mut x90: u32 = 0;
	let mut x98: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x20, mut x22, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x40, mut x41, mut x42, mut x43, mut x44, mut x46, mut x49, mut x50, mut x54, mut x56, mut x57, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x84, mut x85, mut x86, mut x87, mut x88, mut x89, mut x92, mut x93, mut x94, mut x95, mut x96, mut x97, mut x100, mut x101, mut x102, mut x103] = [Z2; 62];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x19, mut x23, mut x24, mut x36, mut x39, mut x47, mut x58, mut x59, mut x60, mut x61, mut x70, mut x83, mut x91, mut x99] = [Z4; 20];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i1c292bc388c3845a(l, lid0, live, x0, x1, x2, x3, t5);
	let t7 = !t6;
	let t8 = live & t7;
	{
		let t9 = Z2;
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x9, x10);
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = ide2c36c4db0d1a54(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t15);
		} else {
			t13 = i51c9a20baecd7001(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = ie756332fb99b4538(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i1faeeb107d76fb8c(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i120fd7bd47484a35(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			let t32 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = regs4(t35);
		} else {
			let t39 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<4>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = regs4(t42);
		} else {
			let t46 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat64(0i64 as u64);
		x19 = t47;
		x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x21 = 0u32;
		let mut t48 = live;
		loop {
			let t49 = splat(x21);
			let t50 = clt_r(t49, x11);
			let t51 = t50 & x12;
			let t52 = !x20;
			let t53 = t51 & t52;
			t48 = t48 & t53;
			if !any(&t48) { break; }
			let mut t54 = Z2;
			let t55 = splat64(x1 as usize as u64);
			let t56 = splat(x21);
			x22 = ibf5c35ea65c5f29a(l, lid0, t48, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t56);
			let t57 = splat64(x1 as usize as u64);
			x23 = if5b8ea083169c527(l, lid0, t48, x0, t57, x8.as_mut_ptr() as *const u8, 0u32, x22);
			let t58 = eq64(x23, x16);
			let t59 = eq64(x23, x18);
			let t60 = t58 | t59;
			let t61 = t48 & !t60;
			let mut t62: R<2> = t60;
			if any(&t61) {
				let t63 = splat64(x1 as usize as u64);
				let t64 = ib1a3f23dfb317c2f(l, lid0, t61, x0, t63, x8.as_mut_ptr() as *const u8, 0u32, x22);
				let t65 = splat64(x1 as usize as u64);
				let t66 = i35a848111d7b979d(l, lid0, t61, x0, t65, x8.as_mut_ptr() as *const u8, 0u32, x22);
				let t67: R<2>;
				let t68 = bits(&t61);
				if t68.count_ones() <= 2 {
					let t69 = words4(t64);
					let t70 = words2(t66);
					let mut t71 = [0u32; 8];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64, t70[j]);
						t71[j] = t73;
					}
					t67 = regs2(t71);
				} else {
					let t74 = splat64(x1 as usize as u64);
					t67 = iec951196566f6949(l, lid0, t61, t74, t64, t66);
				}
				let t75 = splat(4294967295u32);
				let t76 = ceq_r(t67, t75);
				t62 = bsl_r(t61, t76, t62);
			}
			let t77 = t48 & t62;
			if any(&t77) {
				t54 = t54 | t77;
			}
			let t78: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t48[r], live[r]), t54[r])));
			if any(&t78) {
				let t79 = splat64(x1 as usize as u64);
				let t80 = Z2;
				let t81 = x8.as_mut_ptr() as *const u8;
				let t82 = i9b13e915ac44866c(l, lid0, t78, x0, t79, t81, 0u32, x22, t80, &mut x24);
				let t83 = splat(1u32);
				let t84 = ceq_r(t82, t83);
				let t85 = t78 & t84;
				{
					x19 = bsl_w(t85, x24, x19);
					let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x20 = bsl_r(t85, t86, x20);
				}
			}
			let t87 = t48 & live;
			let t88 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t89 = splat(4294967295u32);
		x25 = t89;
		let t90 = Z2;
		x26 = t90;
		x27 = 0u32;
		let mut t91 = live;
		loop {
			let t92 = splat(x27);
			let t93 = clt_r(t92, x11);
			t91 = t91 & t93;
			if !any(&t91) { break; }
			let t94 = splat64(x1 as usize as u64);
			let t95 = splat(x27);
			let t96 = ibf5c35ea65c5f29a(l, lid0, t91, x0, t94, x8.as_mut_ptr() as *const u8, 0u32, t95);
			let t97 = splat64(x1 as usize as u64);
			let t98 = if5b8ea083169c527(l, lid0, t91, x0, t97, x8.as_mut_ptr() as *const u8, 0u32, t96);
			let t99: R<2>;
			let t100 = bits(&t91);
			if t100.count_ones() <= 2 {
				let t101 = words4(t98);
				let mut t102 = [0u32; 8];
				let mut t103 = t100;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t101[8 + j] as u64) << 32 | t101[j] as u64) as i64);
					t102[j] = if t104 { u32::MAX } else { 0 };
				}
				t99 = regs2(t102);
			} else {
				let t105 = splat64(x1 as usize as u64);
				t99 = i8b09ae887d7f6382(l, lid0, t91, t105, t98);
			}
			let t106 = !t99;
			let t107 = t91 & t106;
			if any(&t107) {
				let t108 = x26;
				x26 = x26 - t107;
				let t109 = ix_on(t107, t0);
				let t110 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t109, 56);
				let t111 = cgt_r(t110, t90);
				let t112 = ix_on(t107, t0);
				let t113 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t112, 56);
				let t114 = ceq_r(x26, t113);
				let t115 = t111 & t114;
				let t116 = t107 & t115;
				{
					let t117 = splat(x27);
					x25 = bsl_r(t116, t117, x25);
				}
			}
			let t118 = t91 & live;
			let t119 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		let t120 = ix_on(live, t0);
		let t121 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t120, 56);
		let t122 = ceq_r(t121, t90);
		let t123 = !x12;
		let t124 = t122 & t123;
		let t125 = ix_on(live, t0);
		let t126 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t125, 56);
		let t127 = splat(1u32);
		let t128 = x26 + t127;
		let t129 = ceq_r(t126, t128);
		x28 = t124 & t129;
		let t130 = ix_on(live, t0);
		let t131 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t130, 56);
		let t132 = splat(2u32);
		let t133 = ceq_r(t131, t132);
		let mut t134 = Z2;
		let t135 = live & t133;
		let t136 = live & !t133;
		if any(&t135) {
			let t137 = ix_on(t135, t0);
			let t138 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t137, 56);
			let t139: R<2>;
			let t140 = bits(&t135);
			if t140.count_ones() <= 2 {
				let t141 = words2(t138);
				let mut t142 = [0u32; 8];
				let mut t143 = t140;
				while t143 != 0 {
					let j = t143.trailing_zeros() as usize;
					t143 &= t143 - 1;
					let t144 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t141[j], 4u32);
					t142[j] = t144;
				}
				t139 = regs2(t142);
			} else {
				let t145 = splat64(x1 as usize as u64);
				t139 = i1d6107b802806e0e(l, lid0, t135, t145, t138, 4u32);
			}
			t134 = bsl_r(t135, t139, t134);
		}
		{
			t134 = bsl_r(t136, t90, t134);
		}
		x29 = t134;
		let t146 = splat(3u32);
		let t147 = ceq_r(x29, t146);
		let t148 = splat(4u32);
		let t149 = ceq_r(x29, t148);
		let t150 = t147 | t149;
		let t151 = !x12;
		let t152 = t150 & t151;
		let t153 = ix_on(live, t0);
		let t154 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t153, 56);
		let t155 = x26 + t127;
		let t156 = ceq_r(t154, t155);
		x30 = t152 & t156;
		x31 = x28 | x30;
		let t157: R<2> = lo(x9);
		let t158 = x4 + t90;
		let t159 = words2(t158);
		stj_u32(live, t157, |j| (x1 as *mut u8).add(t159[j] as usize * 1));
		let t160: R<2> = lo(x10);
		let t161 = x4 + t148;
		let t162 = words2(t161);
		stj_u32(live, t160, |j| (x1 as *mut u8).add(t162[j] as usize * 1));
		let t163: R<2> = lo(x13);
		let t164 = splat(8u32);
		let t165 = x4 + t164;
		let t166 = words2(t165);
		stj_u32(live, t163, |j| (x1 as *mut u8).add(t166[j] as usize * 1));
		let t167 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t168 = splat(12u32);
		let t169 = x4 + t168;
		let t170 = words2(t169);
		stj_u32(live, t167, |j| (x1 as *mut u8).add(t170[j] as usize * 1));
		let t171 = splat(16u32);
		let t172 = x4 + t171;
		let t173 = words2(t172);
		stj_u32(live, x25, |j| (x1 as *mut u8).add(t173[j] as usize * 1));
		let mut t174 = Z2;
		let t175 = live & x12;
		let t176 = live & !x12;
		{
			t174 = bsl_r(t175, t90, t174);
		}
		{
			let mut t177 = Z2;
			let t178 = t176 & x28;
			let t179 = t176 & !x28;
			{
				t177 = bsl_r(t178, t132, t177);
			}
			{
				t177 = bsl_r(t179, t127, t177);
			}
			t174 = bsl_r(t176, t177, t174);
		}
		x32 = t174;
		let t180 = ix_on(live, t0);
		let t181 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t180, 56);
		let t182 = ceq_r(t181, t127);
		let t183 = live & t182;
		{
			let mut t184 = Z2;
			let t185 = t183 & x12;
			let t186 = t183 & !x12;
			{
				let t187 = splat(5u32);
				t184 = bsl_r(t185, t187, t184);
			}
			{
				t184 = bsl_r(t186, t146, t184);
			}
			x32 = bsl_r(t183, t184, x32);
		}
		let t188 = ix_on(live, t0);
		let t189 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t188, 56);
		let t190 = ceq_r(t189, t132);
		let t191 = live & t190;
		{
			let mut t192 = Z2;
			let t193 = t191 & x12;
			let t194 = t191 & !x12;
			{
				let t195 = splat(6u32);
				t192 = bsl_r(t193, t195, t192);
			}
			{
				let mut t196 = Z2;
				let t197 = t194 & x30;
				let t198 = t194 & !x30;
				{
					let t199 = splat(7u32);
					t196 = bsl_r(t197, t199, t196);
				}
				{
					t196 = bsl_r(t198, t148, t196);
				}
				t192 = bsl_r(t194, t196, t192);
			}
			x32 = bsl_r(t191, t192, x32);
		}
		let t200 = splat(20u32);
		let t201 = x4 + t200;
		let t202 = words2(t201);
		stj_u32(live, x32, |j| (x1 as *mut u8).add(t202[j] as usize * 1));
		let mut t203 = Z2;
		let t204 = live & x31;
		let t205 = live & !x31;
		{
			t203 = bsl_r(t204, t127, t203);
		}
		{
			t203 = bsl_r(t205, t90, t203);
		}
		let t206 = x11 + t203;
		let t207 = splat(24u32);
		let t208 = x4 + t207;
		let t209 = words2(t208);
		stj_u32(live, t206, |j| (x1 as *mut u8).add(t209[j] as usize * 1));
		let t210 = splat(28u32);
		let t211 = x4 + t210;
		let t212 = words2(t211);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t212[j] as usize * 1));
		let t213 = splat(32u32);
		let t214 = x4 + t213;
		let t215 = words2(t214);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t215[j] as usize * 1));
		let t216 = splat(36u32);
		let t217 = x4 + t216;
		let t218 = words2(t217);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t218[j] as usize * 1));
		let t219 = splat(40u32);
		let t220 = x4 + t219;
		let t221 = words2(t220);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
		let t222 = splat(44u32);
		let t223 = x4 + t222;
		let t224 = words2(t223);
		stj_u32(live, t90, |j| (x1 as *mut u8).add(t224[j] as usize * 1));
		x33 = t168;
		x34 = t90;
		x35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x36 = splat64(0u64);
		let t225 = live & x28;
		if any(&t225) {
			let t226 = t148 * x33;
			let t227 = x4 + t226;
			let t228 = splat(7u32);
			let t229 = words2(t227);
			stj_u32(t225, t228, |j| (x1 as *mut u8).add(t229[j] as usize * 1));
			let t230: R<2> = lo(x13);
			let t231 = x33 + t127;
			let t232 = t148 * t231;
			let t233 = x4 + t232;
			let t234 = words2(t233);
			stj_u32(t225, t230, |j| (x1 as *mut u8).add(t234[j] as usize * 1));
			let t235 = x33 + t132;
			let t236 = t148 * t235;
			let t237 = x4 + t236;
			let t238 = words2(t237);
			stj_u32(t225, x14, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239 = x33 + t146;
			let t240 = t148 * t239;
			let t241 = x4 + t240;
			let t242 = splat(511u32);
			let t243 = words2(t241);
			stj_u32(t225, t242, |j| (x1 as *mut u8).add(t243[j] as usize * 1));
			let t244 = x33 + t148;
			let t245 = t148 * t244;
			let t246 = x4 + t245;
			let t247 = words2(t246);
			stj_u32(t225, t89, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
			let t248 = splat(5u32);
			let t249 = x33 + t248;
			let t250 = t148 * t249;
			let t251 = x4 + t250;
			let t252 = words2(t251);
			stj_u32(t225, t89, |j| (x1 as *mut u8).add(t252[j] as usize * 1));
			let t253 = splat(6u32);
			let t254 = x33 + t253;
			let t255 = t148 * t254;
			let t256 = x4 + t255;
			let t257 = words2(t256);
			stj_u32(t225, t90, |j| (x1 as *mut u8).add(t257[j] as usize * 1));
			x37 = t90;
			x38 = 0u32;
			let mut t258 = t225;
			loop {
				let t259 = splat(x38);
				let t260 = clt_r(t259, x14);
				t258 = t258 & t260;
				if !any(&t258) { break; }
				let t261 = x8.as_mut_ptr() as *const u8;
				x40 = ib5bfc82c45654d49(l, lid0, t258, x0, x1, t261, 0u32, x38, &mut x39);
				x41 = t90;
				let t262 = x33 + t164;
				let t263 = splat(4u32.wrapping_mul(x38));
				x42 = t262 + t263;
				let t264 = t148 * x42;
				let t265 = x4 + t264;
				let t266 = words2(t265);
				stj_u32(t258, t90, |j| (x1 as *mut u8).add(t266[j] as usize * 1));
				let t267 = ceq_r(x40, t127);
				let t268 = t258 & t267;
				if any(&t268) {
					let t269: R<2>;
					let t270 = bits(&t268);
					if t270.count_ones() <= 2 {
						let t271 = words2(x4);
						let t272 = words2(x42);
						let t273 = words4(x39);
						let mut t274 = [0u32; 8];
						let mut t275 = t270;
						while t275 != 0 {
							let j = t275.trailing_zeros() as usize;
							t275 &= t275 - 1;
							let t276 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t271[j], t272[j], ((t273[8 + j] as u64) << 32 | t273[j] as u64) as i64);
							t274[j] = t276;
						}
						t269 = regs2(t274);
					} else {
						t269 = i54bcb1da4862f156(l, lid0, t268, x1, x4, x42, x39);
					}
					x43 = t269;
					let t277 = cne_r(x43, t89);
					let t278 = t268 & t277;
					if any(&t278) {
						x40 = bsl_r(t278, t146, x40);
						let t279 = x43 + t127;
						let t280 = t148 * t279;
						let t281 = x4 + t280;
						let t282 = ix_on(t278, t281);
						let t283 = ld_u32(x1 as *const u8, t282, 1);
						x41 = bsl_r(t278, t283, x41);
					}
					let t284 = t268 & !t277;
					{
						let t285: R<2>;
						let t286 = bits(&t284);
						if t286.count_ones() <= 2 {
							let mut t287 = [0u32; 8];
							let mut t288 = t286;
							while t288 != 0 {
								let j = t288.trailing_zeros() as usize;
								t288 &= t288 - 1;
								let t289 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x38);
								t287[j] = t289;
							}
							t285 = regs2(t287);
						} else {
							let t290 = i1810c14a5cd977f1(l, lid0, t284, 0u32, 254u32, x38);
							t285 = splat(t290);
						}
						x41 = bsl_r(t284, t285, x41);
					}
				}
				let t291 = t258 & !t267;
				if any(&t291) {
					let t292 = ceq_r(x40, t253);
					let t293 = t291 & t292;
					{
						res = bsl_r(t293, t253, res);
						live = live & !t293;
					}
					let t294 = t291 & !t292;
					if any(&t294) {
						let t295 = ceq_r(x40, t90);
						let t296 = t294 & t295;
						{
							res = bsl_r(t296, t164, res);
							live = live & !t296;
						}
					}
				}
				let t297 = t258 & live;
				if any(&t297) {
					let t298 = ceq_r(x40, t148);
					let t299 = ceq_r(x40, t248);
					let t300 = t298 | t299;
					let t301 = t297 & t300;
					{
						let t302 = splat(1u32.wrapping_shl(x38 as u32));
						let t303 = x37 | t302;
						x37 = bsl_r(t301, t303, x37);
					}
					let t304 = t148 * x42;
					let t305 = x4 + t304;
					let t306 = words2(t305);
					stj_u32(t297, x40, |j| (x1 as *mut u8).add(t306[j] as usize * 1));
					let t307 = x42 + t127;
					let t308 = t148 * t307;
					let t309 = x4 + t308;
					let t310 = words2(t309);
					stj_u32(t297, x41, |j| (x1 as *mut u8).add(t310[j] as usize * 1));
					let t311: R<2> = lo(x39);
					let t312 = x42 + t132;
					let t313 = t148 * t312;
					let t314 = x4 + t313;
					let t315 = words2(t314);
					stj_u32(t297, t311, |j| (x1 as *mut u8).add(t315[j] as usize * 1));
					let t316 = shr64(x39, 32u64 as u32);
					let t317: R<2> = lo(t316);
					let t318 = x42 + t146;
					let t319 = t148 * t318;
					let t320 = x4 + t319;
					let t321 = words2(t320);
					stj_u32(t297, t317, |j| (x1 as *mut u8).add(t321[j] as usize * 1));
				}
				let t322 = t258 & live;
				let t323 = x38;
				x38 = x38.wrapping_add(1u32);
				t258 = t258 & live;
			}
			let t324 = t225 & live;
			if any(&t324) {
				let t325 = x33 + t228;
				let t326 = t148 * t325;
				let t327 = x4 + t326;
				let t328 = words2(t327);
				stj_u32(t324, x37, |j| (x1 as *mut u8).add(t328[j] as usize * 1));
				let t329 = t148 * x14;
				let t330 = t164 + t329;
				let t331 = x33 + t330;
				x33 = bsl_r(t324, t331, x33);
				x34 = bsl_r(t324, t127, x34);
				let t332 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = bsl_r(t324, t332, x35);
			}
		}
		if any(&live) {
			let t333 = live & x30;
			if any(&t333) {
				let t334 = ix_on(t333, t0);
				let t335 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t334, 56);
				let t336: R<2>;
				let t337 = bits(&t333);
				if t337.count_ones() <= 2 {
					let t338 = words2(t335);
					let mut t339 = [0u32; 8];
					let mut t340 = t337;
					while t340 != 0 {
						let j = t340.trailing_zeros() as usize;
						t340 &= t340 - 1;
						let t341 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t338[j], 12u32);
						t339[j] = t341;
					}
					t336 = regs2(t339);
				} else {
					let t342 = splat64(x1 as usize as u64);
					t336 = i1d6107b802806e0e(l, lid0, t333, t342, t335, 12u32);
				}
				x44 = t336;
				let t343 = t148 * x33;
				let t344 = x4 + t343;
				let t345 = splat(7u32);
				let t346 = words2(t344);
				stj_u32(t333, t345, |j| (x1 as *mut u8).add(t346[j] as usize * 1));
				let t347 = ix_on(t333, t0);
				let t348 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t347, 56);
				let t349: R<2>;
				let t350 = bits(&t333);
				if t350.count_ones() <= 2 {
					let t351 = words2(t348);
					let mut t352 = [0u32; 8];
					let mut t353 = t350;
					while t353 != 0 {
						let j = t353.trailing_zeros() as usize;
						t353 &= t353 - 1;
						let t354 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t351[j], 8u32);
						t352[j] = t354;
					}
					t349 = regs2(t352);
				} else {
					let t355 = splat64(x1 as usize as u64);
					t349 = i1d6107b802806e0e(l, lid0, t333, t355, t348, 8u32);
				}
				let t356: R<2>;
				let t357 = bits(&t333);
				if t357.count_ones() <= 2 {
					let t358 = words2(x2);
					let t359 = words2(t349);
					let mut t360 = [0u32; 8];
					let mut t361 = t357;
					while t361 != 0 {
						let j = t361.trailing_zeros() as usize;
						t361 &= t361 - 1;
						let t362 = i71750972badcb608(l, lid0, splat(u32::MAX), t358[j], t359[j], 0u32);
						t360[j] = t362;
					}
					t356 = regs2(t360);
				} else {
					t356 = i2e54f17b03247c05(l, lid0, t333, x2, t349, t90);
				}
				let t363 = x33 + t127;
				let t364 = t148 * t363;
				let t365 = x4 + t364;
				let t366 = words2(t365);
				stj_u32(t333, t356, |j| (x1 as *mut u8).add(t366[j] as usize * 1));
				let t367 = x44 + t127;
				let t368 = x33 + t132;
				let t369 = t148 * t368;
				let t370 = x4 + t369;
				let t371 = words2(t370);
				stj_u32(t333, t367, |j| (x1 as *mut u8).add(t371[j] as usize * 1));
				let t372 = x33 + t146;
				let t373 = t148 * t372;
				let t374 = x4 + t373;
				let t375 = splat(511u32);
				let t376 = words2(t374);
				stj_u32(t333, t375, |j| (x1 as *mut u8).add(t376[j] as usize * 1));
				let t377 = ix_on(t333, t0);
				let t378 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t377, 56);
				let t379: R<2>;
				let t380 = bits(&t333);
				if t380.count_ones() <= 2 {
					let t381 = words2(t378);
					let mut t382 = [0u32; 8];
					let mut t383 = t380;
					while t383 != 0 {
						let j = t383.trailing_zeros() as usize;
						t383 &= t383 - 1;
						let t384 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t381[j], 0u32);
						t382[j] = t384;
					}
					t379 = regs2(t382);
				} else {
					let t385 = splat64(x1 as usize as u64);
					t379 = i1d6107b802806e0e(l, lid0, t333, t385, t378, 0u32);
				}
				let t386 = x33 + t148;
				let t387 = t148 * t386;
				let t388 = x4 + t387;
				let t389 = words2(t388);
				stj_u32(t333, t379, |j| (x1 as *mut u8).add(t389[j] as usize * 1));
				let t390 = splat(5u32);
				let t391 = x33 + t390;
				let t392 = t148 * t391;
				let t393 = x4 + t392;
				let t394 = splat(4294967293u32);
				let t395 = words2(t393);
				stj_u32(t333, t394, |j| (x1 as *mut u8).add(t395[j] as usize * 1));
				let t396 = splat(6u32);
				let t397 = x33 + t396;
				let t398 = t148 * t397;
				let t399 = x4 + t398;
				let t400 = words2(t399);
				stj_u32(t333, t90, |j| (x1 as *mut u8).add(t400[j] as usize * 1));
				let t401 = x33 + t345;
				let t402 = t148 * t401;
				let t403 = x4 + t402;
				let t404 = words2(t403);
				stj_u32(t333, t90, |j| (x1 as *mut u8).add(t404[j] as usize * 1));
				x45 = 0u32;
				let mut t405 = t333;
				loop {
					let t406 = splat(x45);
					let t407 = cle_r(t406, x44);
					t405 = t405 & t407;
					if !any(&t405) { break; }
					let t408 = x33 + t164;
					let t409 = splat(4u32.wrapping_mul(x45));
					x46 = t408 + t409;
					let t410 = splat(x45);
					let t411 = clt_r(t410, x44);
					let mut t412 = Z4;
					let t413 = t405 & t411;
					let t414 = t405 & !t411;
					if any(&t413) {
						let t415 = ix_on(t413, t0);
						let t416 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t415, 56);
						let t417: R<4>;
						let t418 = bits(&t413);
						if t418.count_ones() <= 2 {
							let t419 = words2(t416);
							let mut t420 = [0u32; 16];
							let mut t421 = t418;
							while t421 != 0 {
								let j = t421.trailing_zeros() as usize;
								t421 &= t421 - 1;
								let t422 = i21f7a441c276fdfd(l, lid0, splat(u32::MAX), x1, t419[j], x45);
								let t423: u64 = t422 as u64;
								t420[j] = t423 as u32;
								t420[8 + j] = (t423 >> 32) as u32;
							}
							t417 = regs4(t420);
						} else {
							let t424 = splat64(x1 as usize as u64);
							let t425 = splat(x45);
							t417 = i7210498683b14960(l, lid0, t413, t424, t416, t425);
						}
						t412 = bsl_w(t413, t417, t412);
					}
					{
						t412 = bsl_w(t414, t47, t412);
					}
					x47 = t412;
					let t426 = splat(x45);
					let t427 = clt_r(t426, x44);
					let mut t428 = Z2;
					let t429 = t405 & t427;
					let t430 = t405 & !t427;
					{
						t428 = bsl_r(t429, t127, t428);
					}
					{
						t428 = bsl_r(t430, t396, t428);
					}
					let t431 = t148 * x46;
					let t432 = x4 + t431;
					let t433 = words2(t432);
					stj_u32(t405, t428, |j| (x1 as *mut u8).add(t433[j] as usize * 1));
					let t434 = splat(x45);
					let t435 = clt_r(t434, x44);
					let mut t436 = Z2;
					let t437 = t405 & t435;
					let t438 = t405 & !t435;
					if any(&t437) {
						let t439: R<2>;
						let t440 = bits(&t437);
						if t440.count_ones() <= 2 {
							let mut t441 = [0u32; 8];
							let mut t442 = t440;
							while t442 != 0 {
								let j = t442.trailing_zeros() as usize;
								t442 &= t442 - 1;
								let t443 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x45);
								t441[j] = t443;
							}
							t439 = regs2(t441);
						} else {
							let t444 = i1810c14a5cd977f1(l, lid0, t437, 0u32, 254u32, x45);
							t439 = splat(t444);
						}
						t436 = bsl_r(t437, t439, t436);
					}
					{
						t436 = bsl_r(t438, t90, t436);
					}
					let t445 = x46 + t127;
					let t446 = t148 * t445;
					let t447 = x4 + t446;
					let t448 = words2(t447);
					stj_u32(t405, t436, |j| (x1 as *mut u8).add(t448[j] as usize * 1));
					let t449: R<2> = lo(x47);
					let t450 = x46 + t132;
					let t451 = t148 * t450;
					let t452 = x4 + t451;
					let t453 = words2(t452);
					stj_u32(t405, t449, |j| (x1 as *mut u8).add(t453[j] as usize * 1));
					let t454 = shr64(x47, 32u64 as u32);
					let t455: R<2> = lo(t454);
					let t456 = x46 + t146;
					let t457 = t148 * t456;
					let t458 = x4 + t457;
					let t459 = words2(t458);
					stj_u32(t405, t455, |j| (x1 as *mut u8).add(t459[j] as usize * 1));
					let t460 = t405 & live;
					let t461 = x45;
					x45 = x45.wrapping_add(1u32);
				}
				let t462 = x44 + t127;
				let t463 = t148 * t462;
				let t464 = t164 + t463;
				let t465 = x33 + t464;
				x33 = bsl_r(t333, t465, x33);
				x34 = bsl_r(t333, t127, x34);
				let t466 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = bsl_r(t333, t466, x35);
			}
			x48 = 0u32;
			let mut t467 = live;
			loop {
				let t468 = splat(x48);
				let t469 = clt_r(t468, x11);
				t467 = t467 & t469;
				if !any(&t467) { break; }
				let mut t470 = Z2;
				x49 = t89;
				let t471 = cne_r(x25, t89);
				let t472: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t471[r])));
				let t473 = t467 & t472;
				{
					x49 = bsl_r(t473, x25, x49);
				}
				let t474 = t467 & !t472;
				if any(&t474) {
					let t475 = cne_r(x25, t89);
					let t476: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x48 > 0u32 { u32::MAX } else { 0 }), t475[r])));
					x50 = t476 | x31;
					x51 = 0u32;
					let mut t477 = t474;
					loop {
						let t478 = splat(x51);
						let t479 = clt_r(t478, x11);
						let t480 = ceq_r(x49, t89);
						let t481 = t479 & t480;
						let t482 = t481 & x50;
						t477 = t477 & t482;
						if !any(&t477) { break; }
						let t483 = shr64(x36, (x51 as u64) as u32);
						let t484 = lo(t483) & t127;
						let t485 = eq64(cat_w(t484, Z2), splat64(0u64));
						let t486 = t477 & t485;
						let mut t487: R<2> = t485;
						if any(&t486) {
							let t488 = ia6f03fa5df39a33e(l, lid0, t486, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x33, x51, x12, x28, x13);
							t487 = bsl_r(t486, t488, t487);
						}
						let t489 = t477 & t487;
						{
							let t490 = splat(x51);
							x49 = bsl_r(t489, t490, x49);
						}
						let t491 = t477 & live;
						let t492 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t493 = ceq_r(x49, t89);
					let t494 = t474 & t493;
					if any(&t494) {
						x52 = 0u32;
						let mut t495 = t494;
						loop {
							let t496 = splat(x52);
							let t497 = clt_r(t496, x11);
							let t498 = ceq_r(x49, t89);
							let t499 = t497 & t498;
							t495 = t495 & t499;
							if !any(&t495) { break; }
							let t500 = shr64(x36, (x52 as u64) as u32);
							let t501 = lo(t500) & t127;
							let t502 = eq64(cat_w(t501, Z2), splat64(0u64));
							let t503 = t495 & t502;
							let mut t504: R<2> = t502;
							if any(&t503) {
								let t505 = splat(x52);
								let t506 = i0cfe4cf0608929f3(l, lid0, t503, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t505, x36, x4, x33);
								let t507 = !t506;
								t504 = bsl_r(t503, t507, t504);
							}
							let t508 = t495 & t504;
							{
								let t509 = splat(x52);
								x49 = bsl_r(t508, t509, x49);
							}
							let t510 = t495 & live;
							let t511 = x52;
							x52 = x52.wrapping_add(1u32);
						}
						x53 = 0u32;
						let mut t512 = t494;
						loop {
							let t513 = bits(&t512);
							if t513.count_ones() <= 2 {
								let mut t514 = t513;
								while t514 != 0 {
									let j = t514.trailing_zeros() as usize;
									t514 &= t514 - 1;
									let t515 = words2(x11);
									let mut x11_j: u32 = t515[j];
									let t516 = words4(x36);
									let mut x36_j: u64 = (t516[8 + j] as u64) << 32 | t516[j] as u64;
									let t517 = words2(x49);
									let mut x49_j: u32 = t517[j];
									let mut x53_j: u32 = x53;
									loop {
										let mut t518: bool = x53_j < x11_j;
										if t518 {
											t518 = x49_j == 4294967295u32;
										}
										if !t518 { break; }
										if (((((x36_j).wrapping_shr((((x53_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x49_j = x53_j;
										}
										let t519 = x53_j;
										x53_j = x53_j.wrapping_add(1u32);
									}
									let mut t520 = words2(x49);
									t520[j] = x49_j as u32;
									x49 = regs2(t520);
								}
								break;
							}
							let t521 = splat(x53);
							let t522 = clt_r(t521, x11);
							let t523 = ceq_r(x49, t89);
							let t524 = t522 & t523;
							t512 = t512 & t524;
							if !any(&t512) { break; }
							let t525 = shr64(x36, (x53 as u64) as u32);
							let t526 = lo(t525) & t127;
							let t527 = eq64(cat_w(t526, Z2), splat64(0u64));
							let t528 = t512 & t527;
							{
								let t529 = splat(x53);
								x49 = bsl_r(t528, t529, x49);
							}
							let t530 = t512 & live;
							let t531 = x53;
							x53 = x53.wrapping_add(1u32);
						}
						let mut t532 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t532 = ib529c0c554a33167(l, lid0, t494, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x49);
						}
						let t533 = t494 & t532;
						if any(&t533) {
							x54 = t89;
							x55 = 0u32;
							let mut t534 = t533;
							loop {
								let t535 = ceq_r(x54, t89);
								let t536: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x55 < 64u32 { u32::MAX } else { 0 }), t535[r])));
								t534 = t534 & t536;
								if !any(&t534) { break; }
								let t537 = splat(x55);
								let t538 = x6 + t537;
								let t539 = ix_on(t534, t538);
								x56 = ld_u8(x5 as *const u8, t539, 1);
								let t540 = clt_r(x56, x11);
								let t541: R<2> = lo(x56);
								let t542 = shrv64(x36, t541);
								let t543 = lo(t542) & t127;
								let t544 = eq64(cat_w(t543, Z2), splat64(0u64));
								let t545 = t540 & t544;
								let t546 = t534 & t545;
								let mut t547: R<2> = t545;
								if any(&t546) {
									let t548 = ib529c0c554a33167(l, lid0, t546, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56);
									t547 = bsl_r(t546, t548, t547);
								}
								let t549 = t534 & t547;
								let mut t550: R<2> = t547;
								if any(&t549) {
									let t551 = i0cfe4cf0608929f3(l, lid0, t549, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56, x36, x4, x33);
									let t552 = !t551;
									t550 = bsl_r(t549, t552, t550);
								}
								let t553 = t534 & t550;
								{
									x54 = bsl_r(t553, x56, x54);
								}
								let t554 = t534 & live;
								let t555 = x55;
								x55 = x55.wrapping_add(1u32);
							}
							let t556 = cne_r(x54, t89);
							let t557 = t533 & t556;
							{
								x49 = bsl_r(t557, x54, x49);
							}
						}
					}
				}
				let t558: R<2> = lo(x49);
				let t559 = shlv64(splat64(1u64), t558);
				let t560 = x36 | t559;
				x36 = bsl_w(t467, t560, x36);
				let t561 = splat64(x1 as usize as u64);
				x57 = ibf5c35ea65c5f29a(l, lid0, t467, x0, t561, x8.as_mut_ptr() as *const u8, 0u32, x49);
				let t562 = splat64(x1 as usize as u64);
				let t563 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t467, x0, t562, t563, 0u32, x57, &mut x58, &mut x59);
				let t564 = splat64(x1 as usize as u64);
				x60 = if5b8ea083169c527(l, lid0, t467, x0, t564, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t565 = splat64(x1 as usize as u64);
				x61 = ib1a3f23dfb317c2f(l, lid0, t467, x0, t565, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t566 = splat64(x1 as usize as u64);
				x62 = i35a848111d7b979d(l, lid0, t467, x0, t566, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t567 = eq64(x60, x18);
				let t568 = t467 & t567;
				if any(&t568) {
					x63 = x33;
					x64 = idadfd8d37cdb6fff(l, lid0, t568, x0, x1, x4, x33, x9, x10, x57, &mut x34, &mut x63);
					let t569 = cne_r(x64, t90);
					let t570 = t568 & t569;
					{
						res = bsl_r(t570, x64, res);
						live = live & !t570;
					}
					let t571: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t568[r], live[r]), t470[r])));
					if any(&t571) {
						x33 = bsl_r(t571, x63, x33);
						t470 = t470 | t571;
					}
				}
				let t572: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t467[r], live[r]), t470[r])));
				if any(&t572) {
					let t573 = cne_r(x25, t89);
					x65 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t573[r])));
					let t574 = ceq_r(x25, t89);
					let t575 = eq64(x60, x16);
					let t576 = t574 | t575;
					let mut t577 = Z2;
					let t578 = t572 & t576;
					let t579 = t572 & !t576;
					{
						t577 = bsl_r(t578, t90, t577);
					}
					{
						let mut t580 = Z2;
						let t581 = t579 & x65;
						let t582 = t579 & !x65;
						{
							t580 = bsl_r(t581, t132, t580);
						}
						{
							let t583 = clt_r(x49, x25);
							let mut t584 = Z2;
							let t585 = t582 & t583;
							let t586 = t582 & !t583;
							{
								t584 = bsl_r(t585, t148, t584);
							}
							{
								t584 = bsl_r(t586, t146, t584);
							}
							t580 = bsl_r(t582, t584, t580);
						}
						t577 = bsl_r(t579, t580, t577);
					}
					x66 = t577;
					x67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x69 = 0u32;
					let mut t587 = t572;
					loop {
						let t588 = splat(x69);
						let t589 = clt_r(t588, x62);
						t587 = t587 & t589;
						if !any(&t587) { break; }
						let t590 = splat64(x1 as usize as u64);
						let t591 = splat(x69);
						let t592 = x8.as_mut_ptr() as *const u8;
						x71 = i9b13e915ac44866c(l, lid0, t587, x0, t590, t592, 0u32, x57, t591, &mut x70);
						let t593 = ceq_r(x71, t90);
						let t594 = t587 & t593;
						{
							res = bsl_r(t594, t164, res);
							live = live & !t594;
						}
						let t595 = t587 & live;
						if any(&t595) {
							let t596 = ceq_r(x71, t127);
							let t597 = t595 & t596;
							let mut t598: R<2> = t596;
							if any(&t597) {
								let t599: R<2>;
								let t600 = bits(&t597);
								if t600.count_ones() <= 2 {
									let t601 = words2(x4);
									let t602 = words2(x33);
									let t603 = words4(x70);
									let mut t604 = [0u32; 8];
									let mut t605 = t600;
									while t605 != 0 {
										let j = t605.trailing_zeros() as usize;
										t605 &= t605 - 1;
										let t606 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t601[j], t602[j], ((t603[8 + j] as u64) << 32 | t603[j] as u64) as i64);
										t604[j] = t606;
									}
									t599 = regs2(t604);
								} else {
									t599 = i54bcb1da4862f156(l, lid0, t597, x1, x4, x33, x70);
								}
								let t607 = ceq_r(t599, t89);
								t598 = bsl_r(t597, t607, t598);
							}
							let t608 = t595 & t598;
							{
								let t609 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x67 = bsl_r(t608, t609, x67);
							}
							let t610 = splat(6u32);
							let t611 = ceq_r(x71, t610);
							let t612 = t595 & t611;
							{
								let t613 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x68 = bsl_r(t612, t613, x68);
							}
						}
						let t614 = t587 & live;
						let t615 = x69;
						x69 = x69.wrapping_add(1u32);
						t587 = t587 & live;
					}
					let t616: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t572[r], live[r]), t470[r])));
					if any(&t616) {
						let t617 = eq64(x60, x16);
						let mut t618 = Z2;
						let t619 = t616 & t617;
						let t620 = t616 & !t617;
						{
							t618 = bsl_r(t619, t89, t618);
						}
						if any(&t620) {
							let t621: R<2>;
							let t622 = bits(&t620);
							if t622.count_ones() <= 2 {
								let t623 = words4(x61);
								let t624 = words2(x62);
								let mut t625 = [0u32; 8];
								let mut t626 = t622;
								while t626 != 0 {
									let j = t626.trailing_zeros() as usize;
									t626 &= t626 - 1;
									let t627 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t623[8 + j] as u64) << 32 | t623[j] as u64) as i64, t624[j]);
									t625[j] = t627;
								}
								t621 = regs2(t625);
							} else {
								let t628 = splat64(x1 as usize as u64);
								t621 = iec951196566f6949(l, lid0, t620, t628, x61, x62);
							}
							t618 = bsl_r(t620, t621, t618);
						}
						x72 = t618;
						x75 = t90;
						let t629 = eq64(x60, x16);
						let t630 = t616 & t629;
						if any(&t630) {
							x76 = t89;
							x77 = 0u32;
							let mut t631 = t630;
							loop {
								let t632 = ceq_r(x76, t89);
								let t633: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x77 < 6u32 { u32::MAX } else { 0 }), t632[r])));
								t631 = t631 & t633;
								if !any(&t631) { break; }
								let t634: R<4>;
								let t635 = bits(&t631);
								if t635.count_ones() <= 2 {
									let mut t636 = [0u32; 16];
									let mut t637 = t635;
									while t637 != 0 {
										let j = t637.trailing_zeros() as usize;
										t637 &= t637 - 1;
										let t638 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
										let t639: u64 = t638 as u64;
										t636[j] = t639 as u32;
										t636[8 + j] = (t639 >> 32) as u32;
									}
									t634 = regs4(t636);
								} else {
									let t640 = i2d811dd0d40d6ed8(l, lid0, t631, x1, 7u32.wrapping_add(x77));
									t634 = splat64(t640 as u64);
								}
								let t641 = ne64(t634, splat64(0i64 as u64));
								let t642 = t631 & t641;
								let mut t643: R<2> = t641;
								if any(&t642) {
									let t644: R<4>;
									let t645 = bits(&t642);
									if t645.count_ones() <= 2 {
										let mut t646 = [0u32; 16];
										let mut t647 = t645;
										while t647 != 0 {
											let j = t647.trailing_zeros() as usize;
											t647 &= t647 - 1;
											let t648 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
											let t649: u64 = t648 as u64;
											t646[j] = t649 as u32;
											t646[8 + j] = (t649 >> 32) as u32;
										}
										t644 = regs4(t646);
									} else {
										let t650 = i2d811dd0d40d6ed8(l, lid0, t642, x1, 7u32.wrapping_add(x77));
										t644 = splat64(t650 as u64);
									}
									let t651 = eq64(t644, x61);
									t643 = bsl_r(t642, t651, t643);
								}
								let t652 = t631 & t643;
								{
									let t653 = splat(x77);
									x76 = bsl_r(t652, t653, x76);
								}
								let t654 = t631 & live;
								let t655 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t656 = ceq_r(x76, t89);
							let t657 = t630 & t656;
							{
								let t658 = splat(7u32);
								res = bsl_r(t657, t658, res);
								live = live & !t657;
							}
							let t659: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t630[r], live[r]), t470[r])));
							if any(&t659) {
								let t660 = x67 | x68;
								let t661 = t659 & t660;
								{
									let t662 = splat(5u32);
									res = bsl_r(t661, t662, res);
									live = live & !t661;
								}
								let t663: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t659[r], live[r]), t470[r])));
								if any(&t663) {
									let t664 = splat(5u32);
									x73 = bsl_r(t663, t664, x73);
									x74 = bsl_r(t663, x76, x74);
								}
							}
						}
						let t665 = t616 & !t629;
						if any(&t665) {
							let t666 = eq64(x60, x17);
							let t667 = t665 & t666;
							if any(&t667) {
								let t668 = !x65;
								let t669 = t668 & x67;
								let t670 = t667 & t669;
								{
									res = bsl_r(t670, t148, res);
									live = live & !t670;
								}
								let t671: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t667[r], live[r]), t470[r])));
								if any(&t671) {
									let mut t672 = Z2;
									let t673 = t671 & x65;
									let t674 = t671 & !x65;
									{
										t672 = bsl_r(t673, t127, t672);
									}
									{
										t672 = bsl_r(t674, t148, t672);
									}
									x73 = bsl_r(t671, t672, x73);
									let t675 = ceq_r(x72, t89);
									let mut t676 = Z2;
									let t677 = t671 & t675;
									let t678 = t671 & !t675;
									{
										let t679 = splat(255u32);
										t676 = bsl_r(t677, t679, t676);
									}
									{
										t676 = bsl_r(t678, x72, t676);
									}
									x74 = bsl_r(t671, t676, x74);
									x75 = bsl_r(t671, t127, x75);
								}
							}
							let t680 = t665 & !t666;
							if any(&t680) {
								let t681 = !x12;
								let t682 = x68 & t681;
								let t683 = !x28;
								let t684 = t682 & t683;
								let t685 = x67 | t684;
								let t686 = t680 & !t685;
								let mut t687: R<2> = t685;
								if any(&t686) {
									let t688 = !x12;
									let t689 = t686 & t688;
									let mut t690: R<2> = t688;
									if any(&t689) {
										let t691 = eq64(x61, x13);
										let t692 = t689 & !t691;
										let mut t693: R<2> = t691;
										if any(&t692) {
											let t694 = i716b424fdf467c2e(l, lid0, t692, x0, x61);
											t693 = bsl_r(t692, t694, t693);
										}
										t690 = bsl_r(t689, t693, t690);
									}
									t687 = bsl_r(t686, t690, t687);
								}
								x78 = t687;
								let t695 = x78 & x35;
								let t696 = x65 | t695;
								let mut t697 = Z2;
								let t698 = t680 & t696;
								let t699 = t680 & !t696;
								{
									t697 = bsl_r(t698, t127, t697);
								}
								{
									let mut t700 = Z2;
									let t701 = t699 & x78;
									let t702 = t699 & !x78;
									{
										t700 = bsl_r(t701, t132, t700);
									}
									{
										t700 = bsl_r(t702, t146, t700);
									}
									t697 = bsl_r(t699, t700, t697);
								}
								x73 = bsl_r(t680, t697, x73);
								let t703 = ceq_r(x72, t89);
								let mut t704 = Z2;
								let t705 = t680 & t703;
								let t706 = t680 & !t703;
								{
									let t707 = splat(255u32);
									t704 = bsl_r(t705, t707, t704);
								}
								{
									t704 = bsl_r(t706, x72, t704);
								}
								x74 = bsl_r(t680, t704, x74);
							}
						}
						let t708: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t616[r], live[r]), t470[r])));
						if any(&t708) {
							x79 = t89;
							x80 = splat(255u32);
							let t709 = ceq_r(x73, t127);
							let t710 = ceq_r(x73, t132);
							let t711 = t709 | t710;
							let t712 = t708 & t711;
							if any(&t712) {
								let t713 = ceq_r(x72, t89);
								let mut t714 = Z2;
								let t715 = t712 & t713;
								let t716 = t712 & !t713;
								{
									t714 = bsl_r(t715, t89, t714);
								}
								if any(&t716) {
									let t717: R<2>;
									let t718 = bits(&t716);
									if t718.count_ones() <= 2 {
										let t719 = words2(x72);
										let mut t720 = [0u32; 8];
										let mut t721 = t718;
										while t721 != 0 {
											let j = t721.trailing_zeros() as usize;
											t721 &= t721 - 1;
											let t722 = icf4397005e52595b(l, lid0, splat(u32::MAX), t719[j]);
											t720[j] = t722;
										}
										t717 = regs2(t720);
									} else {
										t717 = i85d1fdb37ae7eb81(l, lid0, t716, x72);
									}
									t714 = bsl_r(t716, t717, t714);
								}
								x81 = t714;
								x82 = t89;
								let t723 = cne_r(x81, t89);
								let t724 = t712 & t723;
								if any(&t724) {
									let t725 = splat64(x1 as usize as u64);
									let t726 = x8.as_mut_ptr() as *const u8;
									let t727 = i9b13e915ac44866c(l, lid0, t724, x0, t725, t726, 0u32, x57, x81, &mut x83);
									let t728 = ceq_r(t727, t127);
									let t729 = t724 & t728;
									if any(&t729) {
										let t730: R<2>;
										let t731 = bits(&t729);
										if t731.count_ones() <= 2 {
											let t732 = words2(x4);
											let t733 = words2(x33);
											let t734 = words4(x83);
											let mut t735 = [0u32; 8];
											let mut t736 = t731;
											while t736 != 0 {
												let j = t736.trailing_zeros() as usize;
												t736 &= t736 - 1;
												let t737 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t732[j], t733[j], ((t734[8 + j] as u64) << 32 | t734[j] as u64) as i64);
												t735[j] = t737;
											}
											t730 = regs2(t735);
										} else {
											t730 = i54bcb1da4862f156(l, lid0, t729, x1, x4, x33, x83);
										}
										x84 = t730;
										let t738 = cne_r(x84, t89);
										let t739 = t729 & t738;
										if any(&t739) {
											let t740 = x84 + t127;
											let t741 = t148 * t740;
											let t742 = x4 + t741;
											let t743 = ix_on(t739, t742);
											x85 = ld_u32(x1 as *const u8, t743, 1);
											let t744: R<2>;
											let t745 = bits(&t739);
											if t745.count_ones() <= 2 {
												let t746 = words2(x85);
												let mut t747 = [0u32; 8];
												let mut t748 = t745;
												while t748 != 0 {
													let j = t748.trailing_zeros() as usize;
													t748 &= t748 - 1;
													let t749 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t746[j]);
													t747[j] = t749;
												}
												t744 = regs2(t747);
											} else {
												t744 = i08a8dcbf66ebc119(l, lid0, t739, x85);
											}
											let t750 = splat(6u32);
											let t751 = clt_r(t744, t750);
											let t752 = t739 & t751;
											let mut t753: R<2> = t751;
											if any(&t752) {
												let t754: R<2>;
												let t755 = bits(&t752);
												if t755.count_ones() <= 2 {
													let t756 = words2(x85);
													let mut t757 = [0u32; 8];
													let mut t758 = t755;
													while t758 != 0 {
														let j = t758.trailing_zeros() as usize;
														t758 &= t758 - 1;
														let t759 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t756[j]);
														t757[j] = t759;
													}
													t754 = regs2(t757);
												} else {
													t754 = i573ef13bf854d876(l, lid0, t752, x85);
												}
												let t760: R<2>;
												let t761 = bits(&t752);
												if t761.count_ones() <= 2 {
													let t762 = words2(x85);
													let mut t763 = [0u32; 8];
													let mut t764 = t761;
													while t764 != 0 {
														let j = t764.trailing_zeros() as usize;
														t764 &= t764 - 1;
														let t765 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t762[j]);
														t763[j] = t765;
													}
													t760 = regs2(t763);
												} else {
													t760 = i08a8dcbf66ebc119(l, lid0, t752, x85);
												}
												let t766: R<2>;
												let t767 = bits(&t752);
												if t767.count_ones() <= 2 {
													let t768 = words2(t760);
													let mut t769 = [0u32; 8];
													let mut t770 = t767;
													while t770 != 0 {
														let j = t770.trailing_zeros() as usize;
														t770 &= t770 - 1;
														let t771 = icf4397005e52595b(l, lid0, splat(u32::MAX), t768[j]);
														t769[j] = t771;
													}
													t766 = regs2(t769);
												} else {
													t766 = i85d1fdb37ae7eb81(l, lid0, t752, t760);
												}
												let t772 = ceq_r(t754, t766);
												t753 = bsl_r(t752, t772, t753);
											}
											let t773 = t739 & t753;
											{
												x82 = bsl_r(t773, x85, x82);
											}
										}
									}
								}
								let t774 = cne_r(x82, t89);
								let t775 = t712 & t774;
								{
									let t776: R<2>;
									let t777 = bits(&t775);
									if t777.count_ones() <= 2 {
										let t778 = words2(x82);
										let mut t779 = [0u32; 8];
										let mut t780 = t777;
										while t780 != 0 {
											let j = t780.trailing_zeros() as usize;
											t780 &= t780 - 1;
											let t781 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t778[j]);
											t779[j] = t781;
										}
										t776 = regs2(t779);
									} else {
										t776 = ia483ae27748a776f(l, lid0, t775, x82);
									}
									x80 = bsl_r(t775, t776, x80);
								}
								let t782 = t712 & !t774;
								{
									let t783 = splat(6u32);
									let t784 = ceq_r(x72, t783);
									let t785 = x12 & t784;
									let t786 = !t785;
									let t787 = t786 | x65;
									let t788 = t782 & t787;
									{
										x79 = bsl_r(t788, x34, x79);
										x80 = bsl_r(t788, x34, x80);
										let t789 = x34;
										x34 = x34 - t788;
									}
								}
							}
							let t790 = splat64(x1 as usize as u64);
							x86 = ia0f9e7cde2b8dff1(l, lid0, t708, x0, t790, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t791 = ceq_r(x86, t89);
							let mut t792 = Z2;
							let t793 = t708 & t791;
							let t794 = t708 & !t791;
							{
								t792 = bsl_r(t793, t90, t792);
							}
							if any(&t794) {
								let t795: R<2>;
								let t796 = bits(&t794);
								if t796.count_ones() <= 2 {
									let t797 = words2(x86);
									let mut t798 = [0u32; 8];
									let mut t799 = t796;
									while t799 != 0 {
										let j = t799.trailing_zeros() as usize;
										t799 &= t799 - 1;
										let t800 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t797[j], 12u32);
										t798[j] = t800;
									}
									t795 = regs2(t798);
								} else {
									let t801 = splat64(x1 as usize as u64);
									t795 = i1d6107b802806e0e(l, lid0, t794, t801, x86, 12u32);
								}
								t792 = bsl_r(t794, t795, t792);
							}
							x87 = t792;
							let t802 = splat64(x1 as usize as u64);
							x88 = i9eb263c1bc3cbb2b(l, lid0, t708, x0, t802, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t803 = t148 * x33;
							let t804 = x4 + t803;
							let t805 = words2(t804);
							stj_u32(t708, x73, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
							let t806: R<2> = lo(x61);
							let t807 = x33 + t127;
							let t808 = t148 * t807;
							let t809 = x4 + t808;
							let t810 = words2(t809);
							stj_u32(t708, t806, |j| (x1 as *mut u8).add(t810[j] as usize * 1));
							let t811 = x33 + t132;
							let t812 = t148 * t811;
							let t813 = x4 + t812;
							let t814 = words2(t813);
							stj_u32(t708, x62, |j| (x1 as *mut u8).add(t814[j] as usize * 1));
							let t815: R<2> = lo(x58);
							let t816 = x33 + t148;
							let t817 = t148 * t816;
							let t818 = x4 + t817;
							let t819 = words2(t818);
							stj_u32(t708, t815, |j| (x1 as *mut u8).add(t819[j] as usize * 1));
							let t820: R<2> = lo(x59);
							let t821 = splat(5u32);
							let t822 = x33 + t821;
							let t823 = t148 * t822;
							let t824 = x4 + t823;
							let t825 = words2(t824);
							stj_u32(t708, t820, |j| (x1 as *mut u8).add(t825[j] as usize * 1));
							let t826 = splat(6u32);
							let t827 = x33 + t826;
							let t828 = t148 * t827;
							let t829 = x4 + t828;
							let t830 = words2(t829);
							stj_u32(t708, x79, |j| (x1 as *mut u8).add(t830[j] as usize * 1));
							x89 = t90;
							x90 = 0u32;
							let mut t831 = t708;
							loop {
								let t832 = splat(x90);
								let t833 = clt_r(t832, x62);
								t831 = t831 & t833;
								if !any(&t831) { break; }
								let t834 = splat64(x1 as usize as u64);
								let t835 = splat(x90);
								let t836 = x8.as_mut_ptr() as *const u8;
								x92 = i9b13e915ac44866c(l, lid0, t831, x0, t834, t836, 0u32, x57, t835, &mut x91);
								x93 = t90;
								let t837 = x33 + t164;
								let t838 = splat(4u32.wrapping_mul(x90));
								x94 = t837 + t838;
								let t839 = t148 * x94;
								let t840 = x4 + t839;
								let t841 = words2(t840);
								stj_u32(t831, t90, |j| (x1 as *mut u8).add(t841[j] as usize * 1));
								let t842 = ceq_r(x92, t127);
								let t843 = t831 & t842;
								if any(&t843) {
									let t844: R<2>;
									let t845 = bits(&t843);
									if t845.count_ones() <= 2 {
										let t846 = words2(x4);
										let t847 = words2(x94);
										let t848 = words4(x91);
										let mut t849 = [0u32; 8];
										let mut t850 = t845;
										while t850 != 0 {
											let j = t850.trailing_zeros() as usize;
											t850 &= t850 - 1;
											let t851 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t846[j], t847[j], ((t848[8 + j] as u64) << 32 | t848[j] as u64) as i64);
											t849[j] = t851;
										}
										t844 = regs2(t849);
									} else {
										t844 = i54bcb1da4862f156(l, lid0, t843, x1, x4, x94, x91);
									}
									x95 = t844;
									let t852 = cne_r(x95, t89);
									let t853 = cge_r(x95, x33);
									let t854 = t852 & t853;
									let t855 = t843 & t854;
									if any(&t855) {
										x92 = bsl_r(t855, t146, x92);
										let t856 = x95 + t127;
										let t857 = t148 * t856;
										let t858 = x4 + t857;
										let t859 = ix_on(t855, t858);
										let t860 = ld_u32(x1 as *const u8, t859, 1);
										x93 = bsl_r(t855, t860, x93);
									}
									let t861 = t843 & !t854;
									if any(&t861) {
										let t862 = cne_r(x95, t89);
										let t863 = t861 & t862;
										if any(&t863) {
											x92 = bsl_r(t863, t132, x92);
											let t864 = x95 + t127;
											let t865 = t148 * t864;
											let t866 = x4 + t865;
											let t867 = ix_on(t863, t866);
											let t868 = ld_u32(x1 as *const u8, t867, 1);
											x93 = bsl_r(t863, t868, x93);
										}
										let t869 = t861 & !t862;
										{
											let t870 = cne_r(x72, t89);
											let t871 = x12 & t870;
											let t872 = splat(if x90 == 0u32 { u32::MAX } else { 0 });
											let t873 = t871 & t872;
											let t874 = t869 & t873;
											{
												let t875: R<2>;
												let t876 = bits(&t874);
												if t876.count_ones() <= 2 {
													let mut t877 = [0u32; 8];
													let mut t878 = t876;
													while t878 != 0 {
														let j = t878.trailing_zeros() as usize;
														t878 &= t878 - 1;
														let t879 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t877[j] = t879;
													}
													t875 = regs2(t877);
												} else {
													let t880 = i1810c14a5cd977f1(l, lid0, t874, 255u32, 255u32, 0u32);
													t875 = splat(t880);
												}
												x93 = bsl_r(t874, t875, x93);
											}
											let t881 = t869 & !t873;
											{
												let t882 = ceq_r(x72, t89);
												let t883 = t882 & x20;
												let t884 = eq64(x91, x19);
												let t885 = t883 & t884;
												let t886 = t881 & t885;
												{
													x92 = bsl_r(t886, t132, x92);
													let t887: R<2>;
													let t888 = bits(&t886);
													if t888.count_ones() <= 2 {
														let mut t889 = [0u32; 8];
														let mut t890 = t888;
														while t890 != 0 {
															let j = t890.trailing_zeros() as usize;
															t890 &= t890 - 1;
															let t891 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t889[j] = t891;
														}
														t887 = regs2(t889);
													} else {
														let t892 = i1810c14a5cd977f1(l, lid0, t886, 255u32, 255u32, 0u32);
														t887 = splat(t892);
													}
													x93 = bsl_r(t886, t887, x93);
												}
												let t893 = t881 & !t885;
												{
													let t894 = ceq_r(x72, t89);
													let mut t895 = Z2;
													let t896 = t893 & t894;
													let t897 = t893 & !t894;
													{
														let t898 = splat(254u32);
														t895 = bsl_r(t896, t898, t895);
													}
													{
														t895 = bsl_r(t897, x72, t895);
													}
													let t899: R<2>;
													let t900 = bits(&t893);
													if t900.count_ones() <= 2 {
														let t901 = words2(x80);
														let t902 = words2(t895);
														let mut t903 = [0u32; 8];
														let mut t904 = t900;
														while t904 != 0 {
															let j = t904.trailing_zeros() as usize;
															t904 &= t904 - 1;
															let t905 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t901[j], t902[j], x90);
															t903[j] = t905;
														}
														t899 = regs2(t903);
													} else {
														t899 = ice59b9c68fba87dd(l, lid0, t893, x80, t895, x90);
													}
													x93 = bsl_r(t893, t899, x93);
												}
											}
										}
									}
								}
								let t906 = ceq_r(x92, t132);
								let t907 = ceq_r(x92, t148);
								let t908 = t906 | t907;
								let t909 = ceq_r(x92, t821);
								let t910 = t908 | t909;
								let t911 = t831 & t910;
								{
									let t912 = splat(1u32.wrapping_shl(x90 as u32));
									let t913 = x89 | t912;
									x89 = bsl_r(t911, t913, x89);
								}
								let t914 = t148 * x94;
								let t915 = x4 + t914;
								let t916 = words2(t915);
								stj_u32(t831, x92, |j| (x1 as *mut u8).add(t916[j] as usize * 1));
								let t917 = x94 + t127;
								let t918 = t148 * t917;
								let t919 = x4 + t918;
								let t920 = words2(t919);
								stj_u32(t831, x93, |j| (x1 as *mut u8).add(t920[j] as usize * 1));
								let t921: R<2> = lo(x91);
								let t922 = x94 + t132;
								let t923 = t148 * t922;
								let t924 = x4 + t923;
								let t925 = words2(t924);
								stj_u32(t831, t921, |j| (x1 as *mut u8).add(t925[j] as usize * 1));
								let t926 = shr64(x91, 32u64 as u32);
								let t927: R<2> = lo(t926);
								let t928 = x94 + t146;
								let t929 = t148 * t928;
								let t930 = x4 + t929;
								let t931 = words2(t930);
								stj_u32(t831, t927, |j| (x1 as *mut u8).add(t931[j] as usize * 1));
								let t932 = t831 & live;
								let t933 = x90;
								x90 = x90.wrapping_add(1u32);
							}
							let t934: R<2> = R(core::array::from_fn(|r| vshlq_u32(t127[r], vreinterpretq_s32_u32(vandq_u32(x87[r], vdupq_n_u32(31))))));
							x96 = t934 - t127;
							let t935: R<2> = R(core::array::from_fn(|r| vshlq_u32(x66[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t936 = x74 | t935;
							let t937: R<2> = R(core::array::from_fn(|r| vshlq_u32(x75[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t938 = t936 | t937;
							let t939 = x89 & x96;
							let t940 = ceq_r(t939, x96);
							let t941 = ceq_r(x66, t132);
							let t942 = t940 | t941;
							let t943 = x88 & t942;
							let mut t944 = Z2;
							let t945 = t708 & t943;
							let t946 = t708 & !t943;
							{
								let t947 = splat(536870912u32);
								t944 = bsl_r(t945, t947, t944);
							}
							{
								t944 = bsl_r(t946, t90, t944);
							}
							let t948 = t938 | t944;
							let t949 = x33 + t146;
							let t950 = t148 * t949;
							let t951 = x4 + t950;
							let t952 = words2(t951);
							stj_u32(t708, t948, |j| (x1 as *mut u8).add(t952[j] as usize * 1));
							let t953 = splat(7u32);
							let t954 = x33 + t953;
							let t955 = t148 * t954;
							let t956 = x4 + t955;
							let t957 = words2(t956);
							stj_u32(t708, x89, |j| (x1 as *mut u8).add(t957[j] as usize * 1));
							let t958 = t148 * x62;
							let t959 = t164 + t958;
							let t960 = x33 + t959;
							x33 = bsl_r(t708, t960, x33);
							let t961 = ne64(x60, x16);
							let t962 = t708 & t961;
							{
								let t963 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x35 = bsl_r(t962, t963, x35);
							}
						}
					}
				}
				let t964 = t467 & live;
				let t965 = x48;
				x48 = x48.wrapping_add(1u32);
				t467 = t467 & live;
			}
			if any(&live) {
				let t966 = live & x28;
				if any(&t966) {
					let t967 = t148 * x33;
					let t968 = x4 + t967;
					let t969 = words2(t968);
					stj_u32(t966, t164, |j| (x1 as *mut u8).add(t969[j] as usize * 1));
					let t970: R<2> = lo(x13);
					let t971 = x33 + t127;
					let t972 = t148 * t971;
					let t973 = x4 + t972;
					let t974 = words2(t973);
					stj_u32(t966, t970, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
					let t975 = x33 + t132;
					let t976 = t148 * t975;
					let t977 = x4 + t976;
					let t978 = words2(t977);
					stj_u32(t966, t90, |j| (x1 as *mut u8).add(t978[j] as usize * 1));
					let t979 = x33 + t146;
					let t980 = t148 * t979;
					let t981 = x4 + t980;
					let t982 = splat(255u32);
					let t983 = words2(t981);
					stj_u32(t966, t982, |j| (x1 as *mut u8).add(t983[j] as usize * 1));
					let t984 = x33 + t148;
					let t985 = t148 * t984;
					let t986 = x4 + t985;
					let t987 = words2(t986);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t987[j] as usize * 1));
					let t988 = splat(5u32);
					let t989 = x33 + t988;
					let t990 = t148 * t989;
					let t991 = x4 + t990;
					let t992 = words2(t991);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t992[j] as usize * 1));
					let t993 = splat(6u32);
					let t994 = x33 + t993;
					let t995 = t148 * t994;
					let t996 = x4 + t995;
					let t997 = words2(t996);
					stj_u32(t966, t89, |j| (x1 as *mut u8).add(t997[j] as usize * 1));
					let t998 = splat(7u32);
					let t999 = x33 + t998;
					let t1000 = t148 * t999;
					let t1001 = x4 + t1000;
					let t1002 = words2(t1001);
					stj_u32(t966, t90, |j| (x1 as *mut u8).add(t1002[j] as usize * 1));
					let t1003 = x4 + t210;
					let t1004 = words2(t1003);
					stj_u32(t966, x34, |j| (x1 as *mut u8).add(t1004[j] as usize * 1));
					res = bsl_r(t966, t90, res);
					live = live & !t966;
				}
				if any(&live) {
					let t1005 = t148 * x33;
					let t1006 = x4 + t1005;
					let t1007 = splat(6u32);
					let t1008 = words2(t1006);
					stj_u32(live, t1007, |j| (x1 as *mut u8).add(t1008[j] as usize * 1));
					let t1009: R<2> = lo(x13);
					let t1010 = x33 + t127;
					let t1011 = t148 * t1010;
					let t1012 = x4 + t1011;
					let t1013 = words2(t1012);
					stj_u32(live, t1009, |j| (x1 as *mut u8).add(t1013[j] as usize * 1));
					let t1014 = x33 + t132;
					let t1015 = t148 * t1014;
					let t1016 = x4 + t1015;
					let t1017 = words2(t1016);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t1017[j] as usize * 1));
					let t1018 = splat(255u32);
					let t1019 = t1018 | x15;
					let t1020 = x33 + t146;
					let t1021 = t148 * t1020;
					let t1022 = x4 + t1021;
					let t1023 = words2(t1022);
					stj_u32(live, t1019, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
					let t1024 = x33 + t148;
					let t1025 = t148 * t1024;
					let t1026 = x4 + t1025;
					let t1027 = words2(t1026);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1027[j] as usize * 1));
					let t1028 = splat(5u32);
					let t1029 = x33 + t1028;
					let t1030 = t148 * t1029;
					let t1031 = x4 + t1030;
					let t1032 = words2(t1031);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1032[j] as usize * 1));
					let t1033 = x33 + t1007;
					let t1034 = t148 * t1033;
					let t1035 = x4 + t1034;
					let t1036 = words2(t1035);
					stj_u32(live, t89, |j| (x1 as *mut u8).add(t1036[j] as usize * 1));
					x97 = bsl_r(live, t90, x97);
					x98 = 0u32;
					let mut t1037 = live;
					loop {
						let t1038 = splat(x98);
						let t1039 = clt_r(t1038, x14);
						t1037 = t1037 & t1039;
						if !any(&t1037) { break; }
						let t1040 = x8.as_mut_ptr() as *const u8;
						x100 = ib5bfc82c45654d49(l, lid0, t1037, x0, x1, t1040, 0u32, x98, &mut x99);
						x101 = t90;
						let t1041 = x33 + t164;
						let t1042 = splat(4u32.wrapping_mul(x98));
						x102 = t1041 + t1042;
						let t1043 = ceq_r(x100, t127);
						let t1044 = t1037 & t1043;
						if any(&t1044) {
							let t1045: R<2>;
							let t1046 = bits(&t1044);
							if t1046.count_ones() <= 2 {
								let t1047 = words2(x4);
								let t1048 = words2(x33);
								let t1049 = words4(x99);
								let mut t1050 = [0u32; 8];
								let mut t1051 = t1046;
								while t1051 != 0 {
									let j = t1051.trailing_zeros() as usize;
									t1051 &= t1051 - 1;
									let t1052 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t1047[j], t1048[j], ((t1049[8 + j] as u64) << 32 | t1049[j] as u64) as i64);
									t1050[j] = t1052;
								}
								t1045 = regs2(t1050);
							} else {
								t1045 = i54bcb1da4862f156(l, lid0, t1044, x1, x4, x33, x99);
							}
							x103 = t1045;
							let t1053 = ceq_r(x103, t89);
							let t1054 = eq64(x99, x19);
							let t1055 = x20 & t1054;
							let t1056 = !t1055;
							let t1057 = t1053 & t1056;
							let t1058 = t1044 & t1057;
							{
								res = bsl_r(t1058, t1007, res);
								live = live & !t1058;
							}
							let t1059 = t1044 & live;
							if any(&t1059) {
								x100 = bsl_r(t1059, t132, x100);
								let t1060 = cne_r(x103, t89);
								let mut t1061 = Z2;
								let t1062 = t1059 & t1060;
								let t1063 = t1059 & !t1060;
								if any(&t1062) {
									let t1064 = x103 + t127;
									let t1065 = t148 * t1064;
									let t1066 = x4 + t1065;
									let t1067 = ix_on(t1062, t1066);
									let t1068 = ld_u32(x1 as *const u8, t1067, 1);
									t1061 = bsl_r(t1062, t1068, t1061);
								}
								if any(&t1063) {
									let t1069: R<2>;
									let t1070 = bits(&t1063);
									if t1070.count_ones() <= 2 {
										let mut t1071 = [0u32; 8];
										let mut t1072 = t1070;
										while t1072 != 0 {
											let j = t1072.trailing_zeros() as usize;
											t1072 &= t1072 - 1;
											let t1073 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
											t1071[j] = t1073;
										}
										t1069 = regs2(t1071);
									} else {
										let t1074 = i1810c14a5cd977f1(l, lid0, t1063, 255u32, 255u32, 0u32);
										t1069 = splat(t1074);
									}
									t1061 = bsl_r(t1063, t1069, t1061);
								}
								x101 = bsl_r(t1059, t1061, x101);
							}
						}
						let t1075 = t1037 & !t1043;
						if any(&t1075) {
							let t1076 = ceq_r(x100, t1007);
							let t1077 = t1075 & t1076;
							{
								res = bsl_r(t1077, t1007, res);
								live = live & !t1077;
							}
							let t1078 = t1075 & !t1076;
							if any(&t1078) {
								let t1079 = ceq_r(x100, t90);
								let t1080 = t1078 & t1079;
								{
									res = bsl_r(t1080, t164, res);
									live = live & !t1080;
								}
							}
						}
						let t1081 = t1037 & live;
						if any(&t1081) {
							let t1082 = splat(1u32.wrapping_shl(x98 as u32));
							let t1083 = x97 | t1082;
							x97 = bsl_r(t1081, t1083, x97);
							let t1084 = t148 * x102;
							let t1085 = x4 + t1084;
							let t1086 = words2(t1085);
							stj_u32(t1081, x100, |j| (x1 as *mut u8).add(t1086[j] as usize * 1));
							let t1087 = x102 + t127;
							let t1088 = t148 * t1087;
							let t1089 = x4 + t1088;
							let t1090 = words2(t1089);
							stj_u32(t1081, x101, |j| (x1 as *mut u8).add(t1090[j] as usize * 1));
							let t1091: R<2> = lo(x99);
							let t1092 = x102 + t132;
							let t1093 = t148 * t1092;
							let t1094 = x4 + t1093;
							let t1095 = words2(t1094);
							stj_u32(t1081, t1091, |j| (x1 as *mut u8).add(t1095[j] as usize * 1));
							let t1096 = shr64(x99, 32u64 as u32);
							let t1097: R<2> = lo(t1096);
							let t1098 = x102 + t146;
							let t1099 = t148 * t1098;
							let t1100 = x4 + t1099;
							let t1101 = words2(t1100);
							stj_u32(t1081, t1097, |j| (x1 as *mut u8).add(t1101[j] as usize * 1));
						}
						let t1102 = t1037 & live;
						let t1103 = x98;
						x98 = x98.wrapping_add(1u32);
						t1037 = t1037 & live;
					}
					if any(&live) {
						let t1104 = splat(7u32);
						let t1105 = x33 + t1104;
						let t1106 = t148 * t1105;
						let t1107 = x4 + t1106;
						let t1108 = words2(t1107);
						stj_u32(live, x97, |j| (x1 as *mut u8).add(t1108[j] as usize * 1));
						let t1109 = x4 + t210;
						let t1110 = words2(t1109);
						stj_u32(live, x34, |j| (x1 as *mut u8).add(t1110[j] as usize * 1));
						res = bsl_r(live, t90, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wv_xprobe`.
pub(super) unsafe fn if9918bde454d8c68(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> [[u8; 208]; 8] {
	let mut x11 = [[0u8; 208]; 8];
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x10] = [Z2; 4];
	let [mut x7, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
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
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 144);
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
		let t19 = ix_on(t2, t3);
		let t20 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 144);
		let t21: R<2>;
		let t22 = bits(&t2);
		if t22.count_ones() <= 2 {
			let t23 = words4(t20);
			let t24 = words2(x2);
			let mut t25 = [0u32; 8];
			let mut t26 = t22;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = ia512dc333bf3c837(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j], x9);
				t25[j] = t27;
			}
			t21 = regs2(t25);
		} else {
			let t28 = splat(x9);
			t21 = i193d88961943e24a(l, lid0, t2, t20, x2, t28);
		}
		x10 = t21;
		let t29 = splat(4294967295u32);
		let t30 = ceq_r(x10, t29);
		let t31 = t2 & !t30;
		let mut t32: R<2> = t30;
		if any(&t31) {
			let t33: R<2>;
			let t34 = bits(&t31);
			if t34.count_ones() <= 2 {
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t34;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i7c395f9954614df1(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t35[j], x9);
					t36[j] = vgetq_lane_u32::<0>(t38[0]);
				}
				t33 = regs2(t36);
			} else {
				let t39 = splat(x9);
				t33 = i2a6e4b0d30a15954(l, lid0, t31, x0b, x0i, x1, t39);
			}
			let t40 = !t33;
			t32 = bsl_r(t31, t40, t32);
		}
		let t41 = t2 & t32;
		if any(&t41) {
			t18 = t18 | t41;
		}
		let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t18[r])));
		if any(&t42) {
			let t43 = ceq_r(x4, t0);
			let t44 = t42 & t43;
			if any(&t44) {
				x5 = bsl_r(t44, x10, x5);
				let t45 = splat(x9);
				let t46 = i89c8f89873bb2cb4(l, lid0, t44, x0b, x0i, x1, t45);
				x7 = bsl_w(t44, t46, x7);
			}
			let t47 = t42 & !t43;
			if any(&t47) {
				x6 = bsl_r(t47, x10, x6);
				let t48 = splat(x9);
				let t49 = i89c8f89873bb2cb4(l, lid0, t47, x0b, x0i, x1, t48);
				x8 = bsl_w(t47, t49, x8);
			}
			let t50 = x4;
			x4 = x4 - t42;
		}
		let t51 = t2 & live;
		let t52 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t53 = iota(x0i);
	let t54 = ix_on(live, t53);
	let t55 = ld_u64(x0b as *const u8, t54, 144);
	let t56 = i4adc73ec7020fc0b(l, lid0, live, t55, x3);
	let t57 = words2(live);
	for j in 0..8 { if t57[j] != 0 { core::ptr::copy(((t56.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t58 = iota(0u32);
	let t59 = words2(t58);
	stj_u32(live, x4, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t59[j] as usize * 208));
	let t60: R<2> = lo(x6);
	let t61 = shl64(cat_w(t60, Z2), 4u64 as u32);
	let t62: R<2> = lo(x5);
	let t63 = cat_w(t62, Z2) | t61;
	let t64 = words2(t58);
	stj_u64(live, t63, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t64[j] as usize * 208));
	let t65 = words2(t58);
	stj_u64(live, x7, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t65[j] as usize * 208));
	let t66 = words2(t58);
	stj_u64(live, x8, |j| ((x11.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t66[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `ch_fn_f`.
#[inline]
pub(super) unsafe fn if9d3cb6ed03785aa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i23810e1cd5166f70(l, lid0, live, x0, x1, 1u32);
	res = t0 & 255u32;
	return res;
}

/// `wv_tval`.
pub(super) unsafe fn ifa174407eeada987(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<4>, x3: R<2>) -> R<4> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3: R<2> = lo(x3);
	let t4 = t2 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = splat(2u32);
	let t7 = cne_r(t5, t6);
	let t8 = live & t7;
	if any(&t8) {
		let t9 = ix_on(t8, t0);
		let t10 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t9, 144);
		let t11: R<4>;
		let t12 = bits(&t8);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let t14 = words2(x3);
			let mut t15 = [0u32; 16];
			let mut t16 = t12;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9c44fd97a340ad79(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t11 = regs4(t15);
		} else {
			t11 = i4cd05dd80ba711de(l, lid0, t8, t10, x3);
		}
		res = bsl_w(t8, t11, res);
		live = live & !t8;
	}
	if any(&live) {
		let t19 = ix_on(live, t0);
		let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 144);
		let t21 = splat(4u32);
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = t20 + cat_w(t23, Z2);
		x4 = lda_u32(t24, live);
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
		let t26 = splat(255u32);
		let t27 = t25 & t26;
		let t28 = splat(254u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		if any(&t30) {
			let t31 = ix_on(t30, t0);
			let t32 = ld_u64(x0b as *const u8, t31, 144);
			let t33 = ix_on(t30, t0);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 144);
			let t35 = ix_on(t30, t0);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 144);
			let t37 = ix_on(t30, t0);
			let t38 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t37, 144);
			let t39 = ix_on(t30, t0);
			let t40 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t39, 144);
			let t41 = i695492797f80b931(l, lid0, t30, t32, t34, t36, t38, t40, x4);
			res = bsl_w(t30, t41, res);
			live = live & !t30;
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t42, 144);
			let t44 = ix_on(live, t0);
			let t45 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t44, 144);
			let t46 = ix_on(live, t0);
			let t47 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 144);
			let t48: R<4>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = words4(t43);
				let t51 = words4(x1);
				let t52 = words4(x2);
				let t53 = words4(t45);
				let t54 = words2(t47);
				let t55 = words2(x4);
				let mut t56 = [0u32; 16];
				let mut t57 = t49;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i706f02721b4d2a0c(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, ((t52[8 + j] as u64) << 32 | t52[j] as u64) as i64, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j], t55[j]);
					t56[j] = vgetq_lane_u32::<0>(t58[0]);
					t56[8 + j] = vgetq_lane_u32::<0>(t58[2]);
				}
				t48 = regs4(t56);
			} else {
				t48 = i0633540fb888f0f8(l, lid0, live, t43, x1, x2, t45, t47, x4);
			}
			res = bsl_w(live, t48, res);
			live = live & !live;
		}
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ifa46a9c4b99a643c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = ief9a5e5d927dcf60(l, lid0, t0, t3, x3);
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		x4_44 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44) as *const u8, t6, 80);
		let t7 = ix_on(t0, t5);
		x4_48 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48) as *const u8, t7, 80);
		let t8 = ix_on(t0, t5);
		x4_52 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52) as *const u8, t8, 80);
		let t9 = splat(x2);
		let t10 = cge_r(t9, x4_44);
		let t11 = t0 & t10;
		{
			let t12 = splat(x2);
			let t13 = clt_r(t12, x4_48);
			let mut t14 = Z2;
			let t15 = t11 & t13;
			let t16 = t11 & !t13;
			{
				t14 = bsl_r(t15, x3, t14);
			}
			{
				t14 = bsl_r(t16, t1, t14);
			}
			res = bsl_r(t11, t14, res);
			live = live & !t11;
		}
		let t17 = t0 & live;
		if any(&t17) {
			x3 = x4_52;
		}
		let t18 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = bsl_r(live, t19, res);
		live = live & !live;
	}
	res
}

/// `sk_sat_mul`.
pub(super) unsafe fn ifa48334e9f5ddb03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1 = lo(x0) & t0;
	x3 = cat_w(lo(t1), Z2);
	x4 = shr64(x1, 32u64 as u32);
	let t2 = lo(x1) & t0;
	x5 = cat_w(lo(t2), Z2);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5 = t3 & t4;
	let t6 = live & t5;
	{
		let t7 = splat64(18446744073709551615u64);
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11 = live & t10;
		{
			let t12 = splat64(18446744073709551615u64);
			res = bsl_w(t11, t12, res);
			live = live & !t11;
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z4;
			let t16 = live & t14;
			let t17 = live & !t14;
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = bsl_w(t16, t18, t15);
			}
			{
				t15 = bsl_w(t17, x8, t15);
			}
			res = bsl_w(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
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

/// `merge_rowsout_inner`.
pub(super) unsafe fn ifa4bdf53c745c96a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21 = clt_r(t0, t20);
		let t22 = live & t21;
		if any(&t22) {
			i21b1b64f550eb342(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i5b363aa970a6ab60(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29 = t25 + t28;
		let t30 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31 = t29 * t30;
		let t32 = clt_r(t0, t31);
		let t33 = live & t32;
		if any(&t33) {
			let t34 = i4367f4c19bc20b8b(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			iec45a8792d58cf15(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = ie97465fd132fcc5e(l, lid0, live, t36);
		let t38 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = id6a5a87afdb46d2f(l, lid0, live, t38);
		let t40 = t37 * t39;
		let t41 = clt_r(t0, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = i4367f4c19bc20b8b(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i64d6ece3a8b3b436(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				iab6a1fa3f51efe73(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `anti_rows_anti_inner`.
pub(super) unsafe fn ifa525981ead53ca5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	ie9180cc57f7f982b(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `k0_item`.
pub(super) unsafe fn ifa5385bd27e2c9e9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<2>, x4b: *const u8, x4i: u32, x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, arg2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0 = i447ab9bd3e9051b0(l, lid0, live, x9);
	let t1 = i73aee4535311dec9(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3 = t2 * x3;
	let t4 = Z2;
	let t5 = t3 + t4;
	let t6 = splat(4u32);
	let t7 = t6 * t5;
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9 = t8 + t7;
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(live, t11, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t12 = i74741d781bd48d9a(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t13 = words2(live);
	for j in 0..8 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(288)) as *mut u8, 176); } }
	let t14 = splat64(x7 as usize as u64);
	let t15 = ic5c2c3e00dec9560(l, lid0, live, t14, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
	let t16 = iota(x4i);
	let t17 = words2(t16);
	stj_u64(live, t15, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t17[j] as usize * 288));
	let t18 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t19 = words2(t16);
	stj_u64(live, t18, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t19[j] as usize * 288));
	let t20 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t21 = words2(t16);
	stj_u64(live, t20, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t21[j] as usize * 288));
	let t22 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t23 = words2(t16);
	stj_u64(live, t22, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t23[j] as usize * 288));
	let t24 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	let t25 = words2(t16);
	stj_u64(live, t24, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t25[j] as usize * 288));
	let t26 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	let t27 = words2(t16);
	stj_u64(live, t26, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t27[j] as usize * 288));
	let t28 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t29 = words2(t16);
	stj_u64(live, t28, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t29[j] as usize * 288));
	let t30 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t31 = words2(t16);
	stj_u64(live, t30, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t31[j] as usize * 288));
	let t32 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t33 = words2(t16);
	stj_u64(live, t32, |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t33[j] as usize * 288));
	let t34 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	let t35 = words2(t16);
	stj_u64(live, t34, |j| (x4b.wrapping_add(248u64 as usize) as *mut u8).add(t35[j] as usize * 288));
	let t36 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	let t37 = words2(t16);
	stj_u64(live, t36, |j| (x4b.wrapping_add(256u64 as usize) as *mut u8).add(t37[j] as usize * 288));
	let t38 = splat64(x6 as usize as u64);
	let t39 = words2(t16);
	stj_u64(live, t38, |j| (x4b.wrapping_add(264u64 as usize) as *mut u8).add(t39[j] as usize * 288));
	let t40 = splat(x9);
	let t41 = words2(t16);
	stj_u32(live, t40, |j| (x4b.wrapping_add(272u64 as usize) as *mut u8).add(t41[j] as usize * 288));
	let t42 = words2(t16);
	stj_u32(live, x3, |j| (x4b.wrapping_add(276u64 as usize) as *mut u8).add(t42[j] as usize * 288));
	let t43 = words2(t16);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0], |j| (x4b.wrapping_add(280u64 as usize) as *mut u8).add(t43[j] as usize * 288));
	let t44 = i447ab9bd3e9051b0(l, lid0, live, x9);
	let t45 = i73aee4535311dec9(l, lid0, live, x6, x9);
	let t46 = t2 * x3;
	let t47 = splat(1u32);
	let t48 = t46 + t47;
	let t49 = t6 * t48;
	let t50 = splat(t44.wrapping_add(36u32.wrapping_mul(t45)));
	let t51 = t50 + t49;
	let t52 = ix_on(live, t51);
	res = ld_u32(x6 as *const u8, t52, 1);
	return res;
}

/// `fx_checked_here`.
pub(super) unsafe fn ifa5416d775b96cdf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = splat(8u32);
	let t4 = t3 * x1;
	let t5 = splat(5u32);
	let t6 = t4 + t5;
	let t7 = splat(4u32);
	let t8 = t7 * t6;
	let t9 = splat(480u32);
	let t10 = t9 + t8;
	let t11: R<2> = lo(t10);
	let t12 = t2 + cat_w(t11, Z2);
	x2 = lda_u32(t12, live);
	let t13 = ix_on(live, t0);
	let t14 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t13, 144);
	let t15 = ceq_r(t14, t7);
	let t16 = ix_on(live, t0);
	let t17 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t16, 144);
	let t18 = splat(1u32);
	let t19 = ceq_r(t17, t18);
	let t20 = t15 & t19;
	let t21 = live & t20;
	if any(&t21) {
		let t22 = ceq_r(x2, t18);
		let t23 = ix_on(t21, t0);
		let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 144);
		let t25 = t3 * x1;
		let t26 = t25 + t7;
		let t27 = t7 * t26;
		let t28 = t9 + t27;
		let t29: R<2> = lo(t28);
		let t30 = t24 + cat_w(t29, Z2);
		let t31 = lda_u32(t30, t21);
		let t32 = ix_on(t21, t0);
		let t33 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t32, 144);
		let t34 = ceq_r(t31, t33);
		let t35 = t22 & t34;
		res = bsl_r(t21, t35, res);
		live = live & !t21;
	}
	if any(&live) {
		let t36 = ix_on(live, t0);
		let t37 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t36, 144);
		let t38 = ceq_r(t37, t7);
		let t39 = live & t38;
		{
			let t40 = splat(3u32);
			let t41 = ceq_r(x2, t40);
			res = bsl_r(t39, t41, res);
			live = live & !t39;
		}
		if any(&live) {
			let t42 = ix_on(live, t0);
			let t43 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t42, 144);
			let t44 = ceq_r(t43, t5);
			let t45 = live & t44;
			{
				let t46 = ceq_r(x2, t3);
				res = bsl_r(t45, t46, res);
				live = live & !t45;
			}
			if any(&live) {
				let t47 = Z2;
				let t48 = ceq_r(x2, t47);
				res = bsl_r(live, t48, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `st_grouped`.
pub(super) unsafe fn ifa672fa33a2f1002(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 234881024u32).wrapping_shr(25u32 as u32);
	let t0 = if0a5a4c89b79c623(l, lid0, live, x0, x1);
	let mut t1: bool = t0 == 6u32;
	if t1 {
		let mut t2: bool = x2 == 1u32;
		if !t2 {
			t2 = x2 == 2u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `src_written`.
pub(super) unsafe fn ifa83f7d732412d41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `state_live`.
pub(super) unsafe fn ifb4fe82a4a368ba3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i46e8369a64d201c9(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ie526d3dee86cc62b(l, lid0, arg0);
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
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn ifba2ebb051417312(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9b8a89e6882b2313(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	return res;
}

/// `ch_ctx_var`.
pub(super) unsafe fn ifba3bb829c85bc00(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	x3 = i1d6107b802806e0e(l, lid0, live, x0, x1, 16u32);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words2(x2);
				let mut x2_j: u32 = t3[j];
				let t4 = words2(x3);
				let mut x3_j: u32 = t4[j];
				let mut x4_j: u32 = x4;
				loop {
					if !(x4_j < x2_j) { break; }
					x3_j = x3_j & x3_j.wrapping_sub(1u32);
					let t5 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t6 = words2(x3);
				t6[j] = x3_j as u32;
				x3 = regs2(t6);
			}
			break;
		}
		let t7 = splat(x4);
		let t8 = clt_r(t7, x2);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9 = splat(1u32);
		let t10 = x3 - t9;
		let t11 = x3 & t10;
		x3 = bsl_r(t0, t11, x3);
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t14 = i51df17bd0d2b48f5(l, lid0, live, x3);
	res = i7210498683b14960(l, lid0, live, x0, x1, t14);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

