//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_group`.
pub(super) unsafe fn i0ed9ddef87f247ff(l: &Launch, lid0: u32, x0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, shared: *const u8, shared_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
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
	let [mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z2; 27];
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
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i344396918038568c(l, lid0, x0, t0.as_ptr());
	let t6 = i344396918038568c(l, lid0, x0, t1.as_ptr());
	let t7: u32;
	if x12 {
		let t8 = iota(0u32);
		let t9 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t8, 24);
		let t10 = words2(t9);
		t7 = { let j = 0usize; t10[j] };
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t11 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t12 = splat(if x13 { u32::MAX } else { 0 });
		if !(x13) {
			let mut t13 = splat(if x12 { u32::MAX } else { 0 });
			if (x12) {
				let t14 = iota(0u32);
				let t15 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t14, 24);
				t13 = R(core::array::from_fn(|r| vceqzq_u32(t15[r])));
			}
			t12 = t13;
		}
		t11 = t12;
	}
	let mut t16 = Z2;
	let t17 = !t11;
	if any(&t11) {
		let t18 = iota(0u32);
		let t19 = ix_on(t11, t18);
		let t20 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t19, 24);
		t16 = bsl_r(t11, t20, t16);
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
		let t25 = ld_u8((t5.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t24, 24);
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
		x24 = i3f64e4a1d8fed0e0(l, lid0, splat(u32::MAX), x0, t5.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: R<2> = t31;
		if any(&t31) {
			let t33 = if6e74f825b474255(l, lid0, t31, x0, arg2, x2, x24, &mut x23);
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
		x24 = i3f64e4a1d8fed0e0(l, lid0, t39, x0, t5.as_ptr() as *const u8, 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = t39 & t44;
		let mut t46: R<2> = t44;
		if any(&t45) {
			let t47 = if6e74f825b474255(l, lid0, t45, x0, arg2, x2, x24, &mut x23);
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
		let t60 = t6.as_ptr() as *const u8;
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i7c874ea45b282d04(l, lid0, t57, x0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(0i32 as u32);
		let t64 = ceq_r(x27, t63);
		let t65 = t57 & t64;
		if any(&t65) {
			t59 = t59 | t65;
		}
		let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r])));
		if any(&t66) {
			let t67: u32;
			if x13 {
				t67 = 1u32;
			} else {
				t67 = 0u32;
			}
			let t68 = splat(t67);
			let t69 = x21 + t68;
			x21 = bsl_r(t66, t69, x21);
			let t70 = x18 & t66;
			if any(&t70) {
				let t71 = if9e0a4bc9f2a6bd5(l, lid0, t66, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t63, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
				let t72 = x20 + t71;
				x20 = bsl_r(t66, t72, x20);
			}
		}
		let t73 = t57 & live;
		let t74 = splat(x7);
		let t75 = x25 + t74;
		x25 = bsl_r(t73, t75, x25);
	}
	let t76 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x20, x6, x7, shared);
	x20 = splat(t76);
	let t77 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x21, x6, x7, shared);
	x21 = splat(t77);
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t78 = ceq_r(t56, t26);
		let t79 = live & t78;
		{
			let t80: R<2>;
			if x12 {
				let t81 = splat64(x3 as usize as u64);
				t80 = i40237ba8c1f6ecbd(l, lid0, t79, t81, x20);
			} else {
				t80 = splat(4294967295u32);
			}
			let t82 = bits(&t79);
			if t82 != 0 {
			    let j = 31 - t82.leading_zeros() as usize;
			    (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t80)[j]);
			}
			let t83: R<2>;
			if x13 {
				let t84 = splat64(x5 as usize as u64);
				t83 = i40237ba8c1f6ecbd(l, lid0, t79, t84, x21);
			} else {
				t83 = splat(4294967295u32);
			}
			let t85 = bits(&t79);
			if t85 != 0 {
			    let j = 31 - t85.leading_zeros() as usize;
			    (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t83)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x28 = (shared_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (shared_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t86 = splat(4294967295u32);
		x35 = t86;
		let t87 = iota(x34);
		let t88 = splat(x16);
		let t89 = clt_r(t87, t88);
		let mut t90 = Z2;
		let t91 = !t89;
		if any(&t89) {
			let t92 = i3f64e4a1d8fed0e0(l, lid0, t89, x0, t5.as_ptr() as *const u8, 0u32, t87);
			t90 = bsl_r(t89, t92, t90);
		}
		{
			t90 = bsl_r(t91, t86, t90);
		}
		x36 = t90;
		let t93 = cne_r(x36, t86);
		let mut t94 = Z2;
		let t95 = !t93;
		if any(&t93) {
			let t96 = if6e74f825b474255(l, lid0, t93, x0, arg2, x2, x36, &mut x35);
			t94 = bsl_r(t93, t96, t94);
		}
		{
			let t97 = splat(0i32 as u32);
			t94 = bsl_r(t95, t97, t94);
		}
		x37 = t94;
		let t98 = splat(0i32 as u32);
		let t99 = cne_r(x37, t98);
		let mut t100 = Z2;
		let t101 = !t99;
		{
			let t102 = splat(1u32);
			t100 = bsl_r(t99, t102, t100);
		}
		{
			t100 = bsl_r(t101, t26, t100);
		}
		let t103 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t100, x6, x7, shared);
		let t104 = iota(0u32);
		x38_0 = ld_u32((t103.as_ptr() as *const u8) as *const u8, t104, 8);
		x38_4 = ld_u32((t103.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t105 = cne_r(x37, t98);
		let t106 = splat(x19);
		let t107 = ceq_r(x37, t106);
		let t108 = t105 & t107;
		let mut t109 = Z2;
		let t110 = !t108;
		{
			let t111 = splat(1u32);
			t109 = bsl_r(t108, t111, t109);
		}
		{
			t109 = bsl_r(t110, t26, t109);
		}
		let t112 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t109, x6, x7, shared);
		x39_0 = ld_u32((t112.as_ptr() as *const u8) as *const u8, t104, 8);
		x39_4 = ld_u32((t112.as_ptr() as *const u8).wrapping_add(4) as *const u8, t104, 8);
		let t113 = cne_r(x37, t98);
		let t114 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t115 = t113 & t114;
		if any(&t115) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t116 = splat(x28);
				let t117 = t116 + x30;
				let t118 = t117 + x38_0;
				let t119 = splat(x40);
				let t120 = i2b13f9cbe198b186(l, lid0, t115, x0, x35, x36, t119);
				let t121 = bits(&t115);
				if t121.count_ones() <= 2 {
					let t122 = words2(t118);
					let t123 = words4(t120);
					let mut t124 = t121;
					while t124 != 0 {
						let j = t124.trailing_zeros() as usize;
						t124 &= t124 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t122[j], x40, ((t123[8 + j] as u64) << 32 | t123[j] as u64) as i64);
					}
				} else {
					let t125 = splat64(x3 as usize as u64);
					let t126 = splat(x40);
					i82f47eb9807485e2(l, lid0, t115, t125, t118, t126, t120);
				}
				let t127 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t128 = splat(x28);
			let t129 = t128 + x30;
			let t130 = t129 + x38_0;
			let t131 = splat64(x3 as usize as u64);
			ia2da64bf9e5a3141(l, lid0, t115, t131, t130, x37);
		}
		let t132 = cne_r(x37, t98);
		let t133 = splat(x19);
		let t134 = ceq_r(x37, t133);
		let t135 = t132 & t134;
		if any(&t135) {
			let t136 = x31 + x39_0;
			let t137 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t138 = i2b13f9cbe198b186(l, lid0, t135, x0, x35, x36, t137);
			let t139 = bits(&t135);
			if t139.count_ones() <= 2 {
				let t140 = words2(t136);
				let t141 = words4(t138);
				let mut t142 = t139;
				while t142 != 0 {
					let j = t142.trailing_zeros() as usize;
					t142 &= t142 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x4, t140[j], ((t141[8 + j] as u64) << 32 | t141[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, t135, x4, t136, t138);
			}
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t143 = splat(x41);
		let t144 = clt_r(t143, x17);
		if !any(&t144) { break; }
		x42 = splat64(0i64 as u64);
		let t145 = iota(x6.wrapping_add(x41));
		let t146 = splat(u32::MAX);
		let t147 = t6.as_ptr() as *const u8;
		let t148 = t1.as_ptr();
		let t149 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i7c874ea45b282d04(l, lid0, t146, x0, t147, 0u32, t148, t149, t145, &mut x42);
		let t150 = splat(1i32 as u32);
		let t151 = ceq_r(x43, t150);
		let t152: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t151[r])));
		let t153 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t154 = cne_r(t152, t153);
		let mut t155 = Z2;
		let t156 = !t154;
		{
			t155 = bsl_r(t154, t150, t155);
		}
		{
			let t157 = splat((-1i32) as u32);
			t155 = bsl_r(t156, t157, t155);
		}
		x44 = t155;
		let t158 = splat(0i32 as u32);
		let t159 = cne_r(x43, t158);
		let t160 = x18 & t159;
		let mut t161 = Z2;
		let t162 = !t160;
		if any(&t160) {
			let t163 = i5625fb7caf57ec6c(l, lid0, t160, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, 0u64 as u64 as usize as *const u8, t26, x19);
			t161 = bsl_r(t160, t163, t161);
		}
		{
			t161 = bsl_r(t162, t26, t161);
		}
		x45 = t161;
		let t164 = cne_r(x43, t158);
		let t165: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t164[r])));
		let mut t166 = Z2;
		let t167 = !t165;
		{
			let t168 = splat(1u32);
			t166 = bsl_r(t165, t168, t166);
		}
		{
			t166 = bsl_r(t167, t26, t166);
		}
		let t169 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t166, x6, x7, shared);
		let t170 = iota(0u32);
		x46_0 = ld_u32((t169.as_ptr() as *const u8) as *const u8, t170, 8);
		x46_4 = ld_u32((t169.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t171 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), x45, x6, x7, shared);
		x47_0 = ld_u32((t171.as_ptr() as *const u8) as *const u8, t170, 8);
		x47_4 = ld_u32((t171.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t172 = splat(x19);
		let t173 = ceq_r(x44, t172);
		let mut t174 = Z2;
		let t175 = !t173;
		{
			t174 = bsl_r(t173, x45, t174);
		}
		{
			t174 = bsl_r(t175, t26, t174);
		}
		let t176 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t174, x6, x7, shared);
		x48_0 = ld_u32((t176.as_ptr() as *const u8) as *const u8, t170, 8);
		x48_4 = ld_u32((t176.as_ptr() as *const u8).wrapping_add(4) as *const u8, t170, 8);
		let t177 = cne_r(x43, t158);
		let t178: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t177[r])));
		let t179 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t180 = t178 & t179;
		{
			let t181 = splat(x29);
			let t182 = t181 + x32;
			let t183 = t182 + x46_0;
			let t184 = bits(&t180);
			if t184.count_ones() <= 2 {
				let t185 = words2(t183);
				let t186 = words4(x42);
				let mut t187 = t184;
				while t187 != 0 {
					let j = t187.trailing_zeros() as usize;
					t187 &= t187 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t185[j], 0u32, ((t186[8 + j] as u64) << 32 | t186[j] as u64) as i64);
				}
			} else {
				let t188 = splat64(x5 as usize as u64);
				i82f47eb9807485e2(l, lid0, t180, t188, t183, t26, x42);
			}
			let t189 = splat(x29);
			let t190 = t189 + x32;
			let t191 = t190 + x46_0;
			let t192 = splat64(x5 as usize as u64);
			ia2da64bf9e5a3141(l, lid0, t180, t192, t191, x43);
		}
		let t193 = cne_r(x45, t26);
		if any(&t193) {
			let t194: *const u8;
			if ((x28) != (4294967295u32)) {
				t194 = x3;
			} else {
				t194 = 0u64 as u64 as usize as *const u8;
			}
			let t195 = splat(x28);
			let t196 = t195 + x30;
			let t197 = t196 + x47_0;
			let t198 = x31 + x48_0;
			let t199 = i5625fb7caf57ec6c(l, lid0, t193, x0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t194, t197, x4, t198, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t200 = i4b53f68289ef5c42(l, lid0, x4, x31, x6, x7, shared);
}

/// `phase_ixmarks`.
pub(super) unsafe fn i0ee6942409955b14(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 472);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 472);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i188bcfe8cc51045a(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = id8bd3836257e5e22(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 472);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 472);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 472);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 472);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(472))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(472))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = id8772027bf00a1d9(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `st_side`.
#[inline]
pub(super) unsafe fn i0f1bf1c1546fc93c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `docs_module`.
pub(super) unsafe fn i0f38248479890c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `consolidate_sketch_items_n`.
pub(super) unsafe fn i0f414a7c2a1b770d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = ib8d61d524b324278(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i0f612c864f074189(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4 = ceq_r(x0, t3);
		let t5 = live & t4;
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = bsl_w(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8 = ceq_r(x0, t7);
			let t9 = live & t8;
			{
				let t10 = x1 & splat64(x3 as u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12 = ceq_r(x0, t11);
				let t13 = live & t12;
				{
					let t14 = x1 - x2;
					res = bsl_w(t13, t14, res);
					live = live & !t13;
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16 = ceq_r(x0, t15);
					let t17 = live & t16;
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = bsl_w(t17, t20, res);
						live = live & !t17;
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = bsl_w(live, t23, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `wave_head_count_items_n`.
#[inline]
pub(super) unsafe fn i0f9d610d3f7caa08(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `src_get`.
pub(super) unsafe fn i0f9ea253dcd96c4f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t1, 208);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t5, 208);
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
		let t16 = id3e70b601818e93f(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z4;
		let t18 = live & x4;
		let t19 = live & !x4;
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t20, 208);
			let t22 = i1298a264b7acbc02(l, lid0, t18, x0b, x0i, t21, x3, x2);
			t17 = bsl_w(t18, t22, t17);
		}
		if any(&t19) {
			let t23 = ib124984319f09d93(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = bsl_w(t19, t23, t17);
		}
		res = bsl_w(live, t17, res);
		live = live & !live;
	}
	res
}

/// `merge_enc_items_n`.
pub(super) unsafe fn i0fa1ec94768f789b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_88: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ie27c81ffc5e4013b(l, lid0, live, x0, x1, x2, 0i32 != 0);
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = ic5c5ee0475732fa7(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_88 = (t5.as_ptr().wrapping_add(88) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_88);
	}
	res = t7;
	return res;
}

/// `wv_crows`.
pub(super) unsafe fn i0fa3f854973ec0ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(2u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z2);
	let t9 = t0 * x1;
	let t10 = splat(1u32);
	let t11 = t9 + t10;
	let t12 = t0 * t11;
	let t13 = t5 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18 = live & t17;
	{
		let t19 = Z2;
		res = bsl_r(t18, t19, res);
		live = live & !t18;
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, t10, t21);
		}
		{
			let t24 = Z2;
			t21 = bsl_r(t23, t24, t21);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t10, t26);
		}
		{
			let t29 = Z2;
			t26 = bsl_r(t28, t29, t26);
		}
		let t30 = t21 + t26;
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `wv_cell`.
pub(super) unsafe fn i1054e3d944f18884(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<2>, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x5, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x2, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(6u32);
		let t4 = ceq_r(x3, t3);
		let t5 = live & t4;
		{
			let t6 = x1 + splat64(16u64);
			let t7 = lda_u64(t6, t5);
			let t8 = splat(1u32);
			let t9 = ceq_r(x5, t8);
			let mut t10 = Z2;
			let t11 = t5 & t9;
			let t12 = t5 & !t9;
			{
				let t13 = splat(320u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				let t14 = splat(324u32);
				t10 = bsl_r(t12, t14, t10);
			}
			let t15: R<2> = lo(t10);
			let t16 = t7 + cat_w(t15, Z2);
			let t17 = lda_u32(t16, t5);
			let t18 = cat_w(lo(t17), Z2);
			res = bsl_w(t5, t18, res);
			live = live & !t5;
		}
		if any(&live) {
			let t19 = splat(1u32);
			let t20 = cle_r(x3, t19);
			let t21 = splat(2u32);
			let t22 = ceq_r(x5, t21);
			let t23 = t20 & t22;
			let t24 = live & t23;
			if any(&t24) {
				let t25: R<2>;
				let t26 = bits(&t24);
				if t26.count_ones() <= 2 {
					let t27 = words4(x1);
					let t28 = words2(x4);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = vgetq_lane_u32::<0>(t31[0]);
					}
					t25 = regs2(t29);
				} else {
					t25 = icb4d0604e86c9b86(l, lid0, t24, x1, x4);
				}
				let t32 = splat(4u32);
				let t33 = t32 * t25;
				let t34 = splat(576u32);
				let t35 = t34 + t33;
				let t36 = ix_on(t24, t35);
				let t37 = ld_u32(x0 as *const u8, t36, 1);
				let t38 = cat_w(lo(t37), Z2);
				res = bsl_w(t24, t38, res);
				live = live & !t24;
			}
			if any(&live) {
				let t39 = ceq_r(x3, t0);
				let t40 = splat(3u32);
				let t41 = ceq_r(x5, t40);
				let t42 = t39 & t41;
				let t43 = live & t42;
				if any(&t43) {
					let t44 = x1 + splat64(8u64);
					let t45 = lda_u64(t44, t43);
					let t46 = x1 + splat64(32u64);
					let t47 = x1 + splat64(8u64);
					let t48 = lda_u64(t47, t43);
					let t49: R<2>;
					let t50 = bits(&t43);
					if t50.count_ones() <= 2 {
						let t51 = words4(t45);
						let t52 = words4(t46);
						let t53 = words4(t48);
						let t54 = words2(x4);
						let mut t55 = [0u32; 8];
						let mut t56 = t50;
						while t56 != 0 {
							let j = t56.trailing_zeros() as usize;
							t56 &= t56 - 1;
							let t57 = i5fdd9a208a527fee(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as usize as *const u8, t54[j]);
							t55[j] = vgetq_lane_u32::<0>(t57[0]);
						}
						t49 = regs2(t55);
					} else {
						t49 = i90f42f751b201633(l, lid0, t43, t45, t46, t48, x4);
					}
					let t58 = cat_w(lo(t49), Z2);
					res = bsl_w(t43, t58, res);
					live = live & !t43;
				}
				if any(&live) {
					let t59 = ceq_r(x3, t0);
					let t60 = splat(4u32);
					let t61 = ceq_r(x5, t60);
					let t62 = t59 & t61;
					let t63 = live & t62;
					if any(&t63) {
						let t64 = x1 + splat64(8u64);
						let t65 = lda_u64(t64, t63);
						let t66 = x1 + splat64(32u64);
						let t67 = x1 + splat64(8u64);
						let t68 = lda_u64(t67, t63);
						let t69: R<2>;
						let t70 = bits(&t63);
						if t70.count_ones() <= 2 {
							let t71 = words4(t65);
							let t72 = words4(t66);
							let t73 = words4(t68);
							let t74 = words2(x4);
							let mut t75 = [0u32; 8];
							let mut t76 = t70;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = i89ecdd1e5da931ef(l, lid0, splat(u32::MAX), ((t71[8 + j] as u64) << 32 | t71[j] as u64) as usize as *const u8, ((t72[8 + j] as u64) << 32 | t72[j] as u64) as u64 as usize as *const u8, ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j]);
								t75[j] = vgetq_lane_u32::<0>(t77[0]);
							}
							t69 = regs2(t75);
						} else {
							t69 = i530db00bece45f47(l, lid0, t63, t65, t66, t68, x4);
						}
						let t78 = cat_w(lo(t69), Z2);
						res = bsl_w(t63, t78, res);
						live = live & !t63;
					}
					if any(&live) {
						let t79 = ceq_r(x3, t21);
						let t80 = ceq_r(x3, t40);
						let t81 = t79 | t80;
						let t82 = ceq_r(x5, t19);
						let t83 = t81 & t82;
						let t84 = live & t83;
						if any(&t84) {
							let t85: R<2>;
							let t86 = bits(&t84);
							if t86.count_ones() <= 2 {
								let t87 = words4(x1);
								let t88 = words2(x4);
								let mut t89 = [0u32; 8];
								let mut t90 = t86;
								while t90 != 0 {
									let j = t90.trailing_zeros() as usize;
									t90 &= t90 - 1;
									let t91 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j]);
									t89[j] = vgetq_lane_u32::<0>(t91[0]);
								}
								t85 = regs2(t89);
							} else {
								t85 = ic310a2dfe5f706f2(l, lid0, t84, x1, x4);
							}
							x6 = t85;
							let t92 = splat(4294967295u32);
							let t93 = ceq_r(x6, t92);
							let mut t94 = Z4;
							let t95 = t84 & t93;
							let t96 = t84 & !t93;
							{
								let t97 = splat64(((-1i32) as i64) as u64);
								t94 = bsl_w(t95, t97, t94);
							}
							{
								let t98 = cat_w(lo(x6), Z2);
								t94 = bsl_w(t96, t98, t94);
							}
							res = bsl_w(t84, t94, res);
							live = live & !t84;
						}
						if any(&live) {
							let t99 = ceq_r(x3, t21);
							let t100 = ceq_r(x5, t21);
							let t101 = t99 & t100;
							let t102 = live & t101;
							if any(&t102) {
								let t103: R<2>;
								let t104 = bits(&t102);
								if t104.count_ones() <= 2 {
									let t105 = words4(x1);
									let t106 = words2(x4);
									let mut t107 = [0u32; 8];
									let mut t108 = t104;
									while t108 != 0 {
										let j = t108.trailing_zeros() as usize;
										t108 &= t108 - 1;
										let t109 = i32e2c8b767796e8d(l, lid0, splat(u32::MAX), ((t105[8 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j]);
										t107[j] = vgetq_lane_u32::<0>(t109[0]);
									}
									t103 = regs2(t107);
								} else {
									t103 = i34579723de235c53(l, lid0, t102, x1, x4);
								}
								let t110 = splat(111u32);
								let t111 = t110 + t103;
								let t112 = t60 * t111;
								let t113 = splat(576u32);
								let t114 = t113 + t112;
								let t115 = ix_on(t102, t114);
								let t116 = ld_u32(x0 as *const u8, t115, 1);
								let t117 = cat_w(lo(t116), Z2);
								res = bsl_w(t102, t117, res);
								live = live & !t102;
							}
							if any(&live) {
								let t118 = ceq_r(x3, t40);
								let t119 = ceq_r(x5, t40);
								let t120 = t118 & t119;
								let t121 = live & t120;
								if any(&t121) {
									let t122: R<2>;
									let t123 = bits(&t121);
									if t123.count_ones() <= 2 {
										let t124 = words4(x1);
										let t125 = words2(x4);
										let mut t126 = [0u32; 8];
										let mut t127 = t123;
										while t127 != 0 {
											let j = t127.trailing_zeros() as usize;
											t127 &= t127 - 1;
											let t128 = i2a29073c356d3a68(l, lid0, splat(u32::MAX), ((t124[8 + j] as u64) << 32 | t124[j] as u64) as usize as *const u8, t125[j]);
											t126[j] = vgetq_lane_u32::<0>(t128[0]);
										}
										t122 = regs2(t126);
									} else {
										t122 = ic310a2dfe5f706f2(l, lid0, t121, x1, x4);
									}
									x7 = t122;
									let t129 = splat(4294967295u32);
									let t130 = ceq_r(x7, t129);
									let mut t131 = Z4;
									let t132 = t121 & t130;
									let t133 = t121 & !t130;
									{
										let t134 = splat64(((-1i32) as i64) as u64);
										t131 = bsl_w(t132, t134, t131);
									}
									if any(&t133) {
										let t135: R<4>;
										let t136 = bits(&t133);
										if t136.count_ones() <= 2 {
											let t137 = words4(x1);
											let t138 = words2(x7);
											let t139 = words2(x4);
											let mut t140 = [0u32; 16];
											let mut t141 = t136;
											while t141 != 0 {
												let j = t141.trailing_zeros() as usize;
												t141 &= t141 - 1;
												let t142 = if144a67911611a8c(l, lid0, splat(u32::MAX), ((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8, t138[j], t139[j]);
												t140[j] = vgetq_lane_u32::<0>(t142[0]);
												t140[8 + j] = vgetq_lane_u32::<0>(t142[2]);
											}
											t135 = regs4(t140);
										} else {
											t135 = iceec65d8e458f02f(l, lid0, t133, x1, x7, x4);
										}
										t131 = bsl_w(t133, t135, t131);
									}
									res = bsl_w(t121, t131, res);
									live = live & !t121;
								}
								if any(&live) {
									let t143 = ceq_r(x3, t60);
									let t144 = ceq_r(x5, t21);
									let t145 = t143 & t144;
									let t146 = live & t145;
									if any(&t146) {
										let t147: R<2>;
										let t148 = bits(&t146);
										if t148.count_ones() <= 2 {
											let t149 = words4(x1);
											let t150 = words2(x4);
											let mut t151 = [0u32; 8];
											let mut t152 = t148;
											while t152 != 0 {
												let j = t152.trailing_zeros() as usize;
												t152 &= t152 - 1;
												let t153 = i70eaec09a0f80a70(l, lid0, splat(u32::MAX), ((t149[8 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
												t151[j] = t153;
											}
											t147 = regs2(t151);
										} else {
											t147 = i39548da37fca9810(l, lid0, t146, x1, x4);
										}
										let t154 = cat_w(lo(t147), Z2);
										res = bsl_w(t146, t154, res);
										live = live & !t146;
									}
									if any(&live) {
										let t155 = splat(5u32);
										let t156 = ceq_r(x3, t155);
										let t157 = ceq_r(x5, t21);
										let t158 = t156 & t157;
										let t159 = live & t158;
										if any(&t159) {
											x8 = splat64(0i64 as u64);
											let t160 = i1dc5c459407e1b9f(l, lid0, t159, x1, x4, &mut x8);
											let t161 = t159 & t160;
											{
												res = bsl_w(t161, x8, res);
												live = live & !t161;
											}
											let t162 = t159 & live;
											if any(&t162) {
												let t163: R<2>;
												let t164 = bits(&t162);
												if t164.count_ones() <= 2 {
													let t165 = words4(x1);
													let t166 = words2(x4);
													let mut t167 = [0u32; 8];
													let mut t168 = t164;
													while t168 != 0 {
														let j = t168.trailing_zeros() as usize;
														t168 &= t168 - 1;
														let t169 = i4cc6d9b977b01ede(l, lid0, splat(u32::MAX), ((t165[8 + j] as u64) << 32 | t165[j] as u64) as usize as *const u8, t166[j]);
														t167[j] = t169;
													}
													t163 = regs2(t167);
												} else {
													t163 = i407c215275aceecd(l, lid0, t162, x1, x4);
												}
												let t170 = cat_w(lo(t163), Z2);
												res = bsl_w(t162, t170, res);
												live = live & !t162;
											}
										}
										if any(&live) {
											let t171 = cat_w(lo(x4), Z2);
											res = bsl_w(live, t171, res);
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

/// `doc_of`.
pub(super) unsafe fn i1067075585380cd5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg1: *const u8, arg2: *const u8) -> [u8; 168] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut x3_24: u64 = 0;
	let mut live = k;
	let mut res: [u8; 168] = [0u8; 168];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	x3_24 = (arg2.wrapping_add(24) as *const u64).read_unaligned();
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if229e26828adcf7e(l, lid0, live, x0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i323be7dac61bcedc(l, lid0, live, t0, x3_0, t1, x3_16, x3_24, t2, t3);
	res = (t4.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `wv_refuse`.
#[inline]
pub(super) unsafe fn i10913eb7e59903ec(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(324u64);
	let t1 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x2))));
	(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x2);
}

/// `wave_seed_seed_items_inner`.
pub(super) unsafe fn i10b392521384f17e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i5b137d304374a4cc(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i5b137d304374a4cc(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `runs_net`.
#[inline]
pub(super) unsafe fn i112c079a76b89b28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = ic972f38fd6cce83b(l, lid0, live, x0, t0);
	return res;
}

/// `claim`.
pub(super) unsafe fn i112efd64e3ee41a7(l: &Launch, lid0: u32, k: R<2>, arg5: *const u8, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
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
		let t10 = i2157be426e72becd(l, lid0, t0, arg5, x1, t9);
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
			x7 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t14)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 8>(x4 as usize), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x5)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t15)))));
			let t16 = ceq_r(x7, x5);
			let t17 = t14 & t16;
			{
				res = bsl_r(t17, x6, res);
				live = live & !t17;
			}
			let t18 = t14 & live;
			if any(&t18) {
				x5 = x7;
			}
		}
		let t19 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn i1138100ff4ca0f4d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t1)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x0)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(x1))));
	}
}

