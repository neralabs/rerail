//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_group`.
pub(super) unsafe fn i8c4640ef6d5b0cbe(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<4>, x4: R<4>, x5: R<4>, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z2; 28];
	let [mut x26, mut x42] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = i53473e6930dfeb65(l, lid0, splat(u32::MAX), arg2);
	let t1 = ie0aca342e0e9e438(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (t0.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	if t2 {
		let mut t3: bool = !x2;
		if !t3 {
			t3 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32 { u32::MAX } else { 0 });
	x13 = t4 & t5;
	let t6 = ib916457dd455f5b5(l, lid0, arg0, t0.as_ptr());
	let t7 = ib916457dd455f5b5(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t9, 24);
		let t11 = words2(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
			t13 = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
		}
		t12 = x13 | t13;
	}
	let mut t16 = Z2;
	let t17 = !t12;
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = Z2;
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8((t6.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
		t23 = R(core::array::from_fn(|r| vceqzq_u32(t25[r])));
	}
	x18 = t23;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t26 = Z2;
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = ibd21fa211a33b6ca(l, lid0, splat(u32::MAX), arg0, t6.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: R<2> = t31;
		if any(&t31) {
			let t33 = ia2d507df63e57995(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(0i32 as u32);
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = Z2;
		let t37 = !t32;
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = x20 + t36;
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = t39 & t42;
		if !any(&t39) { break; }
		x24 = ibd21fa211a33b6ca(l, lid0, t39, arg0, t6.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = t39 & t44;
		let mut t46: R<2> = t44;
		if any(&t45) {
			let t47 = ia2d507df63e57995(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(0i32 as u32);
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = Z2;
		let t51 = t39 & t46;
		let t52 = t39 & !t46;
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = x20 + t50;
		x20 = bsl_r(t39, t54, x20);
		let t55 = t39 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		let t58 = clt_r(x25, x17);
		t57 = t57 & t58;
		if !any(&t57) { break; }
		let mut t59 = Z2;
		let t60 = t7.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i44d7407dcffc67a5(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64 = ceq_r(x27, t63);
		let t65 = t57 & t64;
		if any(&t65) {
			t59 = t59 | t65;
		}
		let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r])));
		if any(&t66) {
			let mut t67 = Z2;
			let t68 = t66 & x13;
			let t69 = t66 & !x13;
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = x21 + t67;
			x21 = bsl_r(t66, t71, x21);
			let t72 = x18 & t66;
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i35400744137682c7(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, t73, t26, x19);
				let t75 = x20 + t74;
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = t57 & live;
		let t77 = splat(x7);
		let t78 = x25 + t77;
		x25 = bsl_r(t76, t78, x25);
	}
	let t79 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t79);
	let t80 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t80);
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t81 = ceq_r(t56, t26);
		let t82 = live & t81;
		{
			let t83: R<2>;
			if x12 {
				t83 = i4f68bfb41868674e(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t83)[j]);
			}
			let mut t85 = Z2;
			let t86 = t82 & x13;
			let t87 = t82 & !x13;
			if any(&t86) {
				let t88 = i4f68bfb41868674e(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t85)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t91 = splat(4294967295u32);
		x35 = t91;
		let t92 = iota(x34);
		let t93 = splat(x16);
		let t94 = clt_r(t92, t93);
		let mut t95 = Z2;
		let t96 = !t94;
		if any(&t94) {
			let t97: R<2>;
			let t98 = bits(&t94);
			if t98.count_ones() <= 2 {
				let mut t99 = [0u32; 8];
				let mut t100 = t98;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t102 = splat(x34.wrapping_add(j as u32));
					let t103 = i82077a3a2d4258ca(l, lid0, splat(u32::MAX), arg0, t101, t102);
					t99[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs2(t99);
			} else {
				t97 = ibd21fa211a33b6ca(l, lid0, t94, arg0, t6.as_ptr() as *const u8, 0u32, t92);
			}
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t91, t95);
		}
		x36 = t95;
		let t104 = cne_r(x36, t91);
		let mut t105 = Z2;
		let t106 = !t104;
		if any(&t104) {
			let t107 = ia2d507df63e57995(l, lid0, t104, arg0, arg2, x2, x36, &mut x35);
			t105 = bsl_r(t104, t107, t105);
		}
		{
			let t108 = splat(0i32 as u32);
			t105 = bsl_r(t106, t108, t105);
		}
		x37 = t105;
		let t109 = splat(0i32 as u32);
		let t110 = cne_r(x37, t109);
		let mut t111 = Z2;
		let t112 = !t110;
		{
			let t113 = splat(1u32);
			t111 = bsl_r(t110, t113, t111);
		}
		{
			t111 = bsl_r(t112, t26, t111);
		}
		let t114 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t111, x6, x7, arg8);
		let t115 = iota(0u32);
		x38_0 = ld_u32((t114.as_ptr() as *const u8) as *const u8, t115, 8);
		x38_4 = ld_u32((t114.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t116 = cne_r(x37, t109);
		let t117 = splat(x19);
		let t118 = ceq_r(x37, t117);
		let t119 = t116 & t118;
		let mut t120 = Z2;
		let t121 = !t119;
		{
			let t122 = splat(1u32);
			t120 = bsl_r(t119, t122, t120);
		}
		{
			t120 = bsl_r(t121, t26, t120);
		}
		let t123 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t120, x6, x7, arg8);
		x39_0 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t115, 8);
		x39_4 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t124 = cne_r(x37, t109);
		let t125 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t126 = t124 & t125;
		if any(&t126) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t127 = splat(x28);
				let t128 = t127 + x30;
				let t129 = t128 + x38_0;
				let t130 = splat64(arg0 as usize as u64);
				let t131 = splat(x40);
				let t132 = i28072e6f0fb5bd6e(l, lid0, t126, t130, x35, x36, t131);
				i38db9bbbc7b2a317(l, lid0, t126, x3, t129, x40, t132);
				let t133 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t134 = splat(x28);
			let t135 = t134 + x30;
			let t136 = t135 + x38_0;
			ieb155301f9059575(l, lid0, t126, x3, t136, x37);
		}
		let t137 = cne_r(x37, t109);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = t137 & t139;
		if any(&t140) {
			let t141 = x31 + x39_0;
			let t142 = splat64(arg0 as usize as u64);
			let t143 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t144 = i28072e6f0fb5bd6e(l, lid0, t140, t142, x35, x36, t143);
			i616b75bd3178b45a(l, lid0, t140, x4, t141, t144);
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t145 = splat(x41);
		let t146 = clt_r(t145, x17);
		if !any(&t146) { break; }
		x42 = splat64(0i64 as u64);
		let t147 = iota(x6.wrapping_add(x41));
		let t148 = splat(u32::MAX);
		let t149 = t7.as_ptr() as *const u8;
		let t150 = t1.as_ptr();
		let t151 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i44d7407dcffc67a5(l, lid0, t148, arg0, t149, 0u32, t150, t151, t147, &mut x42);
		let t152 = splat(1i32 as u32);
		let t153 = ceq_r(x43, t152);
		let t154: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r])));
		let t155 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t156 = cne_r(t154, t155);
		let mut t157 = Z2;
		let t158 = !t156;
		{
			t157 = bsl_r(t156, t152, t157);
		}
		{
			let t159 = splat((-1i32) as u32);
			t157 = bsl_r(t158, t159, t157);
		}
		x44 = t157;
		let t160 = splat(0i32 as u32);
		let t161 = cne_r(x43, t160);
		let t162 = x18 & t161;
		let mut t163 = Z2;
		let t164 = !t162;
		if any(&t162) {
			let t165 = splat64(0u64);
			let t166 = i06b204fb6733769e(l, lid0, t162, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, t165, t26, x19);
			t163 = bsl_r(t162, t166, t163);
		}
		{
			t163 = bsl_r(t164, t26, t163);
		}
		x45 = t163;
		let t167 = cne_r(x43, t160);
		let t168 = x13 & t167;
		let mut t169 = Z2;
		let t170 = !t168;
		{
			let t171 = splat(1u32);
			t169 = bsl_r(t168, t171, t169);
		}
		{
			t169 = bsl_r(t170, t26, t169);
		}
		let t172 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t169, x6, x7, arg8);
		let t173 = iota(0u32);
		x46_0 = ld_u32((t172.as_ptr() as *const u8) as *const u8, t173, 8);
		x46_4 = ld_u32((t172.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t174 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t173, 8);
		x47_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t175 = splat(x19);
		let t176 = ceq_r(x44, t175);
		let mut t177 = Z2;
		let t178 = !t176;
		{
			t177 = bsl_r(t176, x45, t177);
		}
		{
			t177 = bsl_r(t178, t26, t177);
		}
		let t179 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t177, x6, x7, arg8);
		x48_0 = ld_u32((t179.as_ptr() as *const u8) as *const u8, t173, 8);
		x48_4 = ld_u32((t179.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t180 = cne_r(x43, t160);
		let t181 = x13 & t180;
		let t182 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t183 = t181 & t182;
		{
			let t184 = splat(x29);
			let t185 = t184 + x32;
			let t186 = t185 + x46_0;
			i38db9bbbc7b2a317(l, lid0, t183, x5, t186, 0u32, x42);
			let t187 = splat(x29);
			let t188 = t187 + x32;
			let t189 = t188 + x46_0;
			ieb155301f9059575(l, lid0, t183, x5, t189, x43);
		}
		let t190 = cne_r(x45, t26);
		if any(&t190) {
			let t191: *const u8;
			if ((x28) != (4294967295u32)) {
				let t192 = (bits(&t190).trailing_zeros() as usize).min(7);
				let t193 = words4(x3);
				t191 = { let j = t192; (((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) };
			} else {
				t191 = 0u64 as u64 as usize as *const u8;
			}
			let t194 = splat(x28);
			let t195 = t194 + x30;
			let t196 = t195 + x47_0;
			let t197 = x31 + x48_0;
			let t198 = i06b204fb6733769e(l, lid0, t190, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t191, t196, x4, t197, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t199 = ceq_r(t56, t26);
		let t200 = live & t199;
		{
			let t201 = i72d0159f770232ab(l, lid0, t200, x4, x31);
		}
	}
}

/// `clif_f16_column`.
pub(super) unsafe fn i8c4b0bf47ab15e17(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32, x3: R<2>) -> R<2> {
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 40u32);
	let t1 = x3 * t0;
	let t2 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, 0u32);
	x4 = t1 + t2;
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 4u32);
	let t4: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((10u32 & 31) as i32))));
	let t5 = t3 - t4;
	let t6 = splat(1024u32);
	x5 = if09668606600aa7b(l, lid0, live, t5, t6);
	let t7 = i81d4b4ae07135b6b(l, lid0, live, x0, x1, x2);
	let t8 = x5 * t7;
	res = x4 + t8;
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i8c67fd6b8f520fda(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	res = i4a00d7cca10acfba(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `state_owner`.
pub(super) unsafe fn i8cf3167f87344fbf(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_32, mut x4_36, mut x4_40] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = i863d58e2cddbc513(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_32 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(32) as *const u8, t5, 64);
		let t6 = ix_on(t0, t4);
		x4_36 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36) as *const u8, t6, 64);
		let t7 = ix_on(t0, t4);
		x4_40 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40) as *const u8, t7, 64);
		let t8 = cge_r(x2, x4_32);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z2;
			let t12 = t9 & t10;
			let t13 = t9 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t9, t11, res);
			live = live & !t9;
		}
		let t14 = t0 & live;
		if any(&t14) {
			x3 = x4_40;
		}
		let t15 = t0 & live;
		t0 = t0 & live;
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = bsl_r(live, t16, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_count_items_inner`.
pub(super) unsafe fn i8d0b5531df41393b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ic9a69939844dcde7(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `order_seal_items_inner`.
pub(super) unsafe fn i8d4e8f0169b40b57(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ifc54318637938f63(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn i8d67ded45c289290(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = ix_on(t14, t4);
		let t17 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t16, 64);
		let t18 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t19 = splat(24u32);
		let t20 = i027129817c8647d9(l, lid0, t14, t17, t19, t18);
		let t21 = ix_on(t14, t4);
		let t22 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(t14, t4);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 184);
		let t26 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t27 = t25 * t26;
		let t28 = splat(32u32);
		let t29 = i027129817c8647d9(l, lid0, t14, t22, t28, t27);
		let t30 = t20 + t29;
		t12 = bsl_r(t14, t30, t12);
	}
	res = t12;
	return res;
}

/// `k0_start`.
pub(super) unsafe fn i8d908a059a286033(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ceq_r(x3, x2);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = x0 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64);
		let t5 = lda_u32(t4, t2);
		t1 = bsl_r(t2, t5, t1);
	}
	if any(&t3) {
		let t6 = ia4bb37e588b9217d(l, lid0, t3, x1);
		let t7 = splat(8u32);
		let t8 = t7 * x3;
		let t9 = splat(x4);
		let t10 = t8 + t9;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = t6 + t12;
		let t14: R<2> = lo(t13);
		let t15 = x0 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t3);
		t1 = bsl_r(t3, t16, t1);
	}
	res = t1;
	return res;
}

/// `rel_claim_rows`.
pub(super) unsafe fn i8e0083b918851b97(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: R<2>, x4: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x13, mut x14] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	x5 = x3 + t0;
	let t1 = splat(8u32);
	let t2 = x5 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x0 + cat_w(t3, Z2);
	x6 = lda_u32(t4, live);
	let t5 = splat(20u32);
	let t6 = x5 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x7 = lda_u32(t8, live);
	let t9 = splat(24u32);
	let t10 = x5 + t9;
	x8 = i1c43e472eaa43ec5(l, lid0, live, x0, t10, 8u32);
	let t11 = splat(12u32);
	let t12 = x5 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x0 + cat_w(t13, Z2);
	x9 = lda_u32(t14, live);
	let mut t15 = live;
	loop {
		let t16 = ic32376666e416898(l, lid0, t15, x9, x6);
		let t17: R<2> = lo(x4);
		let t18 = lt64(t16, cat_w(t17, Z2));
		t15 = t15 & t18;
		if !any(&t15) { break; }
		let t19 = i7854d5b16008f027(l, lid0, t15, x9, x6);
		x10 = lo(t19);
		x11 = 0u32;
		let mut t20 = t15;
		loop {
			let t21 = splat(x11);
			let t22 = clt_r(t21, x7);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x11.wrapping_mul(776u32));
			x12 = x8 + t23;
			let t24 = Z2;
			let t25 = x12 + t24;
			let t26: R<2> = lo(t25);
			let t27 = x0 + cat_w(t26, Z2);
			let t28 = lda_u32(t27, t20);
			x13 = x10 * t28;
			let t29 = splat(16384u32);
			let t30 = cge_r(x13, t29);
			let mut t31 = Z2;
			let t32 = t20 & t30;
			let t33 = t20 & !t30;
			{
				t31 = bsl_r(t32, t29, t31);
			}
			{
				let t34 = splat(64u32);
				t31 = bsl_r(t33, t34, t31);
			}
			x14 = i9768c76b245be2e4(l, lid0, t20, arg5, x2, x13, t31);
			let t35 = splat(4294967295u32);
			let t36 = ceq_r(x14, t35);
			let t37 = t20 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t20 & live;
			if any(&t39) {
				let t40: R<2> = lo(x14);
				let t41: R<2> = lo(x12);
				let t42 = cat_w(t40, Z2) - cat_w(t41, Z2);
				let t43 = x12 + t1;
				let t44 = t1 * x9;
				let t45 = t43 + t44;
				let t46: R<2> = lo(t45);
				let t47 = x0 + cat_w(t46, Z2);
				sta_u64(t47, t39, t42);
			}
			let t48 = t20 & live;
			let t49 = x11;
			x11 = x11.wrapping_add(1u32);
			t20 = t20 & live;
		}
		let t50 = t15 & live;
		if any(&t50) {
			let t51 = splat(1u32);
			let t52 = x9 + t51;
			let t53 = x5 + t11;
			let t54: R<2> = lo(t53);
			let t55 = x0 + cat_w(t54, Z2);
			sta_u32(t55, t50, t52);
			let t56 = x9 + t51;
			let t57 = ic32376666e416898(l, lid0, t50, t56, x6);
			let t58: R<2> = lo(t57);
			let t59 = splat(4u32);
			let t60 = x5 + t59;
			let t61: R<2> = lo(t60);
			let t62 = x0 + cat_w(t61, Z2);
			sta_u32(t62, t50, t58);
		}
		let t63 = t15 & live;
		let t64 = splat(1u32);
		let t65 = x9 + t64;
		let t66 = x9;
		x9 = t65;
		t15 = t15 & live;
	}
	if any(&live) {
		let t67 = Z2;
		let t68 = x5 + t67;
		let t69: R<2> = lo(t68);
		let t70 = x0 + cat_w(t69, Z2);
		let t71 = lda_u32(t70, live);
		let t72 = t71 + x4;
		sta_u32(t70, live, t72);
		let t73 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t73, res);
		live = live & !live;
	}
	res
}

/// `merge_pscan_items_inner`.
pub(super) unsafe fn i8e835ebf9ea0d208(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i3eea4bb7a336b569(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_rows_put`.
pub(super) unsafe fn i8f45b88d7a94b8d6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32, x4: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [Z2; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x5 = t0;
	let t1 = Z2;
	x6 = t1;
	x7 = 0u32;
	x8 = t0;
	x9 = t1;
	x10 = t0;
	x11 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x5 + splat64(4u64);
	let t3 = x0 + t2;
	x12 = lda_u32(t3, live);
	let t4 = x5 + splat64(20u64);
	let t5 = x0 + t4;
	x13 = lda_u32(t5, live);
	let t6 = clt_r(x6, x12);
	x14 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r])));
	let t7 = splat(x7);
	let t8 = clt_r(t7, x13);
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r])));
	let t9 = x14 & x15;
	x16 = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x16, t10);
	let t12 = live & t11;
	{
		x10 = i975b86c3626207bb(l, lid0, t12, x0, x5, x6, x7);
		x17 = if0858e134b995513(l, lid0, t12, x0, x5, x7);
		let t13 = splat(4u32);
		let t14 = ceq_r(x17, t13);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t14[r])));
		let t15 = cne_r(x18, t10);
		let t16 = t12 & t15;
		{
			x19 = lo(x8);
			let t17 = cat_w(lo(x19), Z2);
			i5d3c087cee2e969d(l, lid0, t16, x0, x10, t17);
			x20 = 1u32;
			x21 = x20;
			let t18 = splat(x21);
			x11 = bsl_r(t16, t18, x11);
		}
		let t19 = t12 & !t15;
		{
			ibd8b34a19c12be21(l, lid0, t19, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t20 = splat(x23);
			x11 = bsl_r(t19, t20, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t21 = live & !t11;
	{
		x25 = x5 + splat64(16u64);
		x26 = 1u32;
		x27 = i340994e394c209c9(l, lid0, t21, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t22 = splat(x29);
		x9 = bsl_r(t21, t22, x9);
	}
	res = x9;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i8fdd5a694f46d42f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>) -> R<2> {
	let [mut x4, mut x5, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = i664deaf38b72b8fe(l, lid0, live, x0);
	let t0 = Z2;
	let t1 = ceq_r(x4, t0);
	let t2 = live & t1;
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = idaceecb81b4f4f0d(l, lid0, live, x0);
		let t4 = i22de05caadc2fc73(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = x4 - t5;
		x6 = t4 & t6;
		let mut t7 = live;
		loop {
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = t7 & t8;
			if !any(&t7) { break; }
			let t9 = splat(4u32);
			let t10 = t9 * x6;
			let t11 = x5 + t10;
			let t12: R<2> = lo(t11);
			let t13 = x0 + cat_w(t12, Z2);
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = t7 & t14;
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = live & !t15;
			}
			let t17 = t7 & live;
			if any(&t17) {
				let t18 = i95aabb5e31706f4e(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = t17 & t18;
				{
					res = bsl_r(t19, x7, res);
					live = live & !t19;
				}
			}
			let t20 = t7 & live;
			let t21 = x6 + t5;
			let t22 = x4 - t5;
			x6 = t21 & t22;
			t7 = t7 & live;
		}
	}
	res
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i8fdee2341814ff6e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = if02d94e405c39a60(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `k0_args`.
pub(super) unsafe fn i8fe396a71cb6420d(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x8 = [[0u8; 48]; 8];
	let [mut x7, mut x9] = [Z2; 2];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = splat64(0i64 as u64);
	x7 = ic2a091f93934a422(l, lid0, live, &mut (*x0), x4);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x7, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let mut t3 = Z2;
		let t4 = ibe6ca28b0cfb84b5(l, lid0, t0, &mut (*x0), x7);
		let t5 = !t4;
		let t6 = t0 & t5;
		if any(&t6) {
			t3 = t3 | t6;
		}
		let t7: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t3[r])));
		if any(&t7) {
			loop {
				let t8 = words2(t7);
				for j in 0..8 { if t8[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *mut u8, 0, 48); } }
				let t9 = iota(0u32);
				let t10 = words2(t9);
				stj_u64(t7, (*x0)[21], |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t10[j] as usize * 48));
				let t11 = cat_w(lo(x2), Z2);
				let t12 = words2(t9);
				stj_u64(t7, t11, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t12[j] as usize * 48));
				let t13 = words2(t9);
				stj_u64(t7, x3, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t13[j] as usize * 48));
				let t14 = splat64(((-1i32) as i64) as u64);
				let t15 = words2(t9);
				stj_u64(t7, t14, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t15[j] as usize * 48));
				let t16 = x6 + splat64(1i64 as u64);
				let t17 = x6;
				x6 = bsl_w(t7, t16, x6);
				let t18 = words2(t9);
				stj_u64(t7, t17, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 48));
				let t19 = cat_w(lo(x7), Z2);
				let t20 = words2(t9);
				stj_u64(t7, t19, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u8).add(t20[j] as usize * 48));
				let t21: R<2> = R(core::array::from_fn(|r| vmulq_u32(t9[r], vdupq_n_u32(48))));
				let t22: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t9[r], vdupq_n_u32(48))));
				let t23 = cat_w(lo(t21), lo(t22));
				let t24 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t23;
				let t25 = cat_w(lo(t24), hi(t24));
				i3838b31b60c40d3d(l, lid0, t7, x1b, x1i, 2u32, t25);
				if !(0i32 != 0) { break; }
			}
			let mut t26 = t7;
			loop {
				x9 = ibfdf325d803309dd(l, lid0, t26, &mut (*x0), x1b, x1i, x7, &mut (*x5));
				let t27 = cne_r(x9, t1);
				let t28 = t26 & t27;
				{
					res = bsl_r(t28, x9, res);
					live = live & !t28;
				}
				t26 = t26 & live;
				if any(&t26) {
					let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t26 = t26 & t29;
				}
				if !any(&t26) { break; }
			}
		}
		let t30 = t0 & live;
		let t31 = i50896507fcba47ff(l, lid0, t30, &mut (*x0), x4, x7);
		x7 = bsl_r(t30, t31, x7);
		t0 = t0 & live;
	}
	if any(&live) {
		let t32 = splat(4294967295u32);
		res = bsl_r(live, t32, res);
		live = live & !live;
	}
	res
}

