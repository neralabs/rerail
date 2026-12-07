//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn iae585ef9911037ca(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = [[0u8; 56]; 8];
	let mut x26: u32 = 0;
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
	let mut x101: u32 = 0;
	let mut x111: u32 = 0;
	let mut x116: u32 = 0;
	let mut x120: u32 = 0;
	let mut x123: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x20, mut x21, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x40, mut x41, mut x42, mut x43, mut x44, mut x46, mut x49, mut x50, mut x54, mut x56, mut x57, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x84, mut x85, mut x86, mut x87, mut x88, mut x89, mut x92, mut x93, mut x94, mut x95, mut x96, mut x97, mut x98, mut x99, mut x100, mut x102, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x112, mut x114, mut x115, mut x117, mut x119, mut x121, mut x122, mut x125, mut x126, mut x127, mut x128] = [Z2; 81];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x19, mut x22, mut x23, mut x36, mut x39, mut x47, mut x58, mut x59, mut x60, mut x61, mut x70, mut x83, mut x91, mut x103, mut x113, mut x118, mut x124] = [Z4; 23];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = ie0c7dd437ebb547e(l, lid0, live, x0, x1, x2, x3, t5);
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
				let t18 = iea7a3be27995f2e8(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t15);
		} else {
			t13 = i0d007db5b5c06e69(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = i67d6709163d48ef0(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i6e0debd6b5b2d715(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = ia358edac5ae052d9(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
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
		x21 = i7dbdae0436ccd8e1(l, lid0, live, x0, x9, x10, 1i32 != 0, t47, t47);
		let mut t48 = live;
		loop {
			let t49 = splat(4294967295u32);
			let t50 = cne_r(x21, t49);
			let t51 = t50 & x12;
			let t52 = !x20;
			let t53 = t51 & t52;
			t48 = t48 & t53;
			if !any(&t48) { break; }
			let mut t54 = Z2;
			let t55 = splat64(a0 as usize as u64);
			let t56 = splat(a1);
			let t57 = splat(4u32);
			x22 = ib22974c45b223b2c(l, lid0, t48, t55, t56, x21, t57);
			let t58 = ix_on(t48, t0);
			let t59 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t58, 56);
			let t60 = ix_on(t48, t0);
			let t61 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t60, 56);
			let t62 = splat64(x1 as usize as u64);
			let t63 = icf626096bdf400eb(l, lid0, t48, x0, t62, t59, t61, x21);
			let t64 = !t63;
			let t65 = eq64(x22, x16);
			let t66 = t64 | t65;
			let t67 = eq64(x22, x18);
			let t68 = t66 | t67;
			let t69 = t48 & !t68;
			let mut t70: R<2> = t68;
			if any(&t69) {
				let t71 = splat64(x1 as usize as u64);
				let t72 = i0384e824da11eec9(l, lid0, t69, x0, t71, x21);
				t70 = bsl_r(t69, t72, t70);
			}
			let t73 = t48 & t70;
			if any(&t73) {
				t54 = t54 | t73;
			}
			let t74: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t48[r], live[r]), t54[r])));
			if any(&t74) {
				let t75 = splat(5u32);
				let t76 = ib22974c45b223b2c(l, lid0, t74, t55, t56, x21, t75);
				let t77 = i13051206617fb895(l, lid0, t74, x0, x21);
				let t78 = i01879d3765351561(l, lid0, t74, x0, x21);
				let t79 = icfb3d2082cf714c9(l, lid0, t74, x0, x9, x10, t77, t78);
				let t80: R<2>;
				let t81 = bits(&t74);
				if t81.count_ones() <= 2 {
					let t82 = words4(t76);
					let t83 = words2(t79);
					let mut t84 = [0u32; 8];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64, t83[j]);
						t84[j] = t86;
					}
					t80 = regs2(t84);
				} else {
					let t87 = splat64(x1 as usize as u64);
					t80 = iec951196566f6949(l, lid0, t74, t87, t76, t79);
				}
				let t88 = ceq_r(t80, t49);
				let t89 = t74 & t88;
				if any(&t89) {
					t54 = t54 | t89;
				}
				let t90: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t54[r])));
				if any(&t90) {
					let t91 = splat64(x1 as usize as u64);
					let t92 = Z2;
					let t93 = ic98e7ffd3d19992c(l, lid0, t90, x0, t91, x9, x10, x21, t92, &mut x23);
					let t94 = splat(1u32);
					let t95 = ceq_r(t93, t94);
					let t96 = t90 & t95;
					{
						x19 = bsl_w(t96, x23, x19);
						let t97 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x20 = bsl_r(t96, t97, x20);
					}
				}
			}
			let t98 = t48 & live;
			let t99 = i13051206617fb895(l, lid0, t98, x0, x21);
			let t100 = i01879d3765351561(l, lid0, t98, x0, x21);
			let t101 = i7dbdae0436ccd8e1(l, lid0, t98, x0, x9, x10, 0i32 != 0, t99, t100);
			x21 = bsl_r(t98, t101, x21);
		}
		let t102 = splat(4294967295u32);
		x24 = t102;
		let t103 = Z2;
		x25 = t103;
		x26 = 0u32;
		let mut t104 = live;
		loop {
			let t105 = splat(x26);
			let t106 = clt_r(t105, x11);
			t104 = t104 & t106;
			if !any(&t104) { break; }
			let t107 = splat64(x1 as usize as u64);
			let t108 = splat(x26);
			let t109 = ib2ca9a300acb7bc1(l, lid0, t104, x0, t107, x8.as_mut_ptr() as *const u8, 0u32, t108);
			let t110 = splat64(x1 as usize as u64);
			let t111 = if5b8ea083169c527(l, lid0, t104, x0, t110, x8.as_mut_ptr() as *const u8, 0u32, t109);
			let t112: R<2>;
			let t113 = bits(&t104);
			if t113.count_ones() <= 2 {
				let t114 = words4(t111);
				let mut t115 = [0u32; 8];
				let mut t116 = t113;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t112 = regs2(t115);
			} else {
				let t118 = splat64(x1 as usize as u64);
				t112 = i8b09ae887d7f6382(l, lid0, t104, t118, t111);
			}
			let t119 = !t112;
			let t120 = t104 & t119;
			if any(&t120) {
				let t121 = x25;
				x25 = x25 - t120;
				let t122 = ix_on(t120, t0);
				let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t122, 56);
				let t124 = cgt_r(t123, t103);
				let t125 = ix_on(t120, t0);
				let t126 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t125, 56);
				let t127 = ceq_r(x25, t126);
				let t128 = t124 & t127;
				let t129 = ix_on(t120, t0);
				let t130 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t129, 56);
				let t131 = ceq_r(t130, t103);
				let t132 = t128 & t131;
				let t133 = t120 & t132;
				{
					let t134 = splat(x26);
					x24 = bsl_r(t133, t134, x24);
				}
			}
			let t135 = t104 & live;
			let t136 = x26;
			x26 = x26.wrapping_add(1u32);
		}
		let t137 = ix_on(live, t0);
		let t138 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t137, 56);
		let t139 = ceq_r(t138, t103);
		let t140 = !x12;
		let t141 = t139 & t140;
		let t142 = ix_on(live, t0);
		let t143 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t142, 56);
		let t144 = splat(1u32);
		let t145 = x25 + t144;
		let t146 = ceq_r(t143, t145);
		x27 = t141 & t146;
		let t147 = ix_on(live, t0);
		let t148 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t147, 56);
		let t149 = splat(2u32);
		let t150 = ceq_r(t148, t149);
		let mut t151 = Z2;
		let t152 = live & t150;
		let t153 = live & !t150;
		if any(&t152) {
			let t154 = ix_on(t152, t0);
			let t155 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t154, 56);
			let t156: R<2>;
			let t157 = bits(&t152);
			if t157.count_ones() <= 2 {
				let t158 = words2(t155);
				let mut t159 = [0u32; 8];
				let mut t160 = t157;
				while t160 != 0 {
					let j = t160.trailing_zeros() as usize;
					t160 &= t160 - 1;
					let t161 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t158[j], 4u32);
					t159[j] = t161;
				}
				t156 = regs2(t159);
			} else {
				let t162 = splat64(x1 as usize as u64);
				t156 = i1d6107b802806e0e(l, lid0, t152, t162, t155, 4u32);
			}
			t151 = bsl_r(t152, t156, t151);
		}
		{
			t151 = bsl_r(t153, t103, t151);
		}
		x28 = t151;
		let t163 = splat(3u32);
		let t164 = ceq_r(x28, t163);
		let t165 = splat(4u32);
		let t166 = ceq_r(x28, t165);
		let t167 = t164 | t166;
		let t168 = !x12;
		let t169 = t167 & t168;
		let t170 = ix_on(live, t0);
		let t171 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t170, 56);
		let t172 = x25 + t144;
		let t173 = ceq_r(t171, t172);
		x29 = t169 & t173;
		x30 = x27 | x29;
		let t174: R<2> = lo(x9);
		let t175 = x4 + t103;
		let t176 = words2(t175);
		stj_u32(live, t174, |j| (x1 as *mut u8).add(t176[j] as usize * 1));
		let t177: R<2> = lo(x10);
		let t178 = x4 + t165;
		let t179 = words2(t178);
		stj_u32(live, t177, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
		let t180: R<2> = lo(x13);
		let t181 = splat(8u32);
		let t182 = x4 + t181;
		let t183 = words2(t182);
		stj_u32(live, t180, |j| (x1 as *mut u8).add(t183[j] as usize * 1));
		let t184 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t185 = splat(12u32);
		let t186 = x4 + t185;
		let t187 = words2(t186);
		stj_u32(live, t184, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
		let t188 = splat(16u32);
		let t189 = x4 + t188;
		let t190 = words2(t189);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
		let mut t191 = Z2;
		let t192 = live & x12;
		let t193 = live & !x12;
		{
			t191 = bsl_r(t192, t103, t191);
		}
		{
			let mut t194 = Z2;
			let t195 = t193 & x27;
			let t196 = t193 & !x27;
			{
				t194 = bsl_r(t195, t149, t194);
			}
			{
				t194 = bsl_r(t196, t144, t194);
			}
			t191 = bsl_r(t193, t194, t191);
		}
		x31 = t191;
		let t197 = ix_on(live, t0);
		let t198 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t197, 56);
		let t199 = ceq_r(t198, t144);
		let t200 = live & t199;
		{
			let mut t201 = Z2;
			let t202 = t200 & x12;
			let t203 = t200 & !x12;
			{
				let t204 = splat(5u32);
				t201 = bsl_r(t202, t204, t201);
			}
			{
				t201 = bsl_r(t203, t163, t201);
			}
			x31 = bsl_r(t200, t201, x31);
		}
		let t205 = ix_on(live, t0);
		let t206 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t205, 56);
		let t207 = ceq_r(t206, t149);
		let t208 = live & t207;
		{
			let mut t209 = Z2;
			let t210 = t208 & x12;
			let t211 = t208 & !x12;
			{
				let t212 = splat(6u32);
				t209 = bsl_r(t210, t212, t209);
			}
			{
				let mut t213 = Z2;
				let t214 = t211 & x29;
				let t215 = t211 & !x29;
				{
					let t216 = splat(7u32);
					t213 = bsl_r(t214, t216, t213);
				}
				{
					t213 = bsl_r(t215, t165, t213);
				}
				t209 = bsl_r(t211, t213, t209);
			}
			x31 = bsl_r(t208, t209, x31);
		}
		let t217 = ix_on(live, t0);
		let t218 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t217, 56);
		let t219 = ceq_r(t218, t144);
		let t220 = live & t219;
		{
			let mut t221 = Z2;
			let t222 = t220 & x12;
			let t223 = t220 & !x12;
			{
				let t224 = splat(10u32);
				t221 = bsl_r(t222, t224, t221);
			}
			{
				t221 = bsl_r(t223, t181, t221);
			}
			x31 = bsl_r(t220, t221, x31);
		}
		let t225 = ix_on(live, t0);
		let t226 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t225, 56);
		let t227 = ceq_r(t226, t149);
		let t228 = live & t227;
		{
			let mut t229 = Z2;
			let t230 = t228 & x12;
			let t231 = t228 & !x12;
			{
				let t232 = splat(11u32);
				t229 = bsl_r(t230, t232, t229);
			}
			{
				let t233 = splat(9u32);
				t229 = bsl_r(t231, t233, t229);
			}
			x31 = bsl_r(t228, t229, x31);
		}
		let t234 = ix_on(live, t0);
		let t235 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t234, 56);
		x32 = ceq_r(t235, t149);
		let t236 = splat(20u32);
		let t237 = x4 + t236;
		let t238 = words2(t237);
		stj_u32(live, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
		let t239 = x30 | x32;
		let mut t240 = Z2;
		let t241 = live & t239;
		let t242 = live & !t239;
		{
			t240 = bsl_r(t241, t144, t240);
		}
		{
			t240 = bsl_r(t242, t103, t240);
		}
		let t243 = x11 + t240;
		let t244 = splat(24u32);
		let t245 = x4 + t244;
		let t246 = words2(t245);
		stj_u32(live, t243, |j| (x1 as *mut u8).add(t246[j] as usize * 1));
		let t247 = splat(28u32);
		let t248 = x4 + t247;
		let t249 = words2(t248);
		stj_u32(live, t103, |j| (x1 as *mut u8).add(t249[j] as usize * 1));
		let t250 = splat(32u32);
		let t251 = x4 + t250;
		let t252 = words2(t251);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t252[j] as usize * 1));
		let t253 = splat(36u32);
		let t254 = x4 + t253;
		let t255 = words2(t254);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t255[j] as usize * 1));
		let t256 = splat(40u32);
		let t257 = x4 + t256;
		let t258 = words2(t257);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t258[j] as usize * 1));
		let t259 = splat(44u32);
		let t260 = x4 + t259;
		let t261 = words2(t260);
		stj_u32(live, t103, |j| (x1 as *mut u8).add(t261[j] as usize * 1));
		x33 = t185;
		x34 = t103;
		x35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x36 = splat64(0u64);
		let t262 = live & x27;
		if any(&t262) {
			let t263 = t165 * x33;
			let t264 = x4 + t263;
			let t265 = splat(7u32);
			let t266 = words2(t264);
			stj_u32(t262, t265, |j| (x1 as *mut u8).add(t266[j] as usize * 1));
			let t267: R<2> = lo(x13);
			let t268 = x33 + t144;
			let t269 = t165 * t268;
			let t270 = x4 + t269;
			let t271 = words2(t270);
			stj_u32(t262, t267, |j| (x1 as *mut u8).add(t271[j] as usize * 1));
			let t272 = x33 + t149;
			let t273 = t165 * t272;
			let t274 = x4 + t273;
			let t275 = words2(t274);
			stj_u32(t262, x14, |j| (x1 as *mut u8).add(t275[j] as usize * 1));
			let t276 = x33 + t163;
			let t277 = t165 * t276;
			let t278 = x4 + t277;
			let t279 = splat(511u32);
			let t280 = words2(t278);
			stj_u32(t262, t279, |j| (x1 as *mut u8).add(t280[j] as usize * 1));
			let t281 = x33 + t165;
			let t282 = t165 * t281;
			let t283 = x4 + t282;
			let t284 = words2(t283);
			stj_u32(t262, t102, |j| (x1 as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(5u32);
			let t286 = x33 + t285;
			let t287 = t165 * t286;
			let t288 = x4 + t287;
			let t289 = words2(t288);
			stj_u32(t262, t102, |j| (x1 as *mut u8).add(t289[j] as usize * 1));
			let t290 = splat(6u32);
			let t291 = x33 + t290;
			let t292 = t165 * t291;
			let t293 = x4 + t292;
			let t294 = words2(t293);
			stj_u32(t262, t103, |j| (x1 as *mut u8).add(t294[j] as usize * 1));
			x37 = t103;
			x38 = 0u32;
			let mut t295 = t262;
			loop {
				let t296 = splat(x38);
				let t297 = clt_r(t296, x14);
				t295 = t295 & t297;
				if !any(&t295) { break; }
				let t298 = x8.as_mut_ptr() as *const u8;
				x40 = i815ed8bd4a89c690(l, lid0, t295, x0, x1, t298, 0u32, x38, &mut x39);
				x41 = t103;
				let t299 = x33 + t181;
				let t300 = splat(4u32.wrapping_mul(x38));
				x42 = t299 + t300;
				let t301 = t165 * x42;
				let t302 = x4 + t301;
				let t303 = words2(t302);
				stj_u32(t295, t103, |j| (x1 as *mut u8).add(t303[j] as usize * 1));
				let t304 = ceq_r(x40, t144);
				let t305 = t295 & t304;
				if any(&t305) {
					let t306: R<2>;
					let t307 = bits(&t305);
					if t307.count_ones() <= 2 {
						let t308 = words2(x4);
						let t309 = words2(x42);
						let t310 = words4(x39);
						let mut t311 = [0u32; 8];
						let mut t312 = t307;
						while t312 != 0 {
							let j = t312.trailing_zeros() as usize;
							t312 &= t312 - 1;
							let t313 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t308[j], t309[j], ((t310[8 + j] as u64) << 32 | t310[j] as u64) as i64);
							t311[j] = t313;
						}
						t306 = regs2(t311);
					} else {
						t306 = i54bcb1da4862f156(l, lid0, t305, x1, x4, x42, x39);
					}
					x43 = t306;
					let t314 = cne_r(x43, t102);
					let t315 = t305 & t314;
					if any(&t315) {
						x40 = bsl_r(t315, t163, x40);
						let t316 = x43 + t144;
						let t317 = t165 * t316;
						let t318 = x4 + t317;
						let t319 = ix_on(t315, t318);
						let t320 = ld_u32(x1 as *const u8, t319, 1);
						x41 = bsl_r(t315, t320, x41);
					}
					let t321 = t305 & !t314;
					{
						let t322: R<2>;
						let t323 = bits(&t321);
						if t323.count_ones() <= 2 {
							let mut t324 = [0u32; 8];
							let mut t325 = t323;
							while t325 != 0 {
								let j = t325.trailing_zeros() as usize;
								t325 &= t325 - 1;
								let t326 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x38);
								t324[j] = t326;
							}
							t322 = regs2(t324);
						} else {
							let t327 = i1810c14a5cd977f1(l, lid0, t321, 0u32, 254u32, x38);
							t322 = splat(t327);
						}
						x41 = bsl_r(t321, t322, x41);
					}
				}
				let t328 = t295 & !t304;
				if any(&t328) {
					let t329 = ceq_r(x40, t290);
					let t330 = t328 & t329;
					{
						res = bsl_r(t330, t290, res);
						live = live & !t330;
					}
					let t331 = t328 & !t329;
					if any(&t331) {
						let t332 = ceq_r(x40, t103);
						let t333 = t331 & t332;
						{
							res = bsl_r(t333, t181, res);
							live = live & !t333;
						}
					}
				}
				let t334 = t295 & live;
				if any(&t334) {
					let t335 = ceq_r(x40, t165);
					let t336 = ceq_r(x40, t285);
					let t337 = t335 | t336;
					let t338 = t334 & t337;
					{
						let t339 = splat(1u32.wrapping_shl(x38 as u32));
						let t340 = x37 | t339;
						x37 = bsl_r(t338, t340, x37);
					}
					let t341 = t165 * x42;
					let t342 = x4 + t341;
					let t343 = words2(t342);
					stj_u32(t334, x40, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344 = x42 + t144;
					let t345 = t165 * t344;
					let t346 = x4 + t345;
					let t347 = words2(t346);
					stj_u32(t334, x41, |j| (x1 as *mut u8).add(t347[j] as usize * 1));
					let t348: R<2> = lo(x39);
					let t349 = x42 + t149;
					let t350 = t165 * t349;
					let t351 = x4 + t350;
					let t352 = words2(t351);
					stj_u32(t334, t348, |j| (x1 as *mut u8).add(t352[j] as usize * 1));
					let t353 = shr64(x39, 32u64 as u32);
					let t354: R<2> = lo(t353);
					let t355 = x42 + t163;
					let t356 = t165 * t355;
					let t357 = x4 + t356;
					let t358 = words2(t357);
					stj_u32(t334, t354, |j| (x1 as *mut u8).add(t358[j] as usize * 1));
				}
				let t359 = t295 & live;
				let t360 = x38;
				x38 = x38.wrapping_add(1u32);
				t295 = t295 & live;
			}
			let t361 = t262 & live;
			if any(&t361) {
				let t362 = x33 + t265;
				let t363 = t165 * t362;
				let t364 = x4 + t363;
				let t365 = words2(t364);
				stj_u32(t361, x37, |j| (x1 as *mut u8).add(t365[j] as usize * 1));
				let t366 = t165 * x14;
				let t367 = t181 + t366;
				let t368 = x33 + t367;
				x33 = bsl_r(t361, t368, x33);
				x34 = bsl_r(t361, t144, x34);
				let t369 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = bsl_r(t361, t369, x35);
			}
		}
		if any(&live) {
			let t370 = live & x29;
			if any(&t370) {
				let t371 = ix_on(t370, t0);
				let t372 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t371, 56);
				let t373: R<2>;
				let t374 = bits(&t370);
				if t374.count_ones() <= 2 {
					let t375 = words2(t372);
					let mut t376 = [0u32; 8];
					let mut t377 = t374;
					while t377 != 0 {
						let j = t377.trailing_zeros() as usize;
						t377 &= t377 - 1;
						let t378 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t375[j], 12u32);
						t376[j] = t378;
					}
					t373 = regs2(t376);
				} else {
					let t379 = splat64(x1 as usize as u64);
					t373 = i1d6107b802806e0e(l, lid0, t370, t379, t372, 12u32);
				}
				x44 = t373;
				let t380 = t165 * x33;
				let t381 = x4 + t380;
				let t382 = splat(7u32);
				let t383 = words2(t381);
				stj_u32(t370, t382, |j| (x1 as *mut u8).add(t383[j] as usize * 1));
				let t384 = ix_on(t370, t0);
				let t385 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t384, 56);
				let t386: R<2>;
				let t387 = bits(&t370);
				if t387.count_ones() <= 2 {
					let t388 = words2(t385);
					let mut t389 = [0u32; 8];
					let mut t390 = t387;
					while t390 != 0 {
						let j = t390.trailing_zeros() as usize;
						t390 &= t390 - 1;
						let t391 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t388[j], 8u32);
						t389[j] = t391;
					}
					t386 = regs2(t389);
				} else {
					let t392 = splat64(x1 as usize as u64);
					t386 = i1d6107b802806e0e(l, lid0, t370, t392, t385, 8u32);
				}
				let t393: R<2>;
				let t394 = bits(&t370);
				if t394.count_ones() <= 2 {
					let t395 = words2(x2);
					let t396 = words2(t386);
					let mut t397 = [0u32; 8];
					let mut t398 = t394;
					while t398 != 0 {
						let j = t398.trailing_zeros() as usize;
						t398 &= t398 - 1;
						let t399 = i71750972badcb608(l, lid0, splat(u32::MAX), t395[j], t396[j], 0u32);
						t397[j] = t399;
					}
					t393 = regs2(t397);
				} else {
					t393 = i2e54f17b03247c05(l, lid0, t370, x2, t386, t103);
				}
				let t400 = x33 + t144;
				let t401 = t165 * t400;
				let t402 = x4 + t401;
				let t403 = words2(t402);
				stj_u32(t370, t393, |j| (x1 as *mut u8).add(t403[j] as usize * 1));
				let t404 = x44 + t144;
				let t405 = x33 + t149;
				let t406 = t165 * t405;
				let t407 = x4 + t406;
				let t408 = words2(t407);
				stj_u32(t370, t404, |j| (x1 as *mut u8).add(t408[j] as usize * 1));
				let t409 = x33 + t163;
				let t410 = t165 * t409;
				let t411 = x4 + t410;
				let t412 = splat(511u32);
				let t413 = words2(t411);
				stj_u32(t370, t412, |j| (x1 as *mut u8).add(t413[j] as usize * 1));
				let t414 = ix_on(t370, t0);
				let t415 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t414, 56);
				let t416: R<2>;
				let t417 = bits(&t370);
				if t417.count_ones() <= 2 {
					let t418 = words2(t415);
					let mut t419 = [0u32; 8];
					let mut t420 = t417;
					while t420 != 0 {
						let j = t420.trailing_zeros() as usize;
						t420 &= t420 - 1;
						let t421 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t418[j], 0u32);
						t419[j] = t421;
					}
					t416 = regs2(t419);
				} else {
					let t422 = splat64(x1 as usize as u64);
					t416 = i1d6107b802806e0e(l, lid0, t370, t422, t415, 0u32);
				}
				let t423 = x33 + t165;
				let t424 = t165 * t423;
				let t425 = x4 + t424;
				let t426 = words2(t425);
				stj_u32(t370, t416, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
				let t427 = splat(5u32);
				let t428 = x33 + t427;
				let t429 = t165 * t428;
				let t430 = x4 + t429;
				let t431 = splat(4294967293u32);
				let t432 = words2(t430);
				stj_u32(t370, t431, |j| (x1 as *mut u8).add(t432[j] as usize * 1));
				let t433 = splat(6u32);
				let t434 = x33 + t433;
				let t435 = t165 * t434;
				let t436 = x4 + t435;
				let t437 = words2(t436);
				stj_u32(t370, t103, |j| (x1 as *mut u8).add(t437[j] as usize * 1));
				let t438 = x33 + t382;
				let t439 = t165 * t438;
				let t440 = x4 + t439;
				let t441 = words2(t440);
				stj_u32(t370, t103, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
				x45 = 0u32;
				let mut t442 = t370;
				loop {
					let t443 = splat(x45);
					let t444 = cle_r(t443, x44);
					t442 = t442 & t444;
					if !any(&t442) { break; }
					let t445 = x33 + t181;
					let t446 = splat(4u32.wrapping_mul(x45));
					x46 = t445 + t446;
					let t447 = splat(x45);
					let t448 = clt_r(t447, x44);
					let mut t449 = Z4;
					let t450 = t442 & t448;
					let t451 = t442 & !t448;
					if any(&t450) {
						let t452 = ix_on(t450, t0);
						let t453 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t452, 56);
						let t454: R<4>;
						let t455 = bits(&t450);
						if t455.count_ones() <= 2 {
							let t456 = words2(t453);
							let mut t457 = [0u32; 16];
							let mut t458 = t455;
							while t458 != 0 {
								let j = t458.trailing_zeros() as usize;
								t458 &= t458 - 1;
								let t459 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t456[j], x45);
								let t460: u64 = t459 as u64;
								t457[j] = t460 as u32;
								t457[8 + j] = (t460 >> 32) as u32;
							}
							t454 = regs4(t457);
						} else {
							let t461 = splat64(x1 as usize as u64);
							let t462 = splat(x45);
							t454 = i90b7003a1c06ba65(l, lid0, t450, t461, t453, t462);
						}
						t449 = bsl_w(t450, t454, t449);
					}
					{
						t449 = bsl_w(t451, t47, t449);
					}
					x47 = t449;
					let t463 = splat(x45);
					let t464 = clt_r(t463, x44);
					let mut t465 = Z2;
					let t466 = t442 & t464;
					let t467 = t442 & !t464;
					{
						t465 = bsl_r(t466, t144, t465);
					}
					{
						t465 = bsl_r(t467, t433, t465);
					}
					let t468 = t165 * x46;
					let t469 = x4 + t468;
					let t470 = words2(t469);
					stj_u32(t442, t465, |j| (x1 as *mut u8).add(t470[j] as usize * 1));
					let t471 = splat(x45);
					let t472 = clt_r(t471, x44);
					let mut t473 = Z2;
					let t474 = t442 & t472;
					let t475 = t442 & !t472;
					if any(&t474) {
						let t476: R<2>;
						let t477 = bits(&t474);
						if t477.count_ones() <= 2 {
							let mut t478 = [0u32; 8];
							let mut t479 = t477;
							while t479 != 0 {
								let j = t479.trailing_zeros() as usize;
								t479 &= t479 - 1;
								let t480 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x45);
								t478[j] = t480;
							}
							t476 = regs2(t478);
						} else {
							let t481 = i1810c14a5cd977f1(l, lid0, t474, 0u32, 254u32, x45);
							t476 = splat(t481);
						}
						t473 = bsl_r(t474, t476, t473);
					}
					{
						t473 = bsl_r(t475, t103, t473);
					}
					let t482 = x46 + t144;
					let t483 = t165 * t482;
					let t484 = x4 + t483;
					let t485 = words2(t484);
					stj_u32(t442, t473, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
					let t486: R<2> = lo(x47);
					let t487 = x46 + t149;
					let t488 = t165 * t487;
					let t489 = x4 + t488;
					let t490 = words2(t489);
					stj_u32(t442, t486, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
					let t491 = shr64(x47, 32u64 as u32);
					let t492: R<2> = lo(t491);
					let t493 = x46 + t163;
					let t494 = t165 * t493;
					let t495 = x4 + t494;
					let t496 = words2(t495);
					stj_u32(t442, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
					let t497 = t442 & live;
					let t498 = x45;
					x45 = x45.wrapping_add(1u32);
				}
				let t499 = x44 + t144;
				let t500 = t165 * t499;
				let t501 = t181 + t500;
				let t502 = x33 + t501;
				x33 = bsl_r(t370, t502, x33);
				x34 = bsl_r(t370, t144, x34);
				let t503 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = bsl_r(t370, t503, x35);
			}
			x48 = 0u32;
			let mut t504 = live;
			loop {
				let t505 = splat(x48);
				let t506 = clt_r(t505, x11);
				t504 = t504 & t506;
				if !any(&t504) { break; }
				let mut t507 = Z2;
				x49 = t102;
				let t508 = cne_r(x24, t102);
				let t509: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t508[r])));
				let t510 = t504 & t509;
				{
					x49 = bsl_r(t510, x24, x49);
				}
				let t511 = t504 & !t509;
				if any(&t511) {
					let t512 = cne_r(x24, t102);
					let t513: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x48 > 0u32 { u32::MAX } else { 0 }), t512[r])));
					x50 = t513 | x30;
					x51 = 0u32;
					let mut t514 = t511;
					loop {
						let t515 = splat(x51);
						let t516 = clt_r(t515, x11);
						let t517 = ceq_r(x49, t102);
						let t518 = t516 & t517;
						let t519 = t518 & x50;
						t514 = t514 & t519;
						if !any(&t514) { break; }
						let t520 = shr64(x36, (x51 as u64) as u32);
						let t521 = lo(t520) & t144;
						let t522 = eq64(cat_w(t521, Z2), splat64(0u64));
						let t523 = t514 & t522;
						let mut t524: R<2> = t522;
						if any(&t523) {
							let t525 = id5c7f030bae4139b(l, lid0, t523, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x33, x51, x12, x27, x13);
							t524 = bsl_r(t523, t525, t524);
						}
						let t526 = t514 & t524;
						{
							let t527 = splat(x51);
							x49 = bsl_r(t526, t527, x49);
						}
						let t528 = t514 & live;
						let t529 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t530 = ceq_r(x49, t102);
					let t531 = t511 & t530;
					if any(&t531) {
						x52 = 0u32;
						let mut t532 = t531;
						loop {
							let t533 = splat(x52);
							let t534 = clt_r(t533, x11);
							let t535 = ceq_r(x49, t102);
							let t536 = t534 & t535;
							t532 = t532 & t536;
							if !any(&t532) { break; }
							let t537 = shr64(x36, (x52 as u64) as u32);
							let t538 = lo(t537) & t144;
							let t539 = eq64(cat_w(t538, Z2), splat64(0u64));
							let t540 = t532 & t539;
							let mut t541: R<2> = t539;
							if any(&t540) {
								let t542 = splat(x52);
								let t543 = i6aa2484b4b469bf2(l, lid0, t540, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t542, x36, x4, x33);
								let t544 = !t543;
								t541 = bsl_r(t540, t544, t541);
							}
							let t545 = t532 & t541;
							{
								let t546 = splat(x52);
								x49 = bsl_r(t545, t546, x49);
							}
							let t547 = t532 & live;
							let t548 = x52;
							x52 = x52.wrapping_add(1u32);
						}
						x53 = 0u32;
						let mut t549 = t531;
						loop {
							let t550 = bits(&t549);
							if t550.count_ones() <= 2 {
								let mut t551 = t550;
								while t551 != 0 {
									let j = t551.trailing_zeros() as usize;
									t551 &= t551 - 1;
									let t552 = words2(x11);
									let mut x11_j: u32 = t552[j];
									let t553 = words4(x36);
									let mut x36_j: u64 = (t553[8 + j] as u64) << 32 | t553[j] as u64;
									let t554 = words2(x49);
									let mut x49_j: u32 = t554[j];
									let mut x53_j: u32 = x53;
									loop {
										let mut t555: bool = x53_j < x11_j;
										if t555 {
											t555 = x49_j == 4294967295u32;
										}
										if !t555 { break; }
										if (((((x36_j).wrapping_shr((((x53_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x49_j = x53_j;
										}
										let t556 = x53_j;
										x53_j = x53_j.wrapping_add(1u32);
									}
									let mut t557 = words2(x49);
									t557[j] = x49_j as u32;
									x49 = regs2(t557);
								}
								break;
							}
							let t558 = splat(x53);
							let t559 = clt_r(t558, x11);
							let t560 = ceq_r(x49, t102);
							let t561 = t559 & t560;
							t549 = t549 & t561;
							if !any(&t549) { break; }
							let t562 = shr64(x36, (x53 as u64) as u32);
							let t563 = lo(t562) & t144;
							let t564 = eq64(cat_w(t563, Z2), splat64(0u64));
							let t565 = t549 & t564;
							{
								let t566 = splat(x53);
								x49 = bsl_r(t565, t566, x49);
							}
							let t567 = t549 & live;
							let t568 = x53;
							x53 = x53.wrapping_add(1u32);
						}
						let mut t569 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t569 = i11f367b318d5a73a(l, lid0, t531, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x49);
						}
						let t570 = t531 & t569;
						if any(&t570) {
							x54 = t102;
							x55 = 0u32;
							let mut t571 = t570;
							loop {
								let t572 = ceq_r(x54, t102);
								let t573: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x55 < 64u32 { u32::MAX } else { 0 }), t572[r])));
								t571 = t571 & t573;
								if !any(&t571) { break; }
								let t574 = splat(x55);
								let t575 = x6 + t574;
								let t576 = ix_on(t571, t575);
								x56 = ld_u8(x5 as *const u8, t576, 1);
								let t577 = clt_r(x56, x11);
								let t578: R<2> = lo(x56);
								let t579 = shrv64(x36, t578);
								let t580 = lo(t579) & t144;
								let t581 = eq64(cat_w(t580, Z2), splat64(0u64));
								let t582 = t577 & t581;
								let t583 = t571 & t582;
								let mut t584: R<2> = t582;
								if any(&t583) {
									let t585 = i11f367b318d5a73a(l, lid0, t583, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56);
									t584 = bsl_r(t583, t585, t584);
								}
								let t586 = t571 & t584;
								let mut t587: R<2> = t584;
								if any(&t586) {
									let t588 = i6aa2484b4b469bf2(l, lid0, t586, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56, x36, x4, x33);
									let t589 = !t588;
									t587 = bsl_r(t586, t589, t587);
								}
								let t590 = t571 & t587;
								{
									x54 = bsl_r(t590, x56, x54);
								}
								let t591 = t571 & live;
								let t592 = x55;
								x55 = x55.wrapping_add(1u32);
							}
							let t593 = cne_r(x54, t102);
							let t594 = t570 & t593;
							{
								x49 = bsl_r(t594, x54, x49);
							}
						}
					}
				}
				let t595: R<2> = lo(x49);
				let t596 = shlv64(splat64(1u64), t595);
				let t597 = x36 | t596;
				x36 = bsl_w(t504, t597, x36);
				let t598 = splat64(x1 as usize as u64);
				x57 = ib2ca9a300acb7bc1(l, lid0, t504, x0, t598, x8.as_mut_ptr() as *const u8, 0u32, x49);
				let t599 = splat64(x1 as usize as u64);
				let t600 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t504, x0, t599, t600, 0u32, x57, &mut x58, &mut x59);
				let t601 = splat64(x1 as usize as u64);
				x60 = if5b8ea083169c527(l, lid0, t504, x0, t601, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t602 = splat64(x1 as usize as u64);
				x61 = iac9b5d0860f051b8(l, lid0, t504, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t603 = splat64(x1 as usize as u64);
				x62 = i053c765ec208b1a6(l, lid0, t504, x0, t603, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t604 = eq64(x60, x18);
				let t605 = t504 & t604;
				if any(&t605) {
					x63 = x33;
					x64 = idadfd8d37cdb6fff(l, lid0, t605, x0, x1, x4, x33, x9, x10, x57, &mut x34, &mut x63);
					let t606 = cne_r(x64, t103);
					let t607 = t605 & t606;
					{
						res = bsl_r(t607, x64, res);
						live = live & !t607;
					}
					let t608: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t605[r], live[r]), t507[r])));
					if any(&t608) {
						x33 = bsl_r(t608, x63, x33);
						t507 = t507 | t608;
					}
				}
				let t609: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t504[r], live[r]), t507[r])));
				if any(&t609) {
					let t610 = cne_r(x24, t102);
					x65 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t610[r])));
					let t611 = ceq_r(x24, t102);
					let t612 = eq64(x60, x16);
					let t613 = t611 | t612;
					let mut t614 = Z2;
					let t615 = t609 & t613;
					let t616 = t609 & !t613;
					{
						t614 = bsl_r(t615, t103, t614);
					}
					{
						let mut t617 = Z2;
						let t618 = t616 & x65;
						let t619 = t616 & !x65;
						{
							t617 = bsl_r(t618, t149, t617);
						}
						{
							let t620 = clt_r(x49, x24);
							let mut t621 = Z2;
							let t622 = t619 & t620;
							let t623 = t619 & !t620;
							{
								t621 = bsl_r(t622, t165, t621);
							}
							{
								t621 = bsl_r(t623, t163, t621);
							}
							t617 = bsl_r(t619, t621, t617);
						}
						t614 = bsl_r(t616, t617, t614);
					}
					x66 = t614;
					x67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x69 = 0u32;
					let mut t624 = t609;
					loop {
						let t625 = splat(x69);
						let t626 = clt_r(t625, x62);
						t624 = t624 & t626;
						if !any(&t624) { break; }
						let t627 = splat64(x1 as usize as u64);
						let t628 = splat(x69);
						let t629 = x8.as_mut_ptr() as *const u8;
						x71 = ia0d608ccc4a8c636(l, lid0, t624, x0, t627, t629, 0u32, x57, t628, &mut x70);
						let t630 = ceq_r(x71, t103);
						let t631 = t624 & t630;
						{
							res = bsl_r(t631, t181, res);
							live = live & !t631;
						}
						let t632 = t624 & live;
						if any(&t632) {
							let t633 = ceq_r(x71, t144);
							let t634 = t632 & t633;
							let mut t635: R<2> = t633;
							if any(&t634) {
								let t636: R<2>;
								let t637 = bits(&t634);
								if t637.count_ones() <= 2 {
									let t638 = words2(x4);
									let t639 = words2(x33);
									let t640 = words4(x70);
									let mut t641 = [0u32; 8];
									let mut t642 = t637;
									while t642 != 0 {
										let j = t642.trailing_zeros() as usize;
										t642 &= t642 - 1;
										let t643 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t638[j], t639[j], ((t640[8 + j] as u64) << 32 | t640[j] as u64) as i64);
										t641[j] = t643;
									}
									t636 = regs2(t641);
								} else {
									t636 = i54bcb1da4862f156(l, lid0, t634, x1, x4, x33, x70);
								}
								let t644 = ceq_r(t636, t102);
								t635 = bsl_r(t634, t644, t635);
							}
							let t645 = t632 & t635;
							{
								let t646 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x67 = bsl_r(t645, t646, x67);
							}
							let t647 = splat(6u32);
							let t648 = ceq_r(x71, t647);
							let t649 = t632 & t648;
							{
								let t650 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x68 = bsl_r(t649, t650, x68);
							}
						}
						let t651 = t624 & live;
						let t652 = x69;
						x69 = x69.wrapping_add(1u32);
						t624 = t624 & live;
					}
					let t653: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t609[r], live[r]), t507[r])));
					if any(&t653) {
						let t654 = eq64(x60, x16);
						let mut t655 = Z2;
						let t656 = t653 & t654;
						let t657 = t653 & !t654;
						{
							t655 = bsl_r(t656, t102, t655);
						}
						if any(&t657) {
							let t658: R<2>;
							let t659 = bits(&t657);
							if t659.count_ones() <= 2 {
								let t660 = words4(x61);
								let t661 = words2(x62);
								let mut t662 = [0u32; 8];
								let mut t663 = t659;
								while t663 != 0 {
									let j = t663.trailing_zeros() as usize;
									t663 &= t663 - 1;
									let t664 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t660[8 + j] as u64) << 32 | t660[j] as u64) as i64, t661[j]);
									t662[j] = t664;
								}
								t658 = regs2(t662);
							} else {
								let t665 = splat64(x1 as usize as u64);
								t658 = iec951196566f6949(l, lid0, t657, t665, x61, x62);
							}
							t655 = bsl_r(t657, t658, t655);
						}
						x72 = t655;
						x75 = t103;
						let t666 = eq64(x60, x16);
						let t667 = t653 & t666;
						if any(&t667) {
							x76 = t102;
							x77 = 0u32;
							let mut t668 = t667;
							loop {
								let t669 = ceq_r(x76, t102);
								let t670: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x77 < 6u32 { u32::MAX } else { 0 }), t669[r])));
								t668 = t668 & t670;
								if !any(&t668) { break; }
								let t671: R<4>;
								let t672 = bits(&t668);
								if t672.count_ones() <= 2 {
									let mut t673 = [0u32; 16];
									let mut t674 = t672;
									while t674 != 0 {
										let j = t674.trailing_zeros() as usize;
										t674 &= t674 - 1;
										let t675 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
										let t676: u64 = t675 as u64;
										t673[j] = t676 as u32;
										t673[8 + j] = (t676 >> 32) as u32;
									}
									t671 = regs4(t673);
								} else {
									let t677 = i2d811dd0d40d6ed8(l, lid0, t668, x1, 7u32.wrapping_add(x77));
									t671 = splat64(t677 as u64);
								}
								let t678 = ne64(t671, splat64(0i64 as u64));
								let t679 = t668 & t678;
								let mut t680: R<2> = t678;
								if any(&t679) {
									let t681: R<4>;
									let t682 = bits(&t679);
									if t682.count_ones() <= 2 {
										let mut t683 = [0u32; 16];
										let mut t684 = t682;
										while t684 != 0 {
											let j = t684.trailing_zeros() as usize;
											t684 &= t684 - 1;
											let t685 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
											let t686: u64 = t685 as u64;
											t683[j] = t686 as u32;
											t683[8 + j] = (t686 >> 32) as u32;
										}
										t681 = regs4(t683);
									} else {
										let t687 = i2d811dd0d40d6ed8(l, lid0, t679, x1, 7u32.wrapping_add(x77));
										t681 = splat64(t687 as u64);
									}
									let t688 = eq64(t681, x61);
									t680 = bsl_r(t679, t688, t680);
								}
								let t689 = t668 & t680;
								{
									let t690 = splat(x77);
									x76 = bsl_r(t689, t690, x76);
								}
								let t691 = t668 & live;
								let t692 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t693 = ceq_r(x76, t102);
							let t694 = t667 & t693;
							{
								let t695 = splat(7u32);
								res = bsl_r(t694, t695, res);
								live = live & !t694;
							}
							let t696: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t667[r], live[r]), t507[r])));
							if any(&t696) {
								let t697 = x67 | x68;
								let t698 = t696 & t697;
								{
									let t699 = splat(5u32);
									res = bsl_r(t698, t699, res);
									live = live & !t698;
								}
								let t700: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t696[r], live[r]), t507[r])));
								if any(&t700) {
									let t701 = splat(5u32);
									x73 = bsl_r(t700, t701, x73);
									x74 = bsl_r(t700, x76, x74);
								}
							}
						}
						let t702 = t653 & !t666;
						if any(&t702) {
							let t703 = eq64(x60, x17);
							let t704 = t702 & t703;
							if any(&t704) {
								let t705 = !x65;
								let t706 = t705 & x67;
								let t707 = t704 & t706;
								{
									res = bsl_r(t707, t165, res);
									live = live & !t707;
								}
								let t708: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t704[r], live[r]), t507[r])));
								if any(&t708) {
									let mut t709 = Z2;
									let t710 = t708 & x65;
									let t711 = t708 & !x65;
									{
										t709 = bsl_r(t710, t144, t709);
									}
									{
										t709 = bsl_r(t711, t165, t709);
									}
									x73 = bsl_r(t708, t709, x73);
									let t712 = ceq_r(x72, t102);
									let mut t713 = Z2;
									let t714 = t708 & t712;
									let t715 = t708 & !t712;
									{
										let t716 = splat(255u32);
										t713 = bsl_r(t714, t716, t713);
									}
									{
										t713 = bsl_r(t715, x72, t713);
									}
									x74 = bsl_r(t708, t713, x74);
									x75 = bsl_r(t708, t144, x75);
								}
							}
							let t717 = t702 & !t703;
							if any(&t717) {
								let t718 = !x12;
								let t719 = x68 & t718;
								let t720 = !x27;
								let t721 = t719 & t720;
								let t722 = x67 | t721;
								let t723 = t717 & !t722;
								let mut t724: R<2> = t722;
								if any(&t723) {
									let t725 = !x12;
									let t726 = t723 & t725;
									let mut t727: R<2> = t725;
									if any(&t726) {
										let t728 = eq64(x61, x13);
										let t729 = t726 & !t728;
										let mut t730: R<2> = t728;
										if any(&t729) {
											let t731 = i716b424fdf467c2e(l, lid0, t729, x0, x61);
											t730 = bsl_r(t729, t731, t730);
										}
										t727 = bsl_r(t726, t730, t727);
									}
									t724 = bsl_r(t723, t727, t724);
								}
								x78 = t724;
								let t732 = x78 & x35;
								let t733 = x65 | t732;
								let mut t734 = Z2;
								let t735 = t717 & t733;
								let t736 = t717 & !t733;
								{
									t734 = bsl_r(t735, t144, t734);
								}
								{
									let mut t737 = Z2;
									let t738 = t736 & x78;
									let t739 = t736 & !x78;
									{
										t737 = bsl_r(t738, t149, t737);
									}
									{
										t737 = bsl_r(t739, t163, t737);
									}
									t734 = bsl_r(t736, t737, t734);
								}
								x73 = bsl_r(t717, t734, x73);
								let t740 = ceq_r(x72, t102);
								let mut t741 = Z2;
								let t742 = t717 & t740;
								let t743 = t717 & !t740;
								{
									let t744 = splat(255u32);
									t741 = bsl_r(t742, t744, t741);
								}
								{
									t741 = bsl_r(t743, x72, t741);
								}
								x74 = bsl_r(t717, t741, x74);
							}
						}
						let t745: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t653[r], live[r]), t507[r])));
						if any(&t745) {
							x79 = t102;
							x80 = splat(255u32);
							let t746 = ceq_r(x73, t144);
							let t747 = ceq_r(x73, t149);
							let t748 = t746 | t747;
							let t749 = t745 & t748;
							if any(&t749) {
								let t750 = ceq_r(x72, t102);
								let mut t751 = Z2;
								let t752 = t749 & t750;
								let t753 = t749 & !t750;
								{
									t751 = bsl_r(t752, t102, t751);
								}
								if any(&t753) {
									let t754: R<2>;
									let t755 = bits(&t753);
									if t755.count_ones() <= 2 {
										let t756 = words2(x72);
										let mut t757 = [0u32; 8];
										let mut t758 = t755;
										while t758 != 0 {
											let j = t758.trailing_zeros() as usize;
											t758 &= t758 - 1;
											let t759 = icf4397005e52595b(l, lid0, splat(u32::MAX), t756[j]);
											t757[j] = t759;
										}
										t754 = regs2(t757);
									} else {
										t754 = i85d1fdb37ae7eb81(l, lid0, t753, x72);
									}
									t751 = bsl_r(t753, t754, t751);
								}
								x81 = t751;
								x82 = t102;
								let t760 = cne_r(x81, t102);
								let t761 = t749 & t760;
								if any(&t761) {
									let t762 = splat64(x1 as usize as u64);
									let t763 = x8.as_mut_ptr() as *const u8;
									let t764 = ia0d608ccc4a8c636(l, lid0, t761, x0, t762, t763, 0u32, x57, x81, &mut x83);
									let t765 = ceq_r(t764, t144);
									let t766 = t761 & t765;
									if any(&t766) {
										let t767: R<2>;
										let t768 = bits(&t766);
										if t768.count_ones() <= 2 {
											let t769 = words2(x4);
											let t770 = words2(x33);
											let t771 = words4(x83);
											let mut t772 = [0u32; 8];
											let mut t773 = t768;
											while t773 != 0 {
												let j = t773.trailing_zeros() as usize;
												t773 &= t773 - 1;
												let t774 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t769[j], t770[j], ((t771[8 + j] as u64) << 32 | t771[j] as u64) as i64);
												t772[j] = t774;
											}
											t767 = regs2(t772);
										} else {
											t767 = i54bcb1da4862f156(l, lid0, t766, x1, x4, x33, x83);
										}
										x84 = t767;
										let t775 = cne_r(x84, t102);
										let t776 = t766 & t775;
										if any(&t776) {
											let t777 = x84 + t144;
											let t778 = t165 * t777;
											let t779 = x4 + t778;
											let t780 = ix_on(t776, t779);
											x85 = ld_u32(x1 as *const u8, t780, 1);
											let t781: R<2>;
											let t782 = bits(&t776);
											if t782.count_ones() <= 2 {
												let t783 = words2(x85);
												let mut t784 = [0u32; 8];
												let mut t785 = t782;
												while t785 != 0 {
													let j = t785.trailing_zeros() as usize;
													t785 &= t785 - 1;
													let t786 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t783[j]);
													t784[j] = t786;
												}
												t781 = regs2(t784);
											} else {
												t781 = i08a8dcbf66ebc119(l, lid0, t776, x85);
											}
											let t787 = splat(6u32);
											let t788 = clt_r(t781, t787);
											let t789 = t776 & t788;
											let mut t790: R<2> = t788;
											if any(&t789) {
												let t791: R<2>;
												let t792 = bits(&t789);
												if t792.count_ones() <= 2 {
													let t793 = words2(x85);
													let mut t794 = [0u32; 8];
													let mut t795 = t792;
													while t795 != 0 {
														let j = t795.trailing_zeros() as usize;
														t795 &= t795 - 1;
														let t796 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t793[j]);
														t794[j] = t796;
													}
													t791 = regs2(t794);
												} else {
													t791 = i573ef13bf854d876(l, lid0, t789, x85);
												}
												let t797: R<2>;
												let t798 = bits(&t789);
												if t798.count_ones() <= 2 {
													let t799 = words2(x85);
													let mut t800 = [0u32; 8];
													let mut t801 = t798;
													while t801 != 0 {
														let j = t801.trailing_zeros() as usize;
														t801 &= t801 - 1;
														let t802 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t799[j]);
														t800[j] = t802;
													}
													t797 = regs2(t800);
												} else {
													t797 = i08a8dcbf66ebc119(l, lid0, t789, x85);
												}
												let t803: R<2>;
												let t804 = bits(&t789);
												if t804.count_ones() <= 2 {
													let t805 = words2(t797);
													let mut t806 = [0u32; 8];
													let mut t807 = t804;
													while t807 != 0 {
														let j = t807.trailing_zeros() as usize;
														t807 &= t807 - 1;
														let t808 = icf4397005e52595b(l, lid0, splat(u32::MAX), t805[j]);
														t806[j] = t808;
													}
													t803 = regs2(t806);
												} else {
													t803 = i85d1fdb37ae7eb81(l, lid0, t789, t797);
												}
												let t809 = ceq_r(t791, t803);
												t790 = bsl_r(t789, t809, t790);
											}
											let t810 = t776 & t790;
											{
												x82 = bsl_r(t810, x85, x82);
											}
										}
									}
								}
								let t811 = cne_r(x82, t102);
								let t812 = t749 & t811;
								{
									let t813: R<2>;
									let t814 = bits(&t812);
									if t814.count_ones() <= 2 {
										let t815 = words2(x82);
										let mut t816 = [0u32; 8];
										let mut t817 = t814;
										while t817 != 0 {
											let j = t817.trailing_zeros() as usize;
											t817 &= t817 - 1;
											let t818 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t815[j]);
											t816[j] = t818;
										}
										t813 = regs2(t816);
									} else {
										t813 = ia483ae27748a776f(l, lid0, t812, x82);
									}
									x80 = bsl_r(t812, t813, x80);
								}
								let t819 = t749 & !t811;
								{
									let t820 = splat(6u32);
									let t821 = ceq_r(x72, t820);
									let t822 = x12 & t821;
									let t823 = !t822;
									let t824 = t823 | x65;
									let t825 = t819 & t824;
									{
										x79 = bsl_r(t825, x34, x79);
										x80 = bsl_r(t825, x34, x80);
										let t826 = x34;
										x34 = x34 - t825;
									}
								}
							}
							let t827 = splat64(x1 as usize as u64);
							x86 = i354a9262a04b9cdc(l, lid0, t745, x0, t827, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t828 = ceq_r(x86, t102);
							let mut t829 = Z2;
							let t830 = t745 & t828;
							let t831 = t745 & !t828;
							{
								t829 = bsl_r(t830, t103, t829);
							}
							if any(&t831) {
								let t832: R<2>;
								let t833 = bits(&t831);
								if t833.count_ones() <= 2 {
									let t834 = words2(x86);
									let mut t835 = [0u32; 8];
									let mut t836 = t833;
									while t836 != 0 {
										let j = t836.trailing_zeros() as usize;
										t836 &= t836 - 1;
										let t837 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t834[j], 12u32);
										t835[j] = t837;
									}
									t832 = regs2(t835);
								} else {
									let t838 = splat64(x1 as usize as u64);
									t832 = i1d6107b802806e0e(l, lid0, t831, t838, x86, 12u32);
								}
								t829 = bsl_r(t831, t832, t829);
							}
							x87 = t829;
							let t839 = splat64(x1 as usize as u64);
							x88 = ic1ddbe7b4d42fa42(l, lid0, t745, x0, t839, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t840 = t165 * x33;
							let t841 = x4 + t840;
							let t842 = words2(t841);
							stj_u32(t745, x73, |j| (x1 as *mut u8).add(t842[j] as usize * 1));
							let t843: R<2> = lo(x61);
							let t844 = x33 + t144;
							let t845 = t165 * t844;
							let t846 = x4 + t845;
							let t847 = words2(t846);
							stj_u32(t745, t843, |j| (x1 as *mut u8).add(t847[j] as usize * 1));
							let t848 = x33 + t149;
							let t849 = t165 * t848;
							let t850 = x4 + t849;
							let t851 = words2(t850);
							stj_u32(t745, x62, |j| (x1 as *mut u8).add(t851[j] as usize * 1));
							let t852: R<2> = lo(x58);
							let t853 = x33 + t165;
							let t854 = t165 * t853;
							let t855 = x4 + t854;
							let t856 = words2(t855);
							stj_u32(t745, t852, |j| (x1 as *mut u8).add(t856[j] as usize * 1));
							let t857: R<2> = lo(x59);
							let t858 = splat(5u32);
							let t859 = x33 + t858;
							let t860 = t165 * t859;
							let t861 = x4 + t860;
							let t862 = words2(t861);
							stj_u32(t745, t857, |j| (x1 as *mut u8).add(t862[j] as usize * 1));
							let t863 = splat(6u32);
							let t864 = x33 + t863;
							let t865 = t165 * t864;
							let t866 = x4 + t865;
							let t867 = words2(t866);
							stj_u32(t745, x79, |j| (x1 as *mut u8).add(t867[j] as usize * 1));
							x89 = t103;
							x90 = 0u32;
							let mut t868 = t745;
							loop {
								let t869 = splat(x90);
								let t870 = clt_r(t869, x62);
								t868 = t868 & t870;
								if !any(&t868) { break; }
								let t871 = splat64(x1 as usize as u64);
								let t872 = splat(x90);
								let t873 = x8.as_mut_ptr() as *const u8;
								x92 = ia0d608ccc4a8c636(l, lid0, t868, x0, t871, t873, 0u32, x57, t872, &mut x91);
								x93 = t103;
								let t874 = x33 + t181;
								let t875 = splat(4u32.wrapping_mul(x90));
								x94 = t874 + t875;
								let t876 = ix_on(t868, t0);
								let t877 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t876, 56);
								let t878 = ceq_r(t877, t144);
								let t879 = ceq_r(x92, t863);
								let t880 = t878 & t879;
								let t881 = ceq_r(x73, t144);
								let t882 = ceq_r(x73, t149);
								let t883 = t881 | t882;
								let t884 = t880 & t883;
								let t885 = t868 & t884;
								{
									x92 = bsl_r(t885, t144, x92);
									let t886: R<4>;
									let t887 = bits(&t885);
									if t887.count_ones() <= 2 {
										let t888 = words2(x33);
										let mut t889 = [0u32; 16];
										let mut t890 = t887;
										while t890 != 0 {
											let j = t890.trailing_zeros() as usize;
											t890 &= t890 - 1;
											let t891 = icae309f3c7758492(l, lid0, splat(u32::MAX), t888[j], x90);
											let t892: u64 = t891 as u64;
											t889[j] = t892 as u32;
											t889[8 + j] = (t892 >> 32) as u32;
										}
										t886 = regs4(t889);
									} else {
										t886 = i8e666bc7fef4619c(l, lid0, t885, x33, x90);
									}
									x91 = bsl_w(t885, t886, x91);
								}
								let t893 = t165 * x94;
								let t894 = x4 + t893;
								let t895 = words2(t894);
								stj_u32(t868, t103, |j| (x1 as *mut u8).add(t895[j] as usize * 1));
								let t896 = ceq_r(x92, t144);
								let t897 = t868 & t896;
								if any(&t897) {
									let t898: R<2>;
									let t899 = bits(&t897);
									if t899.count_ones() <= 2 {
										let t900 = words2(x4);
										let t901 = words2(x94);
										let t902 = words4(x91);
										let mut t903 = [0u32; 8];
										let mut t904 = t899;
										while t904 != 0 {
											let j = t904.trailing_zeros() as usize;
											t904 &= t904 - 1;
											let t905 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t900[j], t901[j], ((t902[8 + j] as u64) << 32 | t902[j] as u64) as i64);
											t903[j] = t905;
										}
										t898 = regs2(t903);
									} else {
										t898 = i54bcb1da4862f156(l, lid0, t897, x1, x4, x94, x91);
									}
									x95 = t898;
									let t906 = cne_r(x95, t102);
									let t907 = cge_r(x95, x33);
									let t908 = t906 & t907;
									let t909 = t897 & t908;
									if any(&t909) {
										x92 = bsl_r(t909, t163, x92);
										let t910 = x95 + t144;
										let t911 = t165 * t910;
										let t912 = x4 + t911;
										let t913 = ix_on(t909, t912);
										let t914 = ld_u32(x1 as *const u8, t913, 1);
										x93 = bsl_r(t909, t914, x93);
									}
									let t915 = t897 & !t908;
									if any(&t915) {
										let t916 = cne_r(x95, t102);
										let t917 = t915 & t916;
										if any(&t917) {
											x92 = bsl_r(t917, t149, x92);
											let t918 = x95 + t144;
											let t919 = t165 * t918;
											let t920 = x4 + t919;
											let t921 = ix_on(t917, t920);
											let t922 = ld_u32(x1 as *const u8, t921, 1);
											x93 = bsl_r(t917, t922, x93);
										}
										let t923 = t915 & !t916;
										{
											let t924 = cne_r(x72, t102);
											let t925 = x12 & t924;
											let t926 = splat(if x90 == 0u32 { u32::MAX } else { 0 });
											let t927 = t925 & t926;
											let t928 = t923 & t927;
											{
												let t929: R<2>;
												let t930 = bits(&t928);
												if t930.count_ones() <= 2 {
													let mut t931 = [0u32; 8];
													let mut t932 = t930;
													while t932 != 0 {
														let j = t932.trailing_zeros() as usize;
														t932 &= t932 - 1;
														let t933 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t931[j] = t933;
													}
													t929 = regs2(t931);
												} else {
													let t934 = i1810c14a5cd977f1(l, lid0, t928, 255u32, 255u32, 0u32);
													t929 = splat(t934);
												}
												x93 = bsl_r(t928, t929, x93);
											}
											let t935 = t923 & !t927;
											{
												let t936 = ceq_r(x72, t102);
												let t937 = t936 & x20;
												let t938 = eq64(x91, x19);
												let t939 = t937 & t938;
												let t940 = t935 & t939;
												{
													x92 = bsl_r(t940, t149, x92);
													let t941: R<2>;
													let t942 = bits(&t940);
													if t942.count_ones() <= 2 {
														let mut t943 = [0u32; 8];
														let mut t944 = t942;
														while t944 != 0 {
															let j = t944.trailing_zeros() as usize;
															t944 &= t944 - 1;
															let t945 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t943[j] = t945;
														}
														t941 = regs2(t943);
													} else {
														let t946 = i1810c14a5cd977f1(l, lid0, t940, 255u32, 255u32, 0u32);
														t941 = splat(t946);
													}
													x93 = bsl_r(t940, t941, x93);
												}
												let t947 = t935 & !t939;
												{
													let t948 = ceq_r(x72, t102);
													let mut t949 = Z2;
													let t950 = t947 & t948;
													let t951 = t947 & !t948;
													{
														let t952 = splat(254u32);
														t949 = bsl_r(t950, t952, t949);
													}
													{
														t949 = bsl_r(t951, x72, t949);
													}
													let t953: R<2>;
													let t954 = bits(&t947);
													if t954.count_ones() <= 2 {
														let t955 = words2(x80);
														let t956 = words2(t949);
														let mut t957 = [0u32; 8];
														let mut t958 = t954;
														while t958 != 0 {
															let j = t958.trailing_zeros() as usize;
															t958 &= t958 - 1;
															let t959 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t955[j], t956[j], x90);
															t957[j] = t959;
														}
														t953 = regs2(t957);
													} else {
														t953 = ice59b9c68fba87dd(l, lid0, t947, x80, t949, x90);
													}
													x93 = bsl_r(t947, t953, x93);
												}
											}
										}
									}
								}
								let t960 = ceq_r(x92, t149);
								let t961 = ceq_r(x92, t165);
								let t962 = t960 | t961;
								let t963 = ceq_r(x92, t858);
								let t964 = t962 | t963;
								let t965 = t868 & t964;
								{
									let t966 = splat(1u32.wrapping_shl(x90 as u32));
									let t967 = x89 | t966;
									x89 = bsl_r(t965, t967, x89);
								}
								let t968 = t165 * x94;
								let t969 = x4 + t968;
								let t970 = words2(t969);
								stj_u32(t868, x92, |j| (x1 as *mut u8).add(t970[j] as usize * 1));
								let t971 = x94 + t144;
								let t972 = t165 * t971;
								let t973 = x4 + t972;
								let t974 = words2(t973);
								stj_u32(t868, x93, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
								let t975: R<2> = lo(x91);
								let t976 = x94 + t149;
								let t977 = t165 * t976;
								let t978 = x4 + t977;
								let t979 = words2(t978);
								stj_u32(t868, t975, |j| (x1 as *mut u8).add(t979[j] as usize * 1));
								let t980 = shr64(x91, 32u64 as u32);
								let t981: R<2> = lo(t980);
								let t982 = x94 + t163;
								let t983 = t165 * t982;
								let t984 = x4 + t983;
								let t985 = words2(t984);
								stj_u32(t868, t981, |j| (x1 as *mut u8).add(t985[j] as usize * 1));
								let t986 = t868 & live;
								let t987 = x90;
								x90 = x90.wrapping_add(1u32);
							}
							let t988: R<2> = R(core::array::from_fn(|r| vshlq_u32(t144[r], vreinterpretq_s32_u32(vandq_u32(x87[r], vdupq_n_u32(31))))));
							x96 = t988 - t144;
							let t989: R<2> = R(core::array::from_fn(|r| vshlq_u32(x66[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t990 = x74 | t989;
							let t991: R<2> = R(core::array::from_fn(|r| vshlq_u32(x75[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t992 = t990 | t991;
							let t993 = x89 & x96;
							let t994 = ceq_r(t993, x96);
							let t995 = ceq_r(x66, t149);
							let t996 = t994 | t995;
							let t997 = x88 & t996;
							let mut t998 = Z2;
							let t999 = t745 & t997;
							let t1000 = t745 & !t997;
							{
								let t1001 = splat(536870912u32);
								t998 = bsl_r(t999, t1001, t998);
							}
							{
								t998 = bsl_r(t1000, t103, t998);
							}
							let t1002 = t992 | t998;
							let t1003 = x33 + t163;
							let t1004 = t165 * t1003;
							let t1005 = x4 + t1004;
							let t1006 = words2(t1005);
							stj_u32(t745, t1002, |j| (x1 as *mut u8).add(t1006[j] as usize * 1));
							let t1007 = splat(7u32);
							let t1008 = x33 + t1007;
							let t1009 = t165 * t1008;
							let t1010 = x4 + t1009;
							let t1011 = words2(t1010);
							stj_u32(t745, x89, |j| (x1 as *mut u8).add(t1011[j] as usize * 1));
							let t1012 = t165 * x62;
							let t1013 = t181 + t1012;
							let t1014 = x33 + t1013;
							x33 = bsl_r(t745, t1014, x33);
							let t1015 = ne64(x60, x16);
							let t1016 = t745 & t1015;
							{
								let t1017 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x35 = bsl_r(t1016, t1017, x35);
							}
						}
					}
				}
				let t1018 = t504 & live;
				let t1019 = x48;
				x48 = x48.wrapping_add(1u32);
				t504 = t504 & live;
			}
			if any(&live) {
				let t1020 = live & x27;
				if any(&t1020) {
					let t1021 = t165 * x33;
					let t1022 = x4 + t1021;
					let t1023 = words2(t1022);
					stj_u32(t1020, t181, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
					let t1024: R<2> = lo(x13);
					let t1025 = x33 + t144;
					let t1026 = t165 * t1025;
					let t1027 = x4 + t1026;
					let t1028 = words2(t1027);
					stj_u32(t1020, t1024, |j| (x1 as *mut u8).add(t1028[j] as usize * 1));
					let t1029 = x33 + t149;
					let t1030 = t165 * t1029;
					let t1031 = x4 + t1030;
					let t1032 = words2(t1031);
					stj_u32(t1020, t103, |j| (x1 as *mut u8).add(t1032[j] as usize * 1));
					let t1033 = x33 + t163;
					let t1034 = t165 * t1033;
					let t1035 = x4 + t1034;
					let t1036 = splat(255u32);
					let t1037 = words2(t1035);
					stj_u32(t1020, t1036, |j| (x1 as *mut u8).add(t1037[j] as usize * 1));
					let t1038 = x33 + t165;
					let t1039 = t165 * t1038;
					let t1040 = x4 + t1039;
					let t1041 = words2(t1040);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1041[j] as usize * 1));
					let t1042 = splat(5u32);
					let t1043 = x33 + t1042;
					let t1044 = t165 * t1043;
					let t1045 = x4 + t1044;
					let t1046 = words2(t1045);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1046[j] as usize * 1));
					let t1047 = splat(6u32);
					let t1048 = x33 + t1047;
					let t1049 = t165 * t1048;
					let t1050 = x4 + t1049;
					let t1051 = words2(t1050);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1051[j] as usize * 1));
					let t1052 = splat(7u32);
					let t1053 = x33 + t1052;
					let t1054 = t165 * t1053;
					let t1055 = x4 + t1054;
					let t1056 = words2(t1055);
					stj_u32(t1020, t103, |j| (x1 as *mut u8).add(t1056[j] as usize * 1));
					let t1057 = x4 + t247;
					let t1058 = words2(t1057);
					stj_u32(t1020, x34, |j| (x1 as *mut u8).add(t1058[j] as usize * 1));
					res = bsl_r(t1020, t103, res);
					live = live & !t1020;
				}
				if any(&live) {
					x97 = bsl_r(live, t102, x97);
					let t1059 = live & x32;
					if any(&t1059) {
						let t1060 = ix_on(t1059, t0);
						let t1061 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1060, 56);
						let t1062: R<2>;
						let t1063 = bits(&t1059);
						if t1063.count_ones() <= 2 {
							let t1064 = words2(t1061);
							let mut t1065 = [0u32; 8];
							let mut t1066 = t1063;
							while t1066 != 0 {
								let j = t1066.trailing_zeros() as usize;
								t1066 &= t1066 - 1;
								let t1067 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1064[j], 44u32);
								t1065[j] = t1067;
							}
							t1062 = regs2(t1065);
						} else {
							let t1068 = splat64(x1 as usize as u64);
							t1062 = i1d6107b802806e0e(l, lid0, t1059, t1068, t1061, 44u32);
						}
						x98 = t1062;
						let t1069 = ix_on(t1059, t0);
						let t1070 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1069, 56);
						let t1071: R<2>;
						let t1072 = bits(&t1059);
						if t1072.count_ones() <= 2 {
							let t1073 = words2(t1070);
							let mut t1074 = [0u32; 8];
							let mut t1075 = t1072;
							while t1075 != 0 {
								let j = t1075.trailing_zeros() as usize;
								t1075 &= t1075 - 1;
								let t1076 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1073[j], 12u32);
								t1074[j] = t1076;
							}
							t1071 = regs2(t1074);
						} else {
							let t1077 = splat64(x1 as usize as u64);
							t1071 = i1d6107b802806e0e(l, lid0, t1059, t1077, t1070, 12u32);
						}
						x99 = t1071;
						let t1078 = splat(31744u32);
						let t1079 = x98 & t1078;
						x100 = R(core::array::from_fn(|r| vshlq_u32(t1079[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
						let t1080 = t165 * x33;
						let t1081 = x4 + t1080;
						let t1082 = splat(10u32);
						let t1083 = words2(t1081);
						stj_u32(t1059, t1082, |j| (x1 as *mut u8).add(t1083[j] as usize * 1));
						let t1084 = ix_on(t1059, t0);
						let t1085 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1084, 56);
						let t1086: R<2>;
						let t1087 = bits(&t1059);
						if t1087.count_ones() <= 2 {
							let t1088 = words2(t1085);
							let mut t1089 = [0u32; 8];
							let mut t1090 = t1087;
							while t1090 != 0 {
								let j = t1090.trailing_zeros() as usize;
								t1090 &= t1090 - 1;
								let t1091 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1088[j], 8u32);
								t1089[j] = t1091;
							}
							t1086 = regs2(t1089);
						} else {
							let t1092 = splat64(x1 as usize as u64);
							t1086 = i1d6107b802806e0e(l, lid0, t1059, t1092, t1085, 8u32);
						}
						let t1093: R<2>;
						let t1094 = bits(&t1059);
						if t1094.count_ones() <= 2 {
							let t1095 = words2(x2);
							let t1096 = words2(t1086);
							let mut t1097 = [0u32; 8];
							let mut t1098 = t1094;
							while t1098 != 0 {
								let j = t1098.trailing_zeros() as usize;
								t1098 &= t1098 - 1;
								let t1099 = i71750972badcb608(l, lid0, splat(u32::MAX), t1095[j], t1096[j], 3u32);
								t1097[j] = t1099;
							}
							t1093 = regs2(t1097);
						} else {
							t1093 = i2e54f17b03247c05(l, lid0, t1059, x2, t1086, t163);
						}
						let t1100 = x33 + t144;
						let t1101 = t165 * t1100;
						let t1102 = x4 + t1101;
						let t1103 = words2(t1102);
						stj_u32(t1059, t1093, |j| (x1 as *mut u8).add(t1103[j] as usize * 1));
						let t1104 = x33 + t149;
						let t1105 = t165 * t1104;
						let t1106 = x4 + t1105;
						let t1107 = words2(t1106);
						stj_u32(t1059, x99, |j| (x1 as *mut u8).add(t1107[j] as usize * 1));
						let t1108 = splat(15u32);
						let t1109 = x98 & t1108;
						let t1110: R<2> = R(core::array::from_fn(|r| vshlq_u32(t1109[r], vdupq_n_s32((17u32 & 31) as i32))));
						let t1111 = splat(255u32);
						let t1112 = t1111 | t1110;
						let t1113 = x33 + t163;
						let t1114 = t165 * t1113;
						let t1115 = x4 + t1114;
						let t1116 = words2(t1115);
						stj_u32(t1059, t1112, |j| (x1 as *mut u8).add(t1116[j] as usize * 1));
						let t1117 = ix_on(t1059, t0);
						let t1118 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1117, 56);
						let t1119: R<2>;
						let t1120 = bits(&t1059);
						if t1120.count_ones() <= 2 {
							let t1121 = words2(t1118);
							let mut t1122 = [0u32; 8];
							let mut t1123 = t1120;
							while t1123 != 0 {
								let j = t1123.trailing_zeros() as usize;
								t1123 &= t1123 - 1;
								let t1124 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1121[j], 0u32);
								t1122[j] = t1124;
							}
							t1119 = regs2(t1122);
						} else {
							let t1125 = splat64(x1 as usize as u64);
							t1119 = i1d6107b802806e0e(l, lid0, t1059, t1125, t1118, 0u32);
						}
						let t1126 = x33 + t165;
						let t1127 = t165 * t1126;
						let t1128 = x4 + t1127;
						let t1129 = words2(t1128);
						stj_u32(t1059, t1119, |j| (x1 as *mut u8).add(t1129[j] as usize * 1));
						let t1130 = splat(5u32);
						let t1131 = x33 + t1130;
						let t1132 = t165 * t1131;
						let t1133 = x4 + t1132;
						let t1134 = splat(4294967292u32);
						let t1135 = words2(t1133);
						stj_u32(t1059, t1134, |j| (x1 as *mut u8).add(t1135[j] as usize * 1));
						let t1136 = splat(6u32);
						let t1137 = x33 + t1136;
						let t1138 = t165 * t1137;
						let t1139 = x4 + t1138;
						let t1140 = words2(t1139);
						stj_u32(t1059, x34, |j| (x1 as *mut u8).add(t1140[j] as usize * 1));
						let t1141: R<2> = R(core::array::from_fn(|r| vshlq_u32(t144[r], vreinterpretq_s32_u32(vandq_u32(x99[r], vdupq_n_u32(31))))));
						let t1142 = t1141 - t144;
						let t1143 = splat(7u32);
						let t1144 = x33 + t1143;
						let t1145 = t165 * t1144;
						let t1146 = x4 + t1145;
						let t1147 = words2(t1146);
						stj_u32(t1059, t1142, |j| (x1 as *mut u8).add(t1147[j] as usize * 1));
						x101 = 0u32;
						let mut t1148 = t1059;
						loop {
							let t1149 = splat(x101);
							let t1150 = clt_r(t1149, x99);
							t1148 = t1148 & t1150;
							if !any(&t1148) { break; }
							let t1151 = splat(x101.wrapping_add(1u32));
							let t1152 = ceq_r(t1151, x99);
							let mut t1153 = Z2;
							let t1154 = t1148 & t1152;
							let t1155 = t1148 & !t1152;
							{
								t1153 = bsl_r(t1154, x100, t1153);
							}
							{
								let t1156 = splat(x101);
								let t1157 = clt_r(t1156, x100);
								let mut t1158 = Z2;
								let t1159 = t1155 & t1157;
								let t1160 = t1155 & !t1157;
								{
									let t1161 = splat(x101);
									t1158 = bsl_r(t1159, t1161, t1158);
								}
								{
									let t1162 = splat(x101.wrapping_add(1u32));
									t1158 = bsl_r(t1160, t1162, t1158);
								}
								t1153 = bsl_r(t1155, t1158, t1153);
							}
							x102 = t1153;
							let t1163 = ix_on(t1148, t0);
							let t1164 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1163, 56);
							let t1165: R<4>;
							let t1166 = bits(&t1148);
							if t1166.count_ones() <= 2 {
								let t1167 = words2(t1164);
								let t1168 = words2(x102);
								let mut t1169 = [0u32; 16];
								let mut t1170 = t1166;
								while t1170 != 0 {
									let j = t1170.trailing_zeros() as usize;
									t1170 &= t1170 - 1;
									let t1171 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t1167[j], t1168[j]);
									let t1172: u64 = t1171 as u64;
									t1169[j] = t1172 as u32;
									t1169[8 + j] = (t1172 >> 32) as u32;
								}
								t1165 = regs4(t1169);
							} else {
								let t1173 = splat64(x1 as usize as u64);
								t1165 = i90b7003a1c06ba65(l, lid0, t1148, t1173, t1164, x102);
							}
							x103 = t1165;
							let t1174 = x33 + t181;
							let t1175 = splat(4u32.wrapping_mul(x101));
							x104 = t1174 + t1175;
							let t1176: R<2>;
							let t1177 = bits(&t1148);
							if t1177.count_ones() <= 2 {
								let t1178 = words2(x4);
								let t1179 = words2(x104);
								let t1180 = words4(x103);
								let mut t1181 = [0u32; 8];
								let mut t1182 = t1177;
								while t1182 != 0 {
									let j = t1182.trailing_zeros() as usize;
									t1182 &= t1182 - 1;
									let t1183 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t1178[j], t1179[j], ((t1180[8 + j] as u64) << 32 | t1180[j] as u64) as i64);
									t1181[j] = t1183;
								}
								t1176 = regs2(t1181);
							} else {
								t1176 = i54bcb1da4862f156(l, lid0, t1148, x1, x4, x104, x103);
							}
							x105 = t1176;
							let t1184 = cne_r(x105, t102);
							let t1185 = t1148 & t1184;
							if any(&t1185) {
								let t1186 = x105 + t144;
								let t1187 = t165 * t1186;
								let t1188 = x4 + t1187;
								let t1189 = ix_on(t1185, t1188);
								let t1190 = ld_u32(x1 as *const u8, t1189, 1);
								x106 = bsl_r(t1185, t1190, x106);
							}
							let t1191 = t1148 & !t1184;
							if any(&t1191) {
								let t1192 = eq64(x103, x19);
								let t1193 = x20 & t1192;
								let t1194 = t1191 & t1193;
								if any(&t1194) {
									let t1195: R<2>;
									let t1196 = bits(&t1194);
									if t1196.count_ones() <= 2 {
										let mut t1197 = [0u32; 8];
										let mut t1198 = t1196;
										while t1198 != 0 {
											let j = t1198.trailing_zeros() as usize;
											t1198 &= t1198 - 1;
											let t1199 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
											t1197[j] = t1199;
										}
										t1195 = regs2(t1197);
									} else {
										let t1200 = i1810c14a5cd977f1(l, lid0, t1194, 255u32, 255u32, 0u32);
										t1195 = splat(t1200);
									}
									x106 = bsl_r(t1194, t1195, x106);
								}
								let t1201 = t1191 & !t1193;
								{
									res = bsl_r(t1201, t1136, res);
									live = live & !t1201;
								}
							}
							let t1202 = t1148 & live;
							if any(&t1202) {
								let t1203 = t165 * x104;
								let t1204 = x4 + t1203;
								let t1205 = words2(t1204);
								stj_u32(t1202, t149, |j| (x1 as *mut u8).add(t1205[j] as usize * 1));
								let t1206 = x104 + t144;
								let t1207 = t165 * t1206;
								let t1208 = x4 + t1207;
								let t1209 = words2(t1208);
								stj_u32(t1202, x106, |j| (x1 as *mut u8).add(t1209[j] as usize * 1));
								let t1210: R<2> = lo(x103);
								let t1211 = x104 + t149;
								let t1212 = t165 * t1211;
								let t1213 = x4 + t1212;
								let t1214 = words2(t1213);
								stj_u32(t1202, t1210, |j| (x1 as *mut u8).add(t1214[j] as usize * 1));
								let t1215 = shr64(x103, 32u64 as u32);
								let t1216: R<2> = lo(t1215);
								let t1217 = x104 + t163;
								let t1218 = t165 * t1217;
								let t1219 = x4 + t1218;
								let t1220 = words2(t1219);
								stj_u32(t1202, t1216, |j| (x1 as *mut u8).add(t1220[j] as usize * 1));
							}
							let t1221 = t1148 & live;
							let t1222 = x101;
							x101 = x101.wrapping_add(1u32);
							t1148 = t1148 & live;
						}
						let t1223 = t1059 & live;
						if any(&t1223) {
							let t1224 = t165 * x99;
							let t1225 = t181 + t1224;
							let t1226 = x33 + t1225;
							x33 = bsl_r(t1223, t1226, x33);
							x97 = bsl_r(t1223, x34, x97);
							let t1227 = x34;
							x34 = x34 - t1223;
						}
					}
					if any(&live) {
						let t1228 = ix_on(live, t0);
						let t1229 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1228, 56);
						let t1230 = ceq_r(t1229, t144);
						let t1231 = live & t1230;
						if any(&t1231) {
							let t1232 = ix_on(t1231, t0);
							let t1233 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1232, 56);
							let t1234: R<2>;
							let t1235 = bits(&t1231);
							if t1235.count_ones() <= 2 {
								let t1236 = words2(t1233);
								let mut t1237 = [0u32; 8];
								let mut t1238 = t1235;
								while t1238 != 0 {
									let j = t1238.trailing_zeros() as usize;
									t1238 &= t1238 - 1;
									let t1239 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1236[j], 44u32);
									t1237[j] = t1239;
								}
								t1234 = regs2(t1237);
							} else {
								let t1240 = splat64(x1 as usize as u64);
								t1234 = i1d6107b802806e0e(l, lid0, t1231, t1240, t1233, 44u32);
							}
							x107 = t1234;
							let t1241 = ix_on(t1231, t0);
							let t1242 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1241, 56);
							let t1243: R<2>;
							let t1244 = bits(&t1231);
							if t1244.count_ones() <= 2 {
								let t1245 = words2(t1242);
								let mut t1246 = [0u32; 8];
								let mut t1247 = t1244;
								while t1247 != 0 {
									let j = t1247.trailing_zeros() as usize;
									t1247 &= t1247 - 1;
									let t1248 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t1245[j], 12u32);
									t1246[j] = t1248;
								}
								t1243 = regs2(t1246);
							} else {
								let t1249 = splat64(x1 as usize as u64);
								t1243 = i1d6107b802806e0e(l, lid0, t1231, t1249, t1242, 12u32);
							}
							x108 = t1243;
							let t1250 = splat(31744u32);
							let t1251 = x107 & t1250;
							x109 = R(core::array::from_fn(|r| vshlq_u32(t1251[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
							x110 = t103;
							x111 = 0u32;
							let mut t1252 = t1231;
							loop {
								let t1253 = splat(x111);
								let t1254 = cle_r(t1253, x108);
								t1252 = t1252 & t1254;
								if !any(&t1252) { break; }
								let mut t1255 = Z2;
								let t1256 = splat(x111);
								let t1257 = ceq_r(t1256, x109);
								let t1258 = t1252 & t1257;
								if any(&t1258) {
									t1255 = t1255 | t1258;
								}
								let t1259: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1252[r], live[r]), t1255[r])));
								if any(&t1259) {
									let t1260 = x33 + t181;
									let t1261 = t165 * x110;
									x112 = t1260 + t1261;
									let t1262 = ix_on(t1259, t0);
									let t1263 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1262, 56);
									let t1264: R<4>;
									let t1265 = bits(&t1259);
									if t1265.count_ones() <= 2 {
										let t1266 = words2(t1263);
										let mut t1267 = [0u32; 16];
										let mut t1268 = t1265;
										while t1268 != 0 {
											let j = t1268.trailing_zeros() as usize;
											t1268 &= t1268 - 1;
											let t1269 = ib83ac7edda8bc448(l, lid0, splat(u32::MAX), x1, t1266[j], x111);
											let t1270: u64 = t1269 as u64;
											t1267[j] = t1270 as u32;
											t1267[8 + j] = (t1270 >> 32) as u32;
										}
										t1264 = regs4(t1267);
									} else {
										let t1271 = splat64(x1 as usize as u64);
										let t1272 = splat(x111);
										t1264 = i90b7003a1c06ba65(l, lid0, t1259, t1271, t1263, t1272);
									}
									x113 = t1264;
									let t1273: R<2> = lo(x113);
									let t1274 = x112 + t149;
									let t1275 = t165 * t1274;
									let t1276 = x4 + t1275;
									let t1277 = words2(t1276);
									stj_u32(t1259, t1273, |j| (x1 as *mut u8).add(t1277[j] as usize * 1));
									let t1278 = shr64(x113, 32u64 as u32);
									let t1279: R<2> = lo(t1278);
									let t1280 = x112 + t163;
									let t1281 = t165 * t1280;
									let t1282 = x4 + t1281;
									let t1283 = words2(t1282);
									stj_u32(t1259, t1279, |j| (x1 as *mut u8).add(t1283[j] as usize * 1));
									let t1284 = x110;
									x110 = x110 - t1259;
								}
								let t1285 = t1252 & live;
								let t1286 = x111;
								x111 = x111.wrapping_add(1u32);
							}
							x114 = t185;
							let mut t1287 = t1231;
							loop {
								let t1288 = clt_r(x114, x33);
								t1287 = t1287 & t1288;
								if !any(&t1287) { break; }
								let mut t1289 = Z2;
								let t1290 = x114 + t149;
								let t1291 = t165 * t1290;
								let t1292 = x4 + t1291;
								let t1293 = ix_on(t1287, t1292);
								x115 = ld_u32(x1 as *const u8, t1293, 1);
								x116 = 0u32;
								let mut t1294 = t1287;
								loop {
									let t1295 = splat(x116);
									let t1296 = clt_r(t1295, x115);
									t1294 = t1294 & t1296;
									if !any(&t1294) { break; }
									let mut t1297 = Z2;
									let t1298 = x114 + t181;
									let t1299 = splat(4u32.wrapping_mul(x116));
									x117 = t1298 + t1299;
									let t1300 = t165 * x117;
									let t1301 = x4 + t1300;
									let t1302 = ix_on(t1294, t1301);
									let t1303 = ld_u32(x1 as *const u8, t1302, 1);
									let t1304 = cne_r(t1303, t144);
									let t1305 = t1294 & t1304;
									if any(&t1305) {
										t1297 = t1297 | t1305;
									}
									let t1306: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1294[r], live[r]), t1297[r])));
									if any(&t1306) {
										let t1307 = x117 + t149;
										let t1308: R<4>;
										let t1309 = bits(&t1306);
										if t1309.count_ones() <= 2 {
											let t1310 = words2(x4);
											let t1311 = words2(t1307);
											let mut t1312 = [0u32; 16];
											let mut t1313 = t1309;
											while t1313 != 0 {
												let j = t1313.trailing_zeros() as usize;
												t1313 &= t1313 - 1;
												let t1314 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x1, t1310[j], t1311[j]);
												let t1315: u64 = t1314 as u64;
												t1312[j] = t1315 as u32;
												t1312[8 + j] = (t1315 >> 32) as u32;
											}
											t1308 = regs4(t1312);
										} else {
											t1308 = i89189c3cbb151930(l, lid0, t1306, x1, x4, t1307);
										}
										x118 = t1308;
										x119 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										x120 = 0u32;
										let mut t1316 = t1306;
										loop {
											let t1317 = splat(x120);
											let t1318 = clt_r(t1317, x110);
											let t1319 = !x119;
											let t1320 = t1318 & t1319;
											t1316 = t1316 & t1320;
											if !any(&t1316) { break; }
											let t1321 = x33 + t181;
											let t1322 = splat(4u32.wrapping_mul(x120));
											let t1323 = t1321 + t1322;
											let t1324 = t1323 + t149;
											let t1325: R<4>;
											let t1326 = bits(&t1316);
											if t1326.count_ones() <= 2 {
												let t1327 = words2(x4);
												let t1328 = words2(t1324);
												let mut t1329 = [0u32; 16];
												let mut t1330 = t1326;
												while t1330 != 0 {
													let j = t1330.trailing_zeros() as usize;
													t1330 &= t1330 - 1;
													let t1331 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x1, t1327[j], t1328[j]);
													let t1332: u64 = t1331 as u64;
													t1329[j] = t1332 as u32;
													t1329[8 + j] = (t1332 >> 32) as u32;
												}
												t1325 = regs4(t1329);
											} else {
												t1325 = i89189c3cbb151930(l, lid0, t1316, x1, x4, t1324);
											}
											let t1333 = eq64(t1325, x118);
											x119 = bsl_r(t1316, t1333, x119);
											let t1334 = t1316 & live;
											let t1335 = x120;
											x120 = x120.wrapping_add(1u32);
										}
										let t1336 = t1306 & x119;
										if any(&t1336) {
											t1297 = t1297 | t1336;
										}
										let t1337: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1306[r], live[r]), t1297[r])));
										if any(&t1337) {
											let t1338 = ceq_r(x110, t188);
											let t1339 = t1337 & t1338;
											{
												res = bsl_r(t1339, t149, res);
												live = live & !t1339;
											}
											let t1340: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1337[r], live[r]), t1297[r])));
											if any(&t1340) {
												let t1341 = x33 + t181;
												let t1342 = t165 * x110;
												x121 = t1341 + t1342;
												let t1343: R<2> = lo(x118);
												let t1344 = x121 + t149;
												let t1345 = t165 * t1344;
												let t1346 = x4 + t1345;
												let t1347 = words2(t1346);
												stj_u32(t1340, t1343, |j| (x1 as *mut u8).add(t1347[j] as usize * 1));
												let t1348 = shr64(x118, 32u64 as u32);
												let t1349: R<2> = lo(t1348);
												let t1350 = x121 + t163;
												let t1351 = t165 * t1350;
												let t1352 = x4 + t1351;
												let t1353 = words2(t1352);
												stj_u32(t1340, t1349, |j| (x1 as *mut u8).add(t1353[j] as usize * 1));
												let t1354 = x110;
												x110 = x110 - t1340;
											}
										}
									}
									let t1355 = t1294 & live;
									let t1356 = x116;
									x116 = x116.wrapping_add(1u32);
									t1294 = t1294 & live;
								}
								let t1357: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1287[r], live[r]), t1289[r])));
								if any(&t1357) {
									let t1358 = t165 * x115;
									let t1359 = t181 + t1358;
									let t1360 = x114 + t1359;
									x114 = bsl_r(t1357, t1360, x114);
								}
								let t1361 = t1287 & live;
								t1287 = t1287 & live;
							}
							let t1362 = t1231 & live;
							if any(&t1362) {
								x14 = bsl_r(t1362, x110, x14);
								let t1363 = x4 + t250;
								let t1364 = words2(t1363);
								stj_u32(t1362, x110, |j| (x1 as *mut u8).add(t1364[j] as usize * 1));
							}
						}
						if any(&live) {
							let t1365 = t165 * x33;
							let t1366 = x4 + t1365;
							let t1367 = splat(6u32);
							let t1368 = words2(t1366);
							stj_u32(live, t1367, |j| (x1 as *mut u8).add(t1368[j] as usize * 1));
							let t1369: R<2> = lo(x13);
							let t1370 = x33 + t144;
							let t1371 = t165 * t1370;
							let t1372 = x4 + t1371;
							let t1373 = words2(t1372);
							stj_u32(live, t1369, |j| (x1 as *mut u8).add(t1373[j] as usize * 1));
							let t1374 = x33 + t149;
							let t1375 = t165 * t1374;
							let t1376 = x4 + t1375;
							let t1377 = words2(t1376);
							stj_u32(live, x14, |j| (x1 as *mut u8).add(t1377[j] as usize * 1));
							let t1378 = splat(255u32);
							let t1379 = t1378 | x15;
							let t1380 = x33 + t163;
							let t1381 = t165 * t1380;
							let t1382 = x4 + t1381;
							let t1383 = words2(t1382);
							stj_u32(live, t1379, |j| (x1 as *mut u8).add(t1383[j] as usize * 1));
							let t1384 = x33 + t165;
							let t1385 = t165 * t1384;
							let t1386 = x4 + t1385;
							let t1387 = words2(t1386);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1387[j] as usize * 1));
							let t1388 = splat(5u32);
							let t1389 = x33 + t1388;
							let t1390 = t165 * t1389;
							let t1391 = x4 + t1390;
							let t1392 = words2(t1391);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1392[j] as usize * 1));
							let t1393 = x33 + t1367;
							let t1394 = t165 * t1393;
							let t1395 = x4 + t1394;
							let t1396 = words2(t1395);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1396[j] as usize * 1));
							x122 = bsl_r(live, t103, x122);
							x123 = 0u32;
							let mut t1397 = live;
							loop {
								let t1398 = splat(x123);
								let t1399 = clt_r(t1398, x14);
								t1397 = t1397 & t1399;
								if !any(&t1397) { break; }
								let mut t1400 = Z2;
								let t1401 = x33 + t181;
								let t1402 = splat(4u32.wrapping_mul(x123));
								x125 = t1401 + t1402;
								let t1403 = ix_on(t1397, t0);
								let t1404 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1403, 56);
								let t1405 = ceq_r(t1404, t144);
								let mut t1406 = Z2;
								let t1407 = t1397 & t1405;
								let t1408 = t1397 & !t1405;
								{
									t1406 = bsl_r(t1407, t144, t1406);
								}
								if any(&t1408) {
									let t1409 = x8.as_mut_ptr() as *const u8;
									let t1410 = i815ed8bd4a89c690(l, lid0, t1408, x0, x1, t1409, 0u32, x123, &mut x124);
									t1406 = bsl_r(t1408, t1410, t1406);
								}
								x126 = t1406;
								x127 = t103;
								let t1411 = ix_on(t1397, t0);
								let t1412 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1411, 56);
								let t1413 = ceq_r(t1412, t144);
								let t1414 = t1397 & t1413;
								if any(&t1414) {
									let t1415 = x125 + t149;
									let t1416: R<4>;
									let t1417 = bits(&t1414);
									if t1417.count_ones() <= 2 {
										let t1418 = words2(x4);
										let t1419 = words2(t1415);
										let mut t1420 = [0u32; 16];
										let mut t1421 = t1417;
										while t1421 != 0 {
											let j = t1421.trailing_zeros() as usize;
											t1421 &= t1421 - 1;
											let t1422 = i3f142ec200f4a070(l, lid0, splat(u32::MAX), x1, t1418[j], t1419[j]);
											let t1423: u64 = t1422 as u64;
											t1420[j] = t1423 as u32;
											t1420[8 + j] = (t1423 >> 32) as u32;
										}
										t1416 = regs4(t1420);
									} else {
										t1416 = i89189c3cbb151930(l, lid0, t1414, x1, x4, t1415);
									}
									x124 = bsl_w(t1414, t1416, x124);
								}
								let t1424 = splat(x123.wrapping_add(1u32));
								let t1425 = ceq_r(t1424, x14);
								let t1426 = x32 & t1425;
								let t1427 = t1397 & t1426;
								if any(&t1427) {
									let t1428 = splat(1u32.wrapping_shl(x123 as u32));
									let t1429 = x122 | t1428;
									x122 = bsl_r(t1427, t1429, x122);
									let t1430 = t165 * x125;
									let t1431 = x4 + t1430;
									let t1432 = words2(t1431);
									stj_u32(t1427, t149, |j| (x1 as *mut u8).add(t1432[j] as usize * 1));
									let t1433: R<2>;
									let t1434 = bits(&t1427);
									if t1434.count_ones() <= 2 {
										let t1435 = words2(x97);
										let mut t1436 = [0u32; 8];
										let mut t1437 = t1434;
										while t1437 != 0 {
											let j = t1437.trailing_zeros() as usize;
											t1437 &= t1437 - 1;
											let t1438 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t1435[j], 252u32, 0u32);
											t1436[j] = t1438;
										}
										t1433 = regs2(t1436);
									} else {
										let t1439 = splat(252u32);
										t1433 = ice59b9c68fba87dd(l, lid0, t1427, x97, t1439, 0u32);
									}
									let t1440 = x125 + t144;
									let t1441 = t165 * t1440;
									let t1442 = x4 + t1441;
									let t1443 = words2(t1442);
									stj_u32(t1427, t1433, |j| (x1 as *mut u8).add(t1443[j] as usize * 1));
									let t1444: R<2> = lo(x124);
									let t1445 = x125 + t149;
									let t1446 = t165 * t1445;
									let t1447 = x4 + t1446;
									let t1448 = words2(t1447);
									stj_u32(t1427, t1444, |j| (x1 as *mut u8).add(t1448[j] as usize * 1));
									let t1449 = shr64(x124, 32u64 as u32);
									let t1450: R<2> = lo(t1449);
									let t1451 = x125 + t163;
									let t1452 = t165 * t1451;
									let t1453 = x4 + t1452;
									let t1454 = words2(t1453);
									stj_u32(t1427, t1450, |j| (x1 as *mut u8).add(t1454[j] as usize * 1));
									t1400 = t1400 | t1427;
								}
								let t1455: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1397[r], live[r]), t1400[r])));
								if any(&t1455) {
									let t1456 = ceq_r(x126, t144);
									let t1457 = t1455 & t1456;
									if any(&t1457) {
										let t1458: R<2>;
										let t1459 = bits(&t1457);
										if t1459.count_ones() <= 2 {
											let t1460 = words2(x4);
											let t1461 = words2(x33);
											let t1462 = words4(x124);
											let mut t1463 = [0u32; 8];
											let mut t1464 = t1459;
											while t1464 != 0 {
												let j = t1464.trailing_zeros() as usize;
												t1464 &= t1464 - 1;
												let t1465 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t1460[j], t1461[j], ((t1462[8 + j] as u64) << 32 | t1462[j] as u64) as i64);
												t1463[j] = t1465;
											}
											t1458 = regs2(t1463);
										} else {
											t1458 = i54bcb1da4862f156(l, lid0, t1457, x1, x4, x33, x124);
										}
										x128 = t1458;
										let t1466 = ceq_r(x128, t102);
										let t1467 = eq64(x124, x19);
										let t1468 = x20 & t1467;
										let t1469 = !t1468;
										let t1470 = t1466 & t1469;
										let t1471 = t1457 & t1470;
										{
											res = bsl_r(t1471, t1367, res);
											live = live & !t1471;
										}
										let t1472: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1457[r], live[r]), t1400[r])));
										if any(&t1472) {
											x126 = bsl_r(t1472, t149, x126);
											let t1473 = cne_r(x128, t102);
											let mut t1474 = Z2;
											let t1475 = t1472 & t1473;
											let t1476 = t1472 & !t1473;
											if any(&t1475) {
												let t1477 = x128 + t144;
												let t1478 = t165 * t1477;
												let t1479 = x4 + t1478;
												let t1480 = ix_on(t1475, t1479);
												let t1481 = ld_u32(x1 as *const u8, t1480, 1);
												t1474 = bsl_r(t1475, t1481, t1474);
											}
											if any(&t1476) {
												let t1482: R<2>;
												let t1483 = bits(&t1476);
												if t1483.count_ones() <= 2 {
													let mut t1484 = [0u32; 8];
													let mut t1485 = t1483;
													while t1485 != 0 {
														let j = t1485.trailing_zeros() as usize;
														t1485 &= t1485 - 1;
														let t1486 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t1484[j] = t1486;
													}
													t1482 = regs2(t1484);
												} else {
													let t1487 = i1810c14a5cd977f1(l, lid0, t1476, 255u32, 255u32, 0u32);
													t1482 = splat(t1487);
												}
												t1474 = bsl_r(t1476, t1482, t1474);
											}
											x127 = bsl_r(t1472, t1474, x127);
										}
									}
									let t1488 = t1455 & !t1456;
									if any(&t1488) {
										let t1489 = ceq_r(x126, t1367);
										let t1490 = t1488 & t1489;
										{
											res = bsl_r(t1490, t1367, res);
											live = live & !t1490;
										}
										let t1491 = t1488 & !t1489;
										if any(&t1491) {
											let t1492 = ceq_r(x126, t103);
											let t1493 = t1491 & t1492;
											{
												res = bsl_r(t1493, t181, res);
												live = live & !t1493;
											}
										}
									}
									let t1494: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1455[r], live[r]), t1400[r])));
									if any(&t1494) {
										let t1495 = splat(1u32.wrapping_shl(x123 as u32));
										let t1496 = x122 | t1495;
										x122 = bsl_r(t1494, t1496, x122);
										let t1497 = t165 * x125;
										let t1498 = x4 + t1497;
										let t1499 = words2(t1498);
										stj_u32(t1494, x126, |j| (x1 as *mut u8).add(t1499[j] as usize * 1));
										let t1500 = x125 + t144;
										let t1501 = t165 * t1500;
										let t1502 = x4 + t1501;
										let t1503 = words2(t1502);
										stj_u32(t1494, x127, |j| (x1 as *mut u8).add(t1503[j] as usize * 1));
										let t1504: R<2> = lo(x124);
										let t1505 = x125 + t149;
										let t1506 = t165 * t1505;
										let t1507 = x4 + t1506;
										let t1508 = words2(t1507);
										stj_u32(t1494, t1504, |j| (x1 as *mut u8).add(t1508[j] as usize * 1));
										let t1509 = shr64(x124, 32u64 as u32);
										let t1510: R<2> = lo(t1509);
										let t1511 = x125 + t163;
										let t1512 = t165 * t1511;
										let t1513 = x4 + t1512;
										let t1514 = words2(t1513);
										stj_u32(t1494, t1510, |j| (x1 as *mut u8).add(t1514[j] as usize * 1));
									}
								}
								let t1515 = t1397 & live;
								let t1516 = x123;
								x123 = x123.wrapping_add(1u32);
								t1397 = t1397 & live;
							}
							if any(&live) {
								let t1517 = splat(7u32);
								let t1518 = x33 + t1517;
								let t1519 = t165 * t1518;
								let t1520 = x4 + t1519;
								let t1521 = words2(t1520);
								stj_u32(live, x122, |j| (x1 as *mut u8).add(t1521[j] as usize * 1));
								let t1522 = x4 + t247;
								let t1523 = words2(t1522);
								stj_u32(live, x34, |j| (x1 as *mut u8).add(t1523[j] as usize * 1));
								res = bsl_r(live, t103, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn iae61a24e5c3a5235(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `runs_index`.
pub(super) unsafe fn iae650d0a29f9a758(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i58ce394256808edd(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		loop {
			let t66 = splat(x9);
			let t67 = clt_r(t66, x10);
			let t68 = t67 & t59;
			if !any(&t68) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t59);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t71 & t59;
			if any(&t72) {
				t69 = t69 | t59;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t59[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t110 = splat(0i32 as u32);
	let t111: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t110[r]))));
	let t112 = live & t111;
	{
		x13 = 0u32;
		let t113: R<2>;
		let t114 = bits(&t112);
		if t114.count_ones() <= 2 {
			let t115 = words4(x0);
			let mut t116 = [0u32; 8];
			let mut t117 = t114;
			while t117 != 0 {
				let j = t117.trailing_zeros() as usize;
				t117 &= t117 - 1;
				let t118 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8);
				t116[j] = t118;
			}
			t113 = regs2(t116);
		} else {
			t113 = i61236e0dd72aa90f(l, lid0, t112, x0);
		}
		x14 = t113;
		loop {
			let t119 = splat(x13);
			let t120 = clt_r(t119, x14);
			let t121 = t120 & t112;
			if !any(&t121) { break; }
			let t122: R<4>;
			let t123 = bits(&t112);
			if t123.count_ones() <= 2 {
				let t124 = words4(x0);
				let t125 = words2(x1);
				let mut t126 = [0u32; 16];
				let mut t127 = t123;
				while t127 != 0 {
					let j = t127.trailing_zeros() as usize;
					t127 &= t127 - 1;
					let t128 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j], x13);
					let t129: u64 = t128 as u64;
					t126[j] = t129 as u32;
					t126[8 + j] = (t129 >> 32) as u32;
				}
				t122 = regs4(t126);
			} else {
				let t130 = splat(x13);
				t122 = i1c5ec8f209decd30(l, lid0, t112, x0, x1, t130);
			}
			x15 = t122;
			let t131 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t132 = lda_u8(t131, t112);
			let t133 = splat(1u32);
			x16 = ceq_r(t132, t133);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t134 = Z2;
			let t135 = t112 & x16;
			let t136 = t112 & !x16;
			{
				let t137: R<2> = lo(x17);
				t134 = bsl_r(t135, t137, t134);
			}
			{
				let t138: R<2> = lo(x15);
				let t139 = splat(2147483648u32);
				let t140 = t138 ^ t139;
				t134 = bsl_r(t136, t140, t134);
			}
			x18 = t134;
			let mut t141 = Z2;
			let t142 = t112 & x16;
			let t143 = t112 & !x16;
			{
				let t144 = shr64(x17, 32u64 as u32);
				let t145: R<2> = lo(t144);
				t141 = bsl_r(t142, t145, t141);
			}
			{
				let t146 = Z2;
				t141 = bsl_r(t143, t146, t141);
			}
			x19 = t141;
			let t147 = x0 + splat64(776u64);
			x20 = t147 + splat64(16u32.wrapping_mul(x13) as u64);
			let t148 = addrs_w(x20, t112);
			let t149: R<2>;
			let t150 = bits(&t112);
			if t150.count_ones() <= 2 {
				let t151 = words4(x20);
				let mut t152 = [0u32; 8];
				let mut t153 = t150;
				while t153 != 0 {
					let j = t153.trailing_zeros() as usize;
					t153 &= t153 - 1;
					let t154 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t151[8 + j] as u64) << 32 | t151[j] as u64) as usize as *const u8);
					t152[j] = t154;
				}
				t149 = regs2(t152);
			} else {
				t149 = ib6e985dd9d3ad122(l, lid0, t112, x20);
			}
			let t155 = clt_r(x18, t149);
			let t156 = t112 & t155;
			{
				let t157 = i30f3bc89144e4eaa(l, lid0, t156, x20, x18);
			}
			let t158 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t159: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t160: R<2>;
			let t161 = bits(&t112);
			if t161.count_ones() <= 2 {
				let t162 = words4(t158);
				let mut t163 = [0u32; 8];
				let mut t164 = t161;
				while t164 != 0 {
					let j = t164.trailing_zeros() as usize;
					t164 &= t164 - 1;
					let t165 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t162[8 + j] as u64) << 32 | t162[j] as u64) as u64 as usize as *const u8);
					t163[j] = t165;
				}
				t160 = regs2(t163);
			} else {
				t160 = ib6e985dd9d3ad122(l, lid0, t112, t158);
			}
			let t166 = cgt_r(x18, t160);
			let t167 = t112 & t166;
			{
				let t168 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t169: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t170 = i574d8ee121029aee(l, lid0, t167, t168, x18);
			}
			let t171 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t172: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t173: R<2>;
			let t174 = bits(&t112);
			if t174.count_ones() <= 2 {
				let t175 = words4(t171);
				let mut t176 = [0u32; 8];
				let mut t177 = t174;
				while t177 != 0 {
					let j = t177.trailing_zeros() as usize;
					t177 &= t177 - 1;
					let t178 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as u64 as usize as *const u8);
					t176[j] = t178;
				}
				t173 = regs2(t176);
			} else {
				t173 = ib6e985dd9d3ad122(l, lid0, t112, t171);
			}
			let t179 = clt_r(x19, t173);
			let t180 = t112 & t179;
			{
				let t181 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t182: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t183 = i30f3bc89144e4eaa(l, lid0, t180, t181, x19);
			}
			let t184 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t185: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t186: R<2>;
			let t187 = bits(&t112);
			if t187.count_ones() <= 2 {
				let t188 = words4(t184);
				let mut t189 = [0u32; 8];
				let mut t190 = t187;
				while t190 != 0 {
					let j = t190.trailing_zeros() as usize;
					t190 &= t190 - 1;
					let t191 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t188[8 + j] as u64) << 32 | t188[j] as u64) as u64 as usize as *const u8);
					t189[j] = t191;
				}
				t186 = regs2(t189);
			} else {
				t186 = ib6e985dd9d3ad122(l, lid0, t112, t184);
			}
			let t192 = cgt_r(x19, t186);
			let t193 = t112 & t192;
			{
				let t194 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t195: [usize; 8] = core::array::from_fn(|j| t148[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t196 = i574d8ee121029aee(l, lid0, t193, t194, x19);
			}
			let t197 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t198 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t199: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t200: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t201 = cat_w(t199, t200);
	let t202 = t198 + t201;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t202, x2);
	let t203 = ceq_r(x21, t110);
	let t204 = cne_r(x2, t110);
	let t205 = t203 & t204;
	let mut t206 = Z2;
	let t207 = live & t205;
	let t208 = live & !t205;
	{
		let t209 = splat(1i32 as u32);
		t206 = bsl_r(t207, t209, t206);
	}
	{
		t206 = bsl_r(t208, t110, t206);
	}
	let t210 = cne_r(x21, t110);
	let t211 = x21 + x2;
	let t212 = ceq_r(t211, t110);
	let t213 = t210 & t212;
	let mut t214 = Z2;
	let t215 = live & t213;
	let t216 = live & !t213;
	{
		let t217 = splat(1i32 as u32);
		t214 = bsl_r(t215, t217, t214);
	}
	{
		t214 = bsl_r(t216, t110, t214);
	}
	x22 = t206 - t214;
	let t218 = cne_r(x22, t110);
	let t219 = live & t218;
	{
		let t220 = x0 + splat64(644u64);
		let t221 = i1e5b5188ef48fa5e(l, lid0, t219, t220, x22);
	}
	let t222 = sx64(x2);
	x23 = x3 * t222;
	let t223 = x0 + splat64(636u64);
	let t224: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t223, t224);
	let t225: R<2> = lo(x23);
	let t226 = x24 + t225;
	let t227 = clt_r(t226, x24);
	let mut t228 = Z2;
	let t229 = live & t227;
	let t230 = live & !t227;
	{
		let t231 = splat(1u32);
		t228 = bsl_r(t229, t231, t228);
	}
	{
		let t232 = Z2;
		t228 = bsl_r(t230, t232, t228);
	}
	x25 = t228;
	let t233 = x0 + splat64(640u64);
	let t234 = shr64(x23, 32u64 as u32);
	let t235: R<2> = lo(t234);
	let t236 = t235 + x25;
	let t237 = i1e5b5188ef48fa5e(l, lid0, live, t233, t236);
}