/// `ix_place_pass`.
pub(super) unsafe fn i113a2dbbc424aa5c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0 = splat(4u32);
	let t1 = t0 * x7;
	let t2 = x8 + t1;
	let t3: R<2> = lo(t2);
	let t4 = x3 + cat_w(t3, Z2);
	let t5 = lda_u32(t4, live);
	let t6 = x1 + splat64(x2 as u64);
	let t7 = lda_u32(t6, live);
	let t8 = idc5565a16b2a2c63(l, lid0, live, x0b, x0i, x3, x8, x6, t7, x7);
	let t9 = t0 * t8;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t5);
}

/// `sk_group_emit`.
pub(super) unsafe fn i1149b336f9c135bc(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, shared: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 10];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = ceq_r(t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[r])));
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<2>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = regs2(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12 = clt_r(t10, t11);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14 = vmovl_u8(vld1_u8(t13.add(0)));
			let t15: R<2> = R([vmovl_u16(vget_low_u16(t14)), vmovl_u16(vget_high_u16(t14))]);
			let t16 = splat(x2);
			let t17 = t16 + x7;
			let t18 = t17 + t10;
			let t19 = words2(t18);
			stjf_u8(t15, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t20 = live;
		loop {
			let t21 = iota(x8);
			let t22 = splat(256u32);
			let t23 = clt_r(t21, t22);
			t20 = t20 & t23;
			if !any(&t20) { break; }
			let t24 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t25: R<2>;
			if all(&t20) {
				let t26 = vmovl_u8(vld1_u8(t24.add(0)));
				t25 = R([vmovl_u16(vget_low_u16(t26)), vmovl_u16(vget_high_u16(t26))]);
			} else {
				let t27 = ix_on(t20, t21);
				t25 = ld_u8(x0.wrapping_add(80usize) as *const u8, t27, 1);
			}
			let t28 = splat(x2);
			let t29 = t28 + x7;
			let t30 = t29 + t21;
			let t31 = words2(t30);
			stj_u8(t20, t25, |j| (x1 as *mut u8).add(t31[j] as usize * 1));
			let t32 = t20 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t33 = splat(256u32);
	x7 = x7 + t33;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t34 = iota(x10);
		let t35 = clt_r(t34, t33);
		let mut t36 = Z4;
		let t37 = !t35;
		if any(&t35) {
			let mut t38: R<2>;
			if all(&t35) {
				let t39 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t38 = R([vld1q_u32(t39.add(0)), vld1q_u32(t39.add(4))]);
			} else {
				let t40 = ix_on(t35, t34);
				let t41 = x0.wrapping_add(336usize) as *const u32;
				let mut t42 = Z2;
				let t43 = words2(t40);
				t42 = ldj_u32(|j| t41.add(t43[j] as usize) as *const u8);
				t38 = t42;
			}
			let t44 = sx64(t38);
			let t45: R<4>;
			let t46 = bits(&t35);
			if t46.count_ones() <= 2 {
				let t47 = words4(t44);
				let mut t48 = [0u32; 16];
				let mut t49 = t46;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i421b93e78ad0d1d4(l, lid0, ((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64);
					let t51: u64 = t50;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t45 = regs4(t48);
			} else {
				t45 = i26baeda43a1752b9(l, lid0, t35, t44);
			}
			t36 = bsl_w(t35, t45, t36);
		}
		{
			let t52 = splat64(0u64);
			t36 = bsl_w(t37, t52, t36);
		}
		x11 = t36;
		let t53 = clt_r(t34, t33);
		let mut t54 = Z2;
		let t55 = !t53;
		if any(&t53) {
			let t56: R<2>;
			let t57 = bits(&t53);
			if t57.count_ones() <= 2 {
				let t58 = words4(x11);
				let mut t59 = [0u32; 8];
				let mut t60 = t57;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
					t59[j] = t61;
				}
				t56 = regs2(t59);
			} else {
				t56 = ie04de57c446abec7(l, lid0, t53, x11);
			}
			t54 = bsl_r(t53, t56, t54);
		}
		{
			t54 = bsl_r(t55, t2, t54);
		}
		let t62 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t54, x3, x4, shared);
		let t63 = iota(0u32);
		x12_0 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 8);
		x12_4 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(4) as *const u8, t63, 8);
		let t64 = clt_r(t34, t33);
		let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t64[r])));
		{
			let t66 = splat(x2);
			let t67 = t66 + x7;
			let t68 = t67 + x12_0;
			let t69: R<2>;
			let t70 = bits(&t65);
			if t70.count_ones() <= 2 {
				let t71 = words2(t68);
				let t72 = words4(x11);
				let mut t73 = [0u32; 8];
				let mut t74 = t70;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = ic5de1b2bef998174(l, lid0, x1, t71[j], (t72[8 + j] as u64) << 32 | t72[j] as u64);
					t73[j] = t75;
				}
				t69 = regs2(t73);
			} else {
				t69 = i6bfa34284e90deaa(l, lid0, t65, x1, t68, x11);
			}
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t76: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t77 = i421b93e78ad0d1d4(l, lid0, t76);
			let t78 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t77);
			let t79: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t80 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t79);
			x14 = x14.wrapping_add(t78.wrapping_add(t80));
			let t81 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t82 = ceq_r(t1, t2);
		let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t82[r])));
		{
			let t84 = splat(x2);
			let t85 = t84 + x7;
			let t86: R<2>;
			let t87 = bits(&t83);
			let t88 = words2(t85);
			let mut t89 = [0u32; 8];
			let mut t90 = t87;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = ic5de1b2bef998174(l, lid0, x1, t88[j], x13 as u64);
				t89[j] = t91;
			}
			t86 = regs2(t89);
			x16 = t86;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t92: R<4>;
				let t93 = bits(&t83);
				let mut t94 = [0u32; 16];
				let mut t95 = t93;
				while t95 != 0 {
					let j = t95.trailing_zeros() as usize;
					t95 &= t95 - 1;
					let t96: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t97 = i421b93e78ad0d1d4(l, lid0, t96);
					let t98: u64 = t97;
					t94[j] = t98 as u32;
					t94[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t94);
				let t99: R<2>;
				let t100 = bits(&t83);
				let t101 = words2(x16);
				let t102 = words4(t92);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = ic5de1b2bef998174(l, lid0, x1, t101[j], (t102[8 + j] as u64) << 32 | t102[j] as u64);
					t103[j] = t105;
				}
				t99 = regs2(t103);
				let t106: R<2>;
				let t107 = bits(&t83);
				let t108 = words2(t99);
				let mut t109 = [0u32; 8];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t112 = ic5de1b2bef998174(l, lid0, x1, t108[j], t111);
					t109[j] = t112;
				}
				t106 = regs2(t109);
				x16 = t106;
				let t113 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t114 = splat(x14);
		res = x7 + t114;
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t115 = iota(x20);
			let t116 = splat(x18);
			let t117 = clt_r(t115, t116);
			if !all(&t117) { break; }
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t119 = ne64(t118, splat64((-1i64) as u64));
			let t120 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t121 = lt64s(splat64(0i64 as u64), t120);
			let t122 = t119 & t121;
			let mut t123 = Z2;
			let t124 = !t122;
			{
				let t125 = splat(1u32);
				t123 = bsl_r(t122, t125, t123);
			}
			{
				t123 = bsl_r(t124, t2, t123);
			}
			x19 = x19 + t123;
			x20 = x20.wrapping_add(x4);
		}
		let mut t126 = live;
		loop {
			let t127 = iota(x20);
			let t128 = splat(x18);
			let t129 = clt_r(t127, t128);
			t126 = t126 & t129;
			if !any(&t126) { break; }
			let t130 = bits(&t126);
			if t130.count_ones() <= 2 {
				let mut t131 = t130;
				while t131 != 0 {
					let j = t131.trailing_zeros() as usize;
					t131 &= t131 - 1;
					let t132 = words2(x19);
					let mut x19_j: u32 = t132[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t133: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t133 {
							t133 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t134: u32;
						if t133 {
							t134 = 1u32;
						} else {
							t134 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t134);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t135 = words2(x19);
					t135[j] = x19_j as u32;
					x19 = regs2(t135);
				}
				break;
			}
			let t136 = ix_on(t126, t127);
			let t137 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t136, 16);
			let t138 = ne64(t137, splat64((-1i64) as u64));
			let t139 = ix_on(t126, t127);
			let t140 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t139, 16);
			let t141 = lt64s(splat64(0i64 as u64), t140);
			let t142 = t138 & t141;
			let mut t143 = Z2;
			let t144 = t126 & t142;
			let t145 = t126 & !t142;
			{
				let t146 = splat(1u32);
				t143 = bsl_r(t144, t146, t143);
			}
			{
				t143 = bsl_r(t145, t2, t143);
			}
			let t147 = x19 + t143;
			x19 = bsl_r(t126, t147, x19);
			let t148 = t126 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t149 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x19, x3, x4, shared);
		x19 = splat(t149);
		let t150 = ceq_r(t1, t2);
		let t151: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t150[r])));
		{
			let t152 = splat(x2);
			let t153 = t152 + x7;
			let t154: R<2>;
			let t155 = bits(&t151);
			let t156 = words2(t153);
			let t157 = words2(x19);
			let mut t158 = [0u32; 8];
			let mut t159 = t155;
			while t159 != 0 {
				let j = t159.trailing_zeros() as usize;
				t159 &= t159 - 1;
				let t160 = ic5de1b2bef998174(l, lid0, x1, t156[j], (t157[j] as usize).wrapping_mul(1) as u64);
				t158[j] = t160;
			}
			t154 = regs2(t158);
		}
		let t161 = cat_w(lo(x19), Z2);
		let t162 = ie04de57c446abec7(l, lid0, splat(u32::MAX), t161);
		x7 = x7 + t162;
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t163 = iota(x22);
			let t164 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t165 = ne64(t164, splat64((-1i64) as u64));
			let t166 = splat(x18);
			let t167 = clt_r(t163, t166);
			let t168 = t167 & t165;
			let t169 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t170 = lt64s(splat64(0i64 as u64), t169);
			x23 = t168 & t170;
			let mut t171 = Z2;
			let t172 = !x23;
			if any(&x23) {
				let t173 = ix_on(x23, t163);
				let t174 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t173, 16);
				let t175: R<2>;
				let t176 = bits(&x23);
				if t176.count_ones() <= 2 {
					let t177 = words4(t174);
					let mut t178 = [0u32; 8];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t177[8 + j] as u64) << 32 | t177[j] as u64);
						t178[j] = t180;
					}
					t175 = regs2(t178);
				} else {
					t175 = ie04de57c446abec7(l, lid0, x23, t174);
				}
				let t181 = ix_on(x23, t163);
				let t182 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t181, 16);
				let t183: R<2>;
				let t184 = bits(&x23);
				if t184.count_ones() <= 2 {
					let t185 = words4(t182);
					let mut t186 = [0u32; 8];
					let mut t187 = t184;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t185[8 + j] as u64) << 32 | t185[j] as u64);
						t186[j] = t188;
					}
					t183 = regs2(t186);
				} else {
					t183 = ie04de57c446abec7(l, lid0, x23, t182);
				}
				let t189 = t175 + t183;
				t171 = bsl_r(x23, t189, t171);
			}
			{
				t171 = bsl_r(t172, t2, t171);
			}
			let t190 = idb5e05d71bba5f16(l, lid0, splat(u32::MAX), t171, x3, x4, shared);
			let t191 = iota(0u32);
			x24_0 = ld_u32((t190.as_ptr() as *const u8) as *const u8, t191, 8);
			x24_4 = ld_u32((t190.as_ptr() as *const u8).wrapping_add(4) as *const u8, t191, 8);
			let t192: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[r])));
			if any(&t192) {
				let t193 = splat(x2);
				let t194 = t193 + x7;
				let t195 = t194 + x24_0;
				let t196 = ix_on(t192, t163);
				let t197 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t196, 16);
				let t198: R<2>;
				let t199 = bits(&t192);
				if t199.count_ones() <= 2 {
					let t200 = words2(t195);
					let t201 = words4(t197);
					let mut t202 = [0u32; 8];
					let mut t203 = t199;
					while t203 != 0 {
						let j = t203.trailing_zeros() as usize;
						t203 &= t203 - 1;
						let t204 = ic5de1b2bef998174(l, lid0, x1, t200[j], (t201[8 + j] as u64) << 32 | t201[j] as u64);
						t202[j] = t204;
					}
					t198 = regs2(t202);
				} else {
					t198 = i6bfa34284e90deaa(l, lid0, t192, x1, t195, t197);
				}
				let t205 = ix_on(t192, t163);
				let t206 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t205, 16);
				let t207: R<2>;
				let t208 = bits(&t192);
				if t208.count_ones() <= 2 {
					let t209 = words2(t198);
					let t210 = words4(t206);
					let mut t211 = [0u32; 8];
					let mut t212 = t208;
					while t212 != 0 {
						let j = t212.trailing_zeros() as usize;
						t212 &= t212 - 1;
						let t213 = ic5de1b2bef998174(l, lid0, x1, t209[j], (t210[8 + j] as u64) << 32 | t210[j] as u64);
						t211[j] = t213;
					}
					t207 = regs2(t211);
				} else {
					t207 = i6bfa34284e90deaa(l, lid0, t192, x1, t198, t206);
				}
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t214: *const u8;
	if x25 {
		t214 = x0.wrapping_add(2384usize);
	} else {
		t214 = x0.wrapping_add(51536usize);
	}
	x26 = t214;
	let t215: u32;
	if x25 {
		t215 = 4096u32;
	} else {
		t215 = 8192u32;
	}
	x27 = t215;
	x28 = t2;
	x29 = x3;
	loop {
		let t216 = iota(x29);
		let t217 = splat(x27);
		let t218 = clt_r(t216, t217);
		if !all(&t218) { break; }
		let t219 = (x26 as *const u32).add(x29 as usize);
		let t220: R<2> = R([vld1q_u32(t219.add(0)), vld1q_u32(t219.add(4))]);
		let t221 = cne_r(t220, t2);
		let mut t222 = Z2;
		let t223 = !t221;
		{
			let t224 = splat(1u32);
			t222 = bsl_r(t221, t224, t222);
		}
		{
			t222 = bsl_r(t223, t2, t222);
		}
		x28 = x28 + t222;
		x29 = x29.wrapping_add(x4);
	}
	let mut t225 = live;
	loop {
		let t226 = iota(x29);
		let t227 = splat(x27);
		let t228 = clt_r(t226, t227);
		t225 = t225 & t228;
		if !any(&t225) { break; }
		let t229 = bits(&t225);
		if t229.count_ones() <= 2 {
			let mut t230 = t229;
			while t230 != 0 {
				let j = t230.trailing_zeros() as usize;
				t230 &= t230 - 1;
				let t231 = words2(x28);
				let mut x28_j: u32 = t231[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t232: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t232 = 1u32;
					} else {
						t232 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t232);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t233 = words2(x28);
				t233[j] = x28_j as u32;
				x28 = regs2(t233);
			}
			break;
		}
		let mut t234: R<2>;
		if all(&t225) {
			let t235 = (x26 as *const u32).add(x29 as usize);
			t234 = R([vld1q_u32(t235.add(0)), vld1q_u32(t235.add(4))]);
		} else {
			let t236 = ix_on(t225, t226);
			let t237 = x26 as *const u32;
			let mut t238 = Z2;
			let t239 = words2(t236);
			t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
			t234 = t238;
		}
		let t240 = cne_r(t234, t2);
		let mut t241 = Z2;
		let t242 = t225 & t240;
		let t243 = t225 & !t240;
		{
			let t244 = splat(1u32);
			t241 = bsl_r(t242, t244, t241);
		}
		{
			t241 = bsl_r(t243, t2, t241);
		}
		let t245 = x28 + t241;
		x28 = bsl_r(t225, t245, x28);
		let t246 = t225 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t247 = i2a34cd348d0cbfa9(l, lid0, splat(u32::MAX), x28, x3, x4, shared);
	x28 = splat(t247);
	let t248 = ceq_r(t1, t2);
	let t249: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t248[r])));
	{
		let t250 = splat(x2);
		let t251 = t250 + x7;
		let t252: R<2>;
		let t253 = bits(&t249);
		let t254 = words2(t251);
		let t255 = words2(x28);
		let mut t256 = [0u32; 8];
		let mut t257 = t253;
		while t257 != 0 {
			let j = t257.trailing_zeros() as usize;
			t257 &= t257 - 1;
			let t258 = ic5de1b2bef998174(l, lid0, x1, t254[j], (t255[j] as usize).wrapping_mul(1) as u64);
			t256[j] = t258;
		}
		t252 = regs2(t256);
		x30 = t252;
		if x25 {
			let t259: R<4>;
			let t260 = bits(&t249);
			let mut t261 = [0u32; 16];
			let mut t262 = t260;
			while t262 != 0 {
				let j = t262.trailing_zeros() as usize;
				t262 &= t262 - 1;
				let t263 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t264: u64 = t263;
				t261[j] = t264 as u32;
				t261[8 + j] = (t264 >> 32) as u32;
			}
			t259 = regs4(t261);
			let t265: R<2>;
			let t266 = bits(&t249);
			let t267 = words2(x30);
			let t268 = words4(t259);
			let mut t269 = [0u32; 8];
			let mut t270 = t266;
			while t270 != 0 {
				let j = t270.trailing_zeros() as usize;
				t270 &= t270 - 1;
				let t271 = ic5de1b2bef998174(l, lid0, x1, t267[j], (t268[8 + j] as u64) << 32 | t268[j] as u64);
				t269[j] = t271;
			}
			t265 = regs2(t269);
		}
	}
	let t272 = cat_w(lo(x28), Z2);
	let t273 = ie04de57c446abec7(l, lid0, splat(u32::MAX), t272);
	let t274: u32;
	if x25 {
		let t275 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t274 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t275);
	} else {
		t274 = 0u32;
	}
	let t276 = splat(t274);
	let t277 = t273 + t276;
	x7 = x7 + t277;
	res = icea440b8b343527c(l, lid0, x26, x27, x1, x2, x7, x3, x4, shared);
	return res;
}