/// `consolidate_passes_items_inner`.
pub(super) unsafe fn i8ff3a70de2a4dfe6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i6354cffdf825ff52(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `cache_hash`.
pub(super) unsafe fn i92b8cb5a55573a52(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: &mut [R<2>; 4]) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = (x4 as u64).wrapping_mul(4u64) as usize / 4;
		let t4: R<2> = lo((*x2)[t3]);
		let t5 = shl64(cat_w(t4, Z2), (16u32.wrapping_mul(x4) as u64) as u32);
		let t6 = x3 | t5;
		x3 = bsl_w(t0, t6, x3);
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t9: R<2> = lo(x1);
	let t10 = shl64(cat_w(t9, Z2), 40u64 as u32);
	let t11: R<2> = lo(x0);
	let t12 = cat_w(t11, Z2) ^ t10;
	x5 = t12 * splat64(11400714819323198485u64);
	let t13 = x3 * splat64(14029467366897019727u64);
	x5 = x5 ^ t13;
	let t14 = shr64(x5, 29u64 as u32);
	x5 = x5 ^ t14;
	let t15 = shr64(x5, 32u64 as u32);
	res = lo(t15);
	return res;
}

/// `by_cols`.
pub(super) unsafe fn i92e280b6b16b5ea6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let [mut x4, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t2, 128);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t6, 128);
		x4 = id27c66168a80a98a(l, lid0, t0, x0b, x0i, x1, t7);
		let t8 = ix_on(t0, t1);
		let t9 = ld_u32(x0b.wrapping_add(64u64 as usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u8, t8, 128);
		x5 = id27c66168a80a98a(l, lid0, t0, x0b, x0i, x2, t9);
		let t10 = ne64(x4, x5);
		let t11 = t0 & t10;
		{
			let t12 = lt64s(x4, x5);
			res = bsl_r(t11, t12, res);
			live = live & !t11;
		}
		let t13 = t0 & live;
		let t14 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t15 = clt_r(x1, x2);
		res = bsl_r(live, t15, res);
		live = live & !live;
	}
	res
}