/// `wave_join_count_items_n`.
#[inline]
pub(super) unsafe fn iae8215d675dc0086(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `wave_gate_lowest_items_n`.
pub(super) unsafe fn iae8bbbbdcee838e6(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let mut t0: bool = (x6.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
	if t0 {
		t0 = (x6.wrapping_add(356usize) as *const u32).read_unaligned() == 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x6.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	}
	x7 = t1;
	let mut t2: bool = (x2 as *const u32).read_unaligned() == 4u32;
	if t2 {
		t2 = x7;
	}
	let t3: u32;
	if t2 {
		t3 = id97af64fc56f8a79(l, lid0, live, x6);
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_f16_column`.
pub(super) unsafe fn iaeda6d3dce6dac8f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie952ef4b7529861b(l, lid0, live, x0, x1, 40u32);
	let t1 = ib57f0828891081c7(l, lid0, live, x0, x1, 0u32);
	x4 = x3.wrapping_mul(t0).wrapping_add(t1);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t2 = ie952ef4b7529861b(l, lid0, live, x0, x1, 4u32);
	x5 = i27dadecff22edf84(l, lid0, live, t2.wrapping_sub(x3.wrapping_shl(10u32 as u32)), 1024u32);
	let t3 = ib57f0828891081c7(l, lid0, live, x0, x1, x2);
	res = x4.wrapping_add(x5.wrapping_mul(t3));
	return res;
}

/// `wv_parent`.
pub(super) unsafe fn iaf0770190a521fdb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(40u64);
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

/// `rel_get`.
#[inline]
pub(super) unsafe fn iafb2cfadabd7f763(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i86f245fc0d0797d7(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