/// `text_byte`.
pub(super) unsafe fn i11b8325c5fb3d92e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5 = ceq_r(t2, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7: R<2>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = ia0f9cb3cdefeafbd(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = regs2(t9);
		} else {
			t7 = i8a8aea47fe3e60f1(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words2(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z2;
		let t16 = words2(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19 = ceq_r(t18, t15);
		let t20 = t6 & t19;
		{
			let t21 = splat((-1i32) as u32);
			res = bsl_r(t20, t21, res);
			live = live & !t20;
		}
		let t22 = t6 & live;
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26 = ceq_r(t24, t25);
			let t27 = t22 & t26;
			{
				let t28 = splat((-2i32) as u32);
				res = bsl_r(t27, t28, res);
				live = live & !t27;
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35 = t32 + t34;
		let t36 = words2(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38 = t37 * t33;
		let t39: R<2> = R(core::array::from_fn(|r| vshlq_u32(t30[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[r], vdupq_n_u32(31)))))));
		let t40 = splat(255u32);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `wave_join_write_items_n`.
#[inline]
pub(super) unsafe fn i11d24e6fb9d5f9a6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if229e26828adcf7e(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `ch_item_head`.
#[inline]
pub(super) unsafe fn i11e4c49613bc6079(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(((x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned().wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i1201bf5f485bf381(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i068131c3cb8c4781(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i122a0df87fb6863f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 352]; 8] {
	let mut x4 = [[0u8; 352]; 8];
	let mut live = k;
	let mut res: [[u8; 352]; 8] = [[0u8; 352]; 8];
	if !any(&live) { return res; }
	let t0 = ie75c1d7bbd14542e(l, lid0, live, x0b, x0i, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `stats_of`.
pub(super) unsafe fn i1284ed023317f823(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 280] {
	let mut x2 = [0u8; 280];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 280] = [0u8; 280];
	if !any(&live) { return res; }
	x3 = ib8d61d524b324278(l, lid0, live, x0);
	let t0 = i231f1096972af44b(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 240); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iab27b13fd62717fc(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 280]).read_unaligned();
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i1298a264b7acbc02(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iaaa38908ba3179f8(l, lid0, live, x0b, x0i, x1, x2);
	let t1 = i93a7bb696c1d1335(l, lid0, live, x0b, x0i, t0);
	res = ib124984319f09d93(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `rr_counted`.
pub(super) unsafe fn i129c2c408ae6394c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ic7eb50bf3034b773(l, lid0, live, x0, x1);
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
				let t8 = ic94014b60cd41b88(l, lid0, splat(u32::MAX), x0, x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = regs2(t6);
		} else {
			t4 = ic94014b60cd41b88(l, lid0, t2, x0, x1);
		}
		let t9 = splat(51u32);
		let t10 = clt_r(t4, t9);
		t3 = bsl_r(t2, t10, t3);
	}
	res = t3;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn i12fd51943a0dfa6b(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		let t4 = live & t3;
		{
			live = live & !t4;
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i7d8a7bb2f68accfe(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<2>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = regs2(t10);
					t7 = !t8;
				}
				x32 = t7;
				let t13 = x32 & live;
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z2;
				let t15 = live & x32;
				let t16 = live & !x32;
				if any(&t15) {
					let t17: R<2>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = iacdf5f0959f402b1(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = regs2(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = iacdf5f0959f402b1(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = bsl_r(t15, t17, t14);
				}
				{
					t14 = bsl_r(t16, t2, t14);
				}
				let t31 = bits(&live);
				let t32 = words2(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `consolidate_pscan_inner`.
pub(super) unsafe fn i130a11b37de6b83c(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, shared: *const u8, shared_x28: *const u8, x29: u32, x30: u32, x31: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: bool = false;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: *const u8 = core::ptr::null();
	let mut x40: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i65583c3ee345b74b(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x33 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x29);
	if ((x33) == (4294967295u32)) {
		return;
	}
	x34 = i4c2ae06c35142095(l, lid0, arg5, ph, x33);
	arg1 = arg1.wrapping_add(((x33.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x33.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x33.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x35 = x29.wrapping_sub(x34);
	if (((x30) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x30) as u64) || ((0u32) as u64) > ((x30) as u64 + 7))) {
	} else {
		let t1 = iota(x30);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let mut t5 = splat(if x35 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x35) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t6: R<2>;
				let t7 = bits(&t4);
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t8[j] = if t10 { u32::MAX } else { 0 };
				}
				t6 = regs2(t8);
				t5 = t6;
			}
			let mut t11 = Z2;
			let t12 = t4 & t5;
			let t13 = t4 & !t5;
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t2, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x36 = (shared.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x36 {
		return;
	}
	let t16 = ie27c81ffc5e4013b(l, lid0, splat(u32::MAX), t0.as_ptr(), arg1, arg2, 1i32 != 0);
	let t17 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i8011cc25480912c7(l, lid0, splat(u32::MAX), t17, (t16.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x39 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = if229e26828adcf7e(l, lid0, splat(u32::MAX), t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t18.as_ptr());
	let t21 = ic5c5ee0475732fa7(l, lid0, splat(u32::MAX), t19, t16.as_ptr(), t20);
	i663df06b49119414(l, lid0, t18.as_ptr(), x39, x30, x31, shared, arg5);
	icfb74e5f058c1c75(l, lid0, t18.as_ptr(), t21.as_ptr(), x30, x31, shared_x28);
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

/// `atoms_find`.
pub(super) unsafe fn i132b44ac70fff378(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i9a19e449c4feb9f0(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = i1b3c3e18e5d09891(l, lid0, t31, x0, t34, x1);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `runs_index`.
pub(super) unsafe fn i13496f5531513be5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i8b959cdded47ac96(l, lid0, live, x0, x1);
	::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<8>(words2(live)));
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
		x8 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(t3)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t10)))));
		let t11 = Z2;
		let t12 = ceq_r(x8, t11);
		let t13 = t3 & t12;
		if any(&t13) {
			let t14: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t15: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t16 = cat_w(t14, t15);
			let t17 = x4 + t16;
			let t18 = splat(1u32);
			let t19 = x1 + t18;
			let t20 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_cas(::rerail_ukl_lanes::of_mask::<8>(words2(t13)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t17)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 8>(0u32), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t19)))));
			x8 = bsl_r(t13, t20, x8);
			let t21 = ceq_r(x8, t11);
			let t22 = t13 & t21;
			if any(&t22) {
				let t23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t22, t23, x7);
				t4 = t4 | t22;
			}
			let t24: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t13[r], live[r]), t4[r]), t6[r])));
			if any(&t24) {
				let t25 = splat(4294967295u32);
				let t26 = ceq_r(x8, t25);
				let t27 = t24 & t26;
				if any(&t27) {
					t6 = t6 | t27;
				}
			}
		}
		let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t28) {
			::rerail_ukl_lanes::lib_ukl::ukl_share_fence(::rerail_ukl_lanes::of_mask::<8>(words2(t28)));
			let t29 = splat(1u32);
			let t30 = x8 - t29;
			let t31: R<2>;
			let t32 = bits(&t28);
			if t32.count_ones() <= 2 {
				let t33 = words4(x0);
				let t34 = words2(t30);
				let t35 = words2(x1);
				let mut t36 = [0u32; 8];
				let mut t37 = t32;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t34[j], t35[j]);
					t36[j] = if t38 { u32::MAX } else { 0 };
				}
				t31 = regs2(t36);
			} else {
				t31 = ib31cdc434f95ab52(l, lid0, t28, x0, t30, x1);
			}
			let t39 = t28 & t31;
			if any(&t39) {
				t4 = t4 | t39;
			}
			let t40: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t28[r], live[r]), t4[r]), t6[r])));
			if any(&t40) {
				let t41 = x6 + t29;
				let t42 = t41 & x5;
				x6 = bsl_r(t40, t42, x6);
			}
		}
		let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t44 = x0 + splat64(608u64);
	let t45 = lda_u64(t44, live);
	let t46 = splat(4u32);
	let t47 = t46 * x1;
	let t48: R<2> = lo(t47);
	let t49 = t45 + cat_w(t48, Z2);
	let t50 = x0 + t49;
	sta_u32(t50, live, x6);
	let t51 = live & x7;
	if any(&t51) {
		x9 = 0u32;
		let t52: R<2>;
		let t53 = bits(&t51);
		if t53.count_ones() <= 2 {
			let t54 = words4(x0);
			let mut t55 = [0u32; 8];
			let mut t56 = t53;
			while t56 != 0 {
				let j = t56.trailing_zeros() as usize;
				t56 &= t56 - 1;
				let t57 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8);
				t55[j] = t57;
			}
			t52 = regs2(t55);
		} else {
			t52 = i61236e0dd72aa90f(l, lid0, t51, x0);
		}
		x10 = t52;
		loop {
			let t58 = splat(x9);
			let t59 = clt_r(t58, x10);
			let t60 = t59 & t51;
			if !any(&t60) { break; }
			let mut t61 = Z2;
			let t62 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t62, t51);
			let t63 = eq64(x11, splat64(0u64));
			let t64 = t63 & t51;
			if any(&t64) {
				t61 = t61 | t51;
			}
			let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t61[r])));
			if any(&t65) {
				let t66 = x0 + x11;
				let t67: R<4>;
				let t68 = bits(&t65);
				if t68.count_ones() <= 2 {
					let t69 = words4(x0);
					let t70 = words2(x1);
					let mut t71 = [0u32; 16];
					let mut t72 = t68;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t69[8 + j] as u64) << 32 | t69[j] as u64) as usize as *const u8, t70[j], x9);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t67 = regs4(t71);
				} else {
					let t75 = splat(x9);
					t67 = i1c5ec8f209decd30(l, lid0, t65, x0, x1, t75);
				}
				let t76: R<2>;
				let t77 = bits(&t65);
				if t77.count_ones() <= 2 {
					let t78 = words4(t67);
					let t79 = words2(x5);
					let mut t80 = [0u32; 8];
					let mut t81 = t77;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t78[8 + j] as u64) << 32 | t78[j] as u64) as i64, t79[j]);
						t80[j] = t82;
					}
					t76 = regs2(t80);
				} else {
					t76 = i6d69a71eb8b38c81(l, lid0, t65, t67, x5);
				}
				let t83: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t76[r])));
				let t84: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t76[r])));
				let t85 = cat_w(t83, t84);
				let t86 = t66 + t85;
				let t87 = splat(1u32);
				let t88 = x1 + t87;
				x12 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_exchange(::rerail_ukl_lanes::of_mask::<8>(words2(t65)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t86)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t88)))));
				let t89: R<4>;
				let t90 = bits(&t65);
				if t90.count_ones() <= 2 {
					let t91 = words4(x11);
					let t92 = words2(x5);
					let mut t93 = [0u32; 16];
					let mut t94 = t90;
					while t94 != 0 {
						let j = t94.trailing_zeros() as usize;
						t94 &= t94 - 1;
						let t95 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t91[8 + j] as u64) << 32 | t91[j] as u64, t92[j]);
						let t96: u64 = t95;
						t93[j] = t96 as u32;
						t93[8 + j] = (t96 >> 32) as u32;
					}
					t89 = regs4(t93);
				} else {
					t89 = ib9319917d47ffa77(l, lid0, t65, x11, x5);
				}
				let t97 = t46 * x1;
				let t98: R<2> = lo(t97);
				let t99 = t89 + cat_w(t98, Z2);
				let t100 = x0 + t99;
				sta_u32(t100, t65, x12);
			}
			let t101 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t102 = splat(0i32 as u32);
	let t103: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t102[r]))));
	let t104 = t103 & live;
	if any(&t104) {
		x13 = 0u32;
		x14 = i61236e0dd72aa90f(l, lid0, live, x0);
		loop {
			let t105 = splat(x13);
			let t106 = clt_r(t105, x14);
			let t107 = t106 & live;
			if !any(&t107) { break; }
			let t108 = splat(x13);
			x15 = i1c5ec8f209decd30(l, lid0, live, x0, x1, t108);
			let t109 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t110 = lda_u8(t109, live);
			let t111 = splat(1u32);
			x16 = ceq_r(t110, t111);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t112 = Z2;
			let t113 = live & x16;
			let t114 = live & !x16;
			{
				let t115: R<2> = lo(x17);
				t112 = bsl_r(t113, t115, t112);
			}
			{
				let t116: R<2> = lo(x15);
				let t117 = splat(2147483648u32);
				let t118 = t116 ^ t117;
				t112 = bsl_r(t114, t118, t112);
			}
			x18 = t112;
			let mut t119 = Z2;
			let t120 = live & x16;
			let t121 = live & !x16;
			{
				let t122 = shr64(x17, 32u64 as u32);
				let t123: R<2> = lo(t122);
				t119 = bsl_r(t120, t123, t119);
			}
			{
				let t124 = Z2;
				t119 = bsl_r(t121, t124, t119);
			}
			x19 = t119;
			let t125 = x0 + splat64(776u64);
			x20 = t125 + splat64(16u32.wrapping_mul(x13) as u64);
			let t126 = addrs_w(x20, live);
			let t127 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x20)))));
			let t128 = clt_r(x18, t127);
			let t129 = live & t128;
			{
				let t130 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<8>(words2(t129)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(x20)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x18)))));
			}
			let t131 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t132: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t133 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t131)))));
			let t134 = cgt_r(x18, t133);
			let t135 = live & t134;
			{
				let t136 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t137: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t138 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t135)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t136)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x18)))));
			}
			let t139 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t140: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t141 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t139)))));
			let t142 = clt_r(x19, t141);
			let t143 = live & t142;
			{
				let t144 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t145: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t146 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_min(::rerail_ukl_lanes::of_mask::<8>(words2(t143)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t144)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x19)))));
			}
			let t147 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t148: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t149 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t147)))));
			let t150 = cgt_r(x19, t149);
			let t151 = live & t150;
			{
				let t152 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t153: [usize; 8] = core::array::from_fn(|j| t126[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t154 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_max(::rerail_ukl_lanes::of_mask::<8>(words2(t151)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t152)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x19)))));
			}
			let t155 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t156 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t157: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t158: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t159 = cat_w(t157, t158);
	let t160 = t156 + t159;
	x21 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t160)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x2)))));
	let t161 = ceq_r(x21, t102);
	let t162 = cne_r(x2, t102);
	let t163 = t161 & t162;
	let mut t164 = Z2;
	let t165 = live & t163;
	let t166 = live & !t163;
	{
		let t167 = splat(1i32 as u32);
		t164 = bsl_r(t165, t167, t164);
	}
	{
		t164 = bsl_r(t166, t102, t164);
	}
	let t168 = cne_r(x21, t102);
	let t169 = x21 + x2;
	let t170 = ceq_r(t169, t102);
	let t171 = t168 & t170;
	let mut t172 = Z2;
	let t173 = live & t171;
	let t174 = live & !t171;
	{
		let t175 = splat(1i32 as u32);
		t172 = bsl_r(t173, t175, t172);
	}
	{
		t172 = bsl_r(t174, t102, t172);
	}
	x22 = t164 - t172;
	let t176 = cne_r(x22, t102);
	let t177 = live & t176;
	{
		let t178 = x0 + splat64(644u64);
		let t179 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(t177)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t178)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(x22)))));
	}
	let t180 = sx64(x2);
	x23 = x3 * t180;
	let t181 = x0 + splat64(636u64);
	let t182: R<2> = lo(x23);
	x24 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t181)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t182)))));
	let t183: R<2> = lo(x23);
	let t184 = x24 + t183;
	let t185 = clt_r(t184, x24);
	let mut t186 = Z2;
	let t187 = live & t185;
	let t188 = live & !t185;
	{
		let t189 = splat(1u32);
		t186 = bsl_r(t187, t189, t186);
	}
	{
		let t190 = Z2;
		t186 = bsl_r(t188, t190, t186);
	}
	x25 = t186;
	let t191 = x0 + splat64(640u64);
	let t192 = shr64(x23, 32u64 as u32);
	let t193: R<2> = lo(t192);
	let t194 = t193 + x25;
	let t195 = regs2(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_add(::rerail_ukl_lanes::of_mask::<8>(words2(live)), ::rerail_ukl_lanes::of64::<usize, 8>(core::mem::transmute::<R<4>, [[u32; 8]; 2]>(t191)), ::rerail_ukl_lanes::of32::<u32, 8>(words2(t194)))));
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

/// `clif_f17_end_of`.
#[inline]
pub(super) unsafe fn i138d435422b58c71(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<4>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i61c408285e2dac91(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = i23aaab161648d3ce(l, lid0, live, x0, &mut (*x1), x2, x3, t0);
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

/// `enc_sampled`.
pub(super) unsafe fn i13dbfe7e789db3a0(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < x0) { break; }
		let t0 = i5448c2ef59dd0f74(l, lid0, live, x2.wrapping_add(256u32), x0);
		x1 = x1.wrapping_add(t0.wrapping_sub(x2));
		x2 = x2.wrapping_add(2048u32);
	}
	res = x1;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn i140b4a27b2d941c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = iba0984d9d19021d1(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i19f7e5894b078bf6(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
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
			let t9 = ied230829170eb083(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = ied230829170eb083(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ied230829170eb083(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ied230829170eb083(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i19f7e5894b078bf6(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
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