/// `merge_place_items_inner`.
pub(super) unsafe fn i93830ee975fccf05(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i0517150ac4f97e9d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `atoms_word`.
pub(super) unsafe fn i94742e32ad37e98d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = t4 + splat64(x1 as u64);
	let t6 = t2 + t5;
	res = lda_u64(t6, live);
	return res;
}

/// `intern_hash_items_inner`.
pub(super) unsafe fn i949c732ea43f9d76(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = ie12f471b23ce339e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_number`.
pub(super) unsafe fn i949d3491b2778615(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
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
		let t7 = i2520c6723b5c2b72(l, lid0, live, x0, &mut (*x1), 0u32, x2);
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

/// `merge_digests_items_n`.
pub(super) unsafe fn i950e1e4e034e2ff5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i64061235876550ca(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = t15 + t16;
		let t18 = splat(1u32);
		let t19 = t17 - t18;
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `src_place`.
pub(super) unsafe fn i95238f9a8196c56e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<2> {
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
				let t37 = ief4c7ec2dfb79888(l, lid0, t29, x0b, x0i, t36, x9);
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

/// `k0_nodes`.
pub(super) unsafe fn i9523f051a5e320bb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(3u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x1 + cat_w(t7, Z2);
	let t9 = lda_u64(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = ia3e80698c8502d14(l, lid0, live, t11, t10);
	let t13 = t12 + splat64(328u64);
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `cache_is_key`.
pub(super) unsafe fn i95aabb5e31706f4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = t3 | t9;
	let t11 = live & t10;
	{
		let t12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = t13 & t15;
			if !any(&t13) { break; }
			let t16 = i3f58c4cdc71b408e(l, lid0, t13, x0, x1, x5);
			let t17 = x4 + splat64((x5 as u64).wrapping_mul(4u64));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = t13 & t19;
			{
				let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = live & !t20;
			}
			let t22 = t13 & live;
			let t23 = x5;
			x5 = x5.wrapping_add(1u32);
			t13 = t13 & live;
		}
		if any(&live) {
			let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_pass_docs_items_n`.
#[inline]
pub(super) unsafe fn i95d7b8db07c4bcf7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i70be7940f727e75f(l, lid0, live, arg0, x2);
	res = i42e747b7a081e899(l, lid0, live, t0);
	return res;
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i96f9b4eb8ae57b1c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = i57cae44a7d4446b8(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t28, t29, t33);
	if6124757c1fcd85f(l, lid0, t22.as_ptr() as *const u8, 0u32, x17, x9, x10, arg8, arg5);
	ia83b9cd9bce2899a(l, lid0, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x9, x10, arg8_x7);
}

/// `k0_pass_keep_inner`.
pub(super) unsafe fn i9715678d373428c0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x20: u32 = 0;
	let mut x23: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x7, mut x9, mut x14, mut x17, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z2; 14];
	let [mut x10, mut x11, mut x12, mut x16] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x10 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t13 = addrs_w(x10, live);
		let t14 = x10 + splat64(320u64);
		let t15: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add(320u64 as u64 as usize));
		let t16 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t17 = ne64(t16, splat64(18446744073709551615u64));
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = splat64(arg0 as usize as u64);
			let t20 = splat((arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = ia3e80698c8502d14(l, lid0, live, t19, t20);
			let t21 = addrs_w(x11, live);
			let t22 = splat64(arg0 as usize as u64);
			let t23 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
			let t24 = addrs_w(x12, live);
			x13 = 0u32;
			let mut t25 = live;
			loop {
				let t26 = i38bc0e7bb907f6f2(l, lid0, t25, x12);
				let t27 = splat(x13);
				let t28 = clt_r(t27, t26);
				t25 = t25 & t28;
				if !any(&t25) { break; }
				let mut t29 = Z2;
				let t30 = splat(x13);
				let t31 = i5746d1522e15dae0(l, lid0, t25, x12, t30);
				let t32: R<2> = lo(t31);
				x14 = i606ee216cfbee3e7(l, lid0, t25, x11, t32);
				let t33 = splat(4294967295u32);
				let t34 = ceq_r(x14, t33);
				let t35 = t25 & t34;
				if any(&t35) {
					t29 = t29 | t35;
				}
				let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t25[r], live[r]), t29[r])));
				if any(&t36) {
					let t37: R<2> = lo(x14);
					let t38 = x11 + cat_w(t37, Z2);
					sta_u32(t38, t36, t33);
					let t39 = x11 + splat64(376u64);
					let t40: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t41 = ldj_u64(|j| (t40[j] as *const u8) as *const u8);
					let t42: R<2> = lo(t41);
					let t43 = x14 + t2;
					let t44: R<2> = lo(t43);
					let t45 = x11 + cat_w(t44, Z2);
					sta_u32(t45, t36, t42);
					let t46 = x11 + splat64(376u64);
					let t47: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t48 = cat_w(lo(x14), Z2);
					sta_u64(t46, t36, t48);
				}
				let t49 = t25 & live;
				let t50 = x13;
				x13 = x13.wrapping_add(1u32);
			}
			x15 = 0u32;
			let mut t51 = live;
			loop {
				let t52 = splat(if x15 < 8u32 { u32::MAX } else { 0 });
				t51 = t51 & t52;
				if !any(&t51) { break; }
				let t53 = x10 + splat64(352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64);
				let t54: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x15)) as u64) as u64 as usize));
				let t55 = ldj_u32(|j| (t54[j] as *const u8) as *const u8);
				let t56 = splat(4294967295u32);
				let t57 = ceq_r(t55, t56);
				let t58 = t51 & t57;
				{
					live = live & !t58;
				}
				let t59 = t51 & live;
				let t60 = x15;
				x15 = x15.wrapping_add(1u32);
				t51 = t51 & live;
			}
			if any(&live) {
				x16 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
				let t61 = addrs_w(x16, live);
				x17 = i42e747b7a081e899(l, lid0, live, x16);
				x18 = i3f99d7c884144aec(l, lid0, live, x10, x17);
				x19 = t0;
				x20 = 0u32;
				let mut t62 = live;
				loop {
					let t63 = splat(x20);
					let t64 = clt_r(t63, x17);
					t62 = t62 & t64;
					if !any(&t62) { break; }
					let t65 = x10 + splat64(400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64);
					let t66: [usize; 8] = core::array::from_fn(|j| t13[j].wrapping_add((400u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as u64 as usize));
					x21 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
					let t67 = splat(x20);
					let t68 = ic5c2c3e00dec9560(l, lid0, t62, x16, t67);
					x22 = lo(t68);
					x23 = 64u32;
					x24 = i606ee216cfbee3e7(l, lid0, t62, x11, x22);
					let t69 = x11 + splat64(376u64);
					let t70: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
					let t71 = ldj_u64(|j| (t70[j] as *const u8) as *const u8);
					x25 = lo(t71);
					let t72 = splat(4294967295u32);
					let t73 = cne_r(x24, t72);
					let t74 = splat(24u32);
					let t75 = x24 + t74;
					let t76: R<2> = lo(t75);
					let t77 = x11 + cat_w(t76, Z2);
					let t78 = lda_u32(t77, t62);
					let t79 = cne_r(t78, t2);
					let t80 = t73 & t79;
					let t81 = t62 & t80;
					{
						x24 = bsl_r(t81, t72, x24);
					}
					let t82 = ceq_r(x24, t72);
					let t83 = cne_r(x25, t0);
					let t84 = t82 & t83;
					let t85 = x25 + t74;
					let t86: R<2> = lo(t85);
					let t87 = x11 + cat_w(t86, Z2);
					let t88 = lda_u32(t87, t62);
					let t89 = ceq_r(t88, t2);
					let t90 = t84 & t89;
					let mut t91 = Z2;
					let t92 = t62 & t90;
					let t93 = t62 & !t90;
					{
						t91 = bsl_r(t92, x25, t91);
					}
					{
						t91 = bsl_r(t93, t72, t91);
					}
					x26 = t91;
					let t94 = cne_r(x24, t72);
					let mut t95 = Z2;
					let t96 = t62 & t94;
					let t97 = t62 & !t94;
					{
						t95 = bsl_r(t96, t0, t95);
					}
					if any(&t97) {
						let t98 = i4c80674e5f009fa1(l, lid0, t97, x11);
						let t99 = cne_r(x26, t72);
						let mut t100 = Z2;
						let t101 = t97 & t99;
						let t102 = t97 & !t99;
						{
							t100 = bsl_r(t101, t0, t100);
						}
						{
							let t103 = splat(x23);
							t100 = bsl_r(t102, t103, t100);
						}
						let t104 = t98 + t100;
						t95 = bsl_r(t97, t104, t95);
					}
					x27 = t95;
					let t105 = cgt_r(x27, t0);
					let t106 = t62 & t105;
					let mut t107: R<2> = t105;
					if any(&t106) {
						let t108 = x11 + splat64(352u64);
						let t109: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
						let t110 = ldj_u64(|j| (t109[j] as *const u8) as *const u8);
						let t111: R<2> = lo(t110);
						let t112 = splat(384u32);
						let t113 = t112 + t111;
						let t114 = t113 + x27;
						let t115 = cat_w(lo(t114), Z2);
						let t116 = i232d6db3e563b71e(l, lid0, t106, arg5, 12u32, t115);
						let t117 = !t116;
						t107 = bsl_r(t106, t117, t107);
					}
					let t118 = t62 & t107;
					{
						live = live & !t118;
					}
					let t119 = t62 & live;
					if any(&t119) {
						let t120 = ceq_r(x24, t72);
						let t121 = t119 & t120;
						{
							i5c59cac7b692df7b(l, lid0, t121, x11);
						}
						let t122 = cne_r(x26, t72);
						let t123 = t119 & t122;
						{
							let t124 = x26 + t2;
							let t125: R<2> = lo(t124);
							let t126 = x11 + cat_w(t125, Z2);
							let t127 = lda_u32(t126, t123);
							let t128 = x11 + splat64(376u64);
							let t129: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(376u64 as u64 as usize));
							let t130 = cat_w(lo(t127), Z2);
							sta_u64(t128, t123, t130);
						}
						let t131 = ceq_r(x24, t72);
						let t132 = ceq_r(x26, t72);
						x28 = t131 & t132;
						let t133 = cne_r(x24, t72);
						let mut t134 = Z2;
						let t135 = t119 & t133;
						let t136 = t119 & !t133;
						{
							t134 = bsl_r(t135, x24, t134);
						}
						{
							let t137 = cne_r(x26, t72);
							let mut t138 = Z2;
							let t139 = t136 & t137;
							let t140 = t136 & !t137;
							{
								t138 = bsl_r(t139, x26, t138);
							}
							{
								let t141 = x11 + splat64(352u64);
								let t142: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
								let t143 = ldj_u64(|j| (t142[j] as *const u8) as *const u8);
								let t144: R<2> = lo(t143);
								let t145 = splat(384u32);
								let t146 = t145 + t144;
								t138 = bsl_r(t140, t146, t138);
							}
							t134 = bsl_r(t136, t138, t134);
						}
						x29 = t134;
						let t147 = splat(4u32);
						let t148 = x29 + t147;
						let t149: R<2> = lo(t148);
						let t150 = x11 + cat_w(t149, Z2);
						sta_u32(t150, t119, t0);
						x30 = 0u32;
						loop {
							if !(x30 < 4u32) { break; }
							let t151: R<2> = lo(x29);
							let t152 = x11 + cat_w(t151, Z2);
							let t153 = t152 + splat64(8u64);
							let t154 = t153 + splat64(2u32.wrapping_mul(x30) as u64);
							let t155 = splat(0u16 as u32);
							sta_u16(t154, t119, t155);
							let t156 = x30;
							x30 = x30.wrapping_add(1u32);
						}
						let t157 = x29 + t74;
						let t158: R<2> = lo(t157);
						let t159 = x11 + cat_w(t158, Z2);
						sta_u32(t159, t119, t2);
						let t160 = splat(28u32);
						let t161 = x29 + t160;
						let t162: R<2> = lo(t161);
						let t163 = x11 + cat_w(t162, Z2);
						sta_u32(t163, t119, t0);
						x31 = 0u32;
						loop {
							if !(x31 < 8u32) { break; }
							let t164 = x19 + x21;
							let t165 = i8d908a059a286033(l, lid0, t119, x10, x17, x18, t164, x31);
							let t166 = i8d908a059a286033(l, lid0, t119, x10, x17, x18, x19, x31);
							let t167 = t165 - t166;
							let t168 = splat(32u32);
							let t169 = x29 + t168;
							let t170 = splat(4u32.wrapping_mul(x31));
							let t171 = t169 + t170;
							let t172: R<2> = lo(t171);
							let t173 = x11 + cat_w(t172, Z2);
							sta_u32(t173, t119, t167);
							let t174 = x31;
							x31 = x31.wrapping_add(1u32);
						}
						let t175: R<2> = lo(x29);
						let t176 = x11 + cat_w(t175, Z2);
						sta_u32(t176, t119, x22);
						let t177 = t119 & x28;
						{
							let t178 = splat(x23);
							let t179 = x29 + t178;
							let t180 = splat(384u32);
							let t181 = t179 - t180;
							let t182 = x11 + splat64(352u64);
							let t183: [usize; 8] = core::array::from_fn(|j| t21[j].wrapping_add(352u64 as u64 as usize));
							let t184 = cat_w(lo(t181), Z2);
							sta_u64(t182, t177, t184);
						}
						let t185 = ceq_r(x24, t72);
						let t186 = t119 & t185;
						{
							if9361c2061f3f1df(l, lid0, t186, x11, x29);
						}
						x19 = x19 + x21;
					}
					let t187 = t62 & live;
					let t188 = x20;
					x20 = x20.wrapping_add(1u32);
					t62 = t62 & live;
				}
			}
		}
	}
}

/// `rr_entry`.
pub(super) unsafe fn i9731fee4d57ff013(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	let t1 = i949d3491b2778615(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	let t2 = splat(4u32);
	let t3 = t2 * t1;
	let t4 = splat(336u32);
	let t5 = t4 + t3;
	let t6: R<2> = lo(t5);
	let t7 = (*x0)[3] + cat_w(t6, Z2);
	res = lda_u32(t7, live);
	return res;
}

/// `clif_rows_at`.
pub(super) unsafe fn i975b86c3626207bb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32) -> R<4> {
	let mut x6: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = Z2;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t0 = x4 + splat64(8u64);
	let t1 = x0 + t0;
	x7 = lda_u32(t1, live);
	let t2 = splat(x6);
	x8 = if0453ac4a31baddb(l, lid0, live, x0, x4, t2);
	x9 = idfe89e68de9b5423(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `merge_segments_inner`.
pub(super) unsafe fn i975c9302c08a59e1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		ie004701db6246789(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x9);
	}
}

/// `claim`.
pub(super) unsafe fn i9768c76b245be2e4(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x5 + x3;
		let t3 = splat(1u32);
		let t4 = t2 - t3;
		let t5 = x3 - t3;
		let t6 = !t5;
		x6 = t4 & t6;
		let t7: R<2> = lo(x6);
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t7, Z2) + cat_w(t8, Z2);
		let t10 = i232d6db3e563b71e(l, lid0, t0, arg5, x1, t9);
		let t11 = !t10;
		let t12 = t0 & t11;
		{
			let t13 = splat(4294967295u32);
			res = bsl_r(t12, t13, res);
			live = live & !t12;
		}
		let t14 = t0 & live;
		if any(&t14) {
			let t15 = x6 + x2;
			let t16 = splat64(x4 as usize as u64);
			x7 = ife9d57c6dc79fc4e(l, lid0, t14, t16, x5, t15);
			let t17 = ceq_r(x7, x5);
			let t18 = t14 & t17;
			{
				res = bsl_r(t18, x6, res);
				live = live & !t18;
			}
			let t19 = t14 & live;
			if any(&t19) {
				x5 = x7;
			}
		}
		let t20 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `sk_varint`.
pub(super) unsafe fn i98c6d415438699b0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut x1 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x1 = t0;
	x2 = 0u32;
	't1: loop {
		if !(x2 < 64u32) { break; }
		x3 = i3e4ad8d6b67ffdc0(l, lid0, live, x0b, x0i);
		let t2 = splat(127u32);
		let t3 = x3 & t2;
		let t4: R<2> = lo(t3);
		let t5 = shl64(cat_w(t4, Z2), (x2 as u64) as u32);
		x1 = x1 | t5;
		let t6 = splat(128u32);
		let t7 = x3 & t6;
		let t8 = Z2;
		let t9 = ceq_r(t7, t8);
		let t10 = t9 & live;
		if any(&t10) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	let t11 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t12 = iota(x0i);
	let t13 = words2(t12);
	stj_u8(live, t11, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t13[j] as usize * 24));
	res = t0;
	return res;
}

/// `consolidate_digests_items_n`.
pub(super) unsafe fn i98fbb176ef503a09(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = i64061235876550ca(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		let t16 = splat(64u32);
		let t17 = t15 + t16;
		let t18 = splat(1u32);
		let t19 = t17 - t18;
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t20, t11);
	}
	res = t11;
	return res;
}

/// `src_rank`.
pub(super) unsafe fn i9a0deed17082de96(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(!63u32);
	x3 = x2 & t0;
	let t1 = splat(64u32);
	let t2 = x3 + t1;
	let t3 = clt_r(t2, x1);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = x3 + t1;
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		let t9 = clt_r(x6, x4);
		t8 = t8 & t9;
		if !any(&t8) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = t8 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = ief4c7ec2dfb79888(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = Z2;
		let t15 = t8 & t12;
		let t16 = t8 & !t12;
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = Z2;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = x5 + t14;
		x5 = bsl_r(t8, t19, x5);
		let t20 = t8 & live;
		let t21 = splat(1u32);
		let t22 = x6 + t21;
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn i9af5b71340ae90ad(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3b: *const u8, x3i: u32, x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i9768c76b245be2e4(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<2> = lo(t13);
			let t15 = x0 + cat_w(t14, Z2);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo(x8);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<2> = lo(t38);
		let t40 = x0 + cat_w(t39, Z2);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i66a0ee5af13893a2(l, lid0, live, x6);
		let t45 = iota(x3i);
		let t46: R<2> = R(core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(24))));
		let t47: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(24))));
		let t48 = cat_w(lo(t46), lo(t47));
		let t49 = splat64(x3b as usize as u64) + t48;
		let t50 = cat_w(lo(t49), hi(t49));
		ica2fa6d4920ed212(l, lid0, live, x0, t42, t43, t50, x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t51 = splat(72u32);
		let t52 = x8 + t51;
		let t53 = x8 + t4;
		let t54 = x4 * t2;
		let t55 = t53 + t54;
		i17dea64837486ef8(l, lid0, live, x0, t52, t55, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `order_passes_inner`.
pub(super) unsafe fn i9b082ec88b4786d0(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = i42e1195c32c9c696(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t15, 128);
		let t17 = id76e30b9d388995e(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t18 = i6f3daec9ceb0a251(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t14);
		let t20 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t19, 128);
		i61d3482d9f230065(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11, t16, x11, t17, t18, t20, x9);
	}
}

/// `text_len`.
pub(super) unsafe fn i9b1778253d5b0ceb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i44c528bc40db4058(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `consolidate_rowsout_items_n`.
pub(super) unsafe fn i9bc2f81644afb5ca(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22: R<2>;
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words2(t16);
			let t25 = words2(t21);
			let mut t26 = [0u32; 8];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs2(t26);
		} else {
			t22 = i82ac3939e193989a(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i9d21ad827c5e558c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = i0caef8937fbe1bc5(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `sk_sign`.
pub(super) unsafe fn i9d70ab63abee4082(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(1u32);
	let t1 = lo(x0) & t0;
	let t2 = eq64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1i32 as u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat((-1i32) as u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `sk_decode_cleared`.
pub(super) unsafe fn i9e521dba79f9ce3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = if45ac2c94d20cf75(l, lid0, live, x0, x1, x2, x3, 1i32 != 0);
	let t0 = !x4;
	let t1 = t0 & live;
	if any(&t1) {
		i6eb3ab090d767fc8(l, lid0, live, x0);
	}
	res = x4;
	return res;
}

/// `text_next`.
pub(super) unsafe fn i9e84467b374b4f2c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = x0 + splat64(12u64);
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = live & t4;
	{
		let t6 = Z2;
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = t9 + t11;
		sta_u32(x1, live, t12);
		let t13: R<2> = lo(t10);
		let t14 = t8 + cat_w(t13, Z2);
		x3 = lda_u8(t14, live);
		let t15 = x0 + splat64(16u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t17[r])));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = t18 | t20;
		let t22 = live & t21;
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = Z2;
			let t26 = t22 & t24;
			let t27 = t22 & !t24;
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = Z2;
				let t31 = t27 & t29;
				let t32 = t27 & !t29;
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = Z2;
					let t37 = t32 & t35;
					let t38 = t32 & !t35;
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = x0 + splat64(12u64);
				let t46: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = t43 & t48;
				t41 = t41 & t49;
				if !any(&t41) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = t52 + t11;
				sta_u32(x1, t41, t54);
				let t55: R<2> = lo(t53);
				let t56 = t51 + cat_w(t55, Z2);
				let t57 = lda_u8(t56, t41);
				let t58: R<2> = R(core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t59 = t50 | t58;
				sta_u32(x2, t41, t59);
				let t60 = t41 & live;
				let t61 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = live & !t22;
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = x0 + splat64(12u64);
			let t64: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(12u64 as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = live & t66;
			if any(&t67) {
				let t68 = ib02b39ae344eb726(l, lid0, t67, t19, x2);
				res = bsl_r(t67, t68, res);
				live = live & !t67;
			}
			if any(&live) {
				let t69 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t70 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t71 = t70;
				let t72 = t70 + t11;
				sta_u32(x1, live, t72);
				let t73: R<2> = lo(t71);
				let t74 = t69 + cat_w(t73, Z2);
				x6 = lda_u8(t74, live);
				let t75 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t76: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t75[r])));
				let t77: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t76[r])));
				let t78: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t77[r])));
				let t79: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t78[r])));
				let t80: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t79[r])));
				let t81: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t80[r])));
				let t82 = t81;
				't83: {
					let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], Z))));
					if any(&t84) {
						let t85 = splat(34u32);
						let t86 = ib02b39ae344eb726(l, lid0, t84, t85, x2);
						res = bsl_r(t84, t86, res);
						live = live & !t84;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(1)))));
					if any(&t87) {
						let t88 = ib02b39ae344eb726(l, lid0, t87, t19, x2);
						res = bsl_r(t87, t88, res);
						live = live & !t87;
					}
					let t89: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(2)))));
					if any(&t89) {
						let t90 = splat(10u32);
						let t91 = ib02b39ae344eb726(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = live & !t89;
					}
					let t92: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(3)))));
					if any(&t92) {
						let t93 = splat(9u32);
						let t94 = ib02b39ae344eb726(l, lid0, t92, t93, x2);
						res = bsl_r(t92, t94, res);
						live = live & !t92;
					}
					let t95: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(4)))));
					if any(&t95) {
						let t96 = splat(13u32);
						let t97 = ib02b39ae344eb726(l, lid0, t95, t96, x2);
						res = bsl_r(t95, t97, res);
						live = live & !t95;
					}
					let t98: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(5)))));
					if any(&t98) {
						let t99 = ic6b45d82dc822698(l, lid0, t98, x0, x1);
						x7 = bsl_r(t98, t99, x7);
						let t100 = splat(4294967295u32);
						let t101 = ceq_r(x7, t100);
						let mut t102 = Z2;
						let t103 = t98 & t101;
						let t104 = t98 & !t101;
						{
							t102 = bsl_r(t103, t100, t102);
						}
						if any(&t104) {
							let t105: R<2>;
							let t106 = bits(&t104);
							if t106.count_ones() <= 2 {
								let t107 = words2(x7);
								let t108 = words4(x2);
								let mut t109 = [0u32; 8];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = splat(t107[j]);
									let t112 = i3fafef5e32233440(l, lid0, splat(u32::MAX), t111, ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8);
									t109[j] = vgetq_lane_u32::<0>(t112[0]);
								}
								t105 = regs2(t109);
							} else {
								t105 = ib02b39ae344eb726(l, lid0, t104, x7, x2);
							}
							t102 = bsl_r(t104, t105, t102);
						}
						res = bsl_r(t98, t102, res);
						live = live & !t98;
					}
					let t113: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(6)))));
					if any(&t113) {
						let t114 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t115 = t114;
						let t116 = t114 - t11;
						sta_u32(x1, t113, t116);
						let t117 = ib02b39ae344eb726(l, lid0, t113, t19, x2);
						res = bsl_r(t113, t117, res);
						live = live & !t113;
					}
				}
			}
		}
	}
	res
}

/// `text_ascii`.
pub(super) unsafe fn ia06205cb649db67e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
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
		let t9 = t2 & t8;
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = live & !t9;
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
		live = live & !live;
	}
	res
}

/// `desc_row`.
pub(super) unsafe fn ia1d78e6de763232e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	let t4 = splat64(0u64);
	x4 = t4;
	x5 = x2;
	loop {
		let t5 = lt64(x4, x5);
		let t6 = t5 & live;
		if !any(&t6) { break; }
		let t7 = x4 + x5;
		let t8 = splat(2u32);
		let (mut t9xl, mut t9xh, mut t9yl, mut t9yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t9xl.as_mut_ptr().add(0), t7[0]); vst1q_u32(t9xh.as_mut_ptr().add(0), t7[2]); vst1q_u32(t9yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t9yh.as_mut_ptr().add(0), Z);
		vst1q_u32(t9xl.as_mut_ptr().add(4), t7[1]); vst1q_u32(t9xh.as_mut_ptr().add(4), t7[3]); vst1q_u32(t9yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t9yh.as_mut_ptr().add(4), Z);
		for j in 0..8 { let q = (((t9xh[j] as u64) << 32 | t9xl[j] as u64) as u64).checked_div(((t9yh[j] as u64) << 32 | t9yl[j] as u64) as u64).unwrap_or(0) as u64; t9xl[j] = q as u32; t9xh[j] = (q >> 32) as u32; }
		let t10: R<2> = R([vld1q_u32(t9xl.as_ptr().add(0)), vld1q_u32(t9xl.as_ptr().add(4))]);
		let t11: R<2> = R([vld1q_u32(t9xh.as_ptr().add(0)), vld1q_u32(t9xh.as_ptr().add(4))]);
		x6 = cat_w(t10, t11);
		let t12 = x6 * splat64(32u64);
		let t13 = x3 + t12;
		let t14 = lda_u32(t13, live);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if any(&t16) {
			x4 = x6 + splat64(1u64);
		} else {
			x5 = x6;
		}
	}
	let t17 = lt64(x4, x2);
	let t18 = x4 * splat64(32u64);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21 = ceq_r(t20, x1);
	let t22 = t17 & t21;
	let mut t23 = Z4;
	let t24 = live & t22;
	let t25 = live & !t22;
	{
		let t26 = x4 * splat64(32u64);
		let t27 = x3 + t26;
		t23 = bsl_w(t24, t27, t23);
	}
	{
		t23 = bsl_w(t25, t4, t23);
	}
	res = t23;
	return res;
}

/// `rr_next`.
pub(super) unsafe fn ia1df1b55f1f20b3b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	x3 = iedf631575d1eea6a(l, lid0, live, t1, t2, x2);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	let t5 = x0 + splat64(32u64);
	let t6 = iedf631575d1eea6a(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `clif_rows_get`.
pub(super) unsafe fn ia2cf3bede5999061(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let [mut x5, mut x6, mut x7] = [Z2; 3];
	let [mut x4, mut x8, mut x9] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = x4 + splat64(8u64);
	let t2 = x0 + t1;
	x7 = lda_u32(t2, live);
	x8 = if0453ac4a31baddb(l, lid0, live, x0, x4, x6);
	x9 = i17ddb2e0468f3019(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

