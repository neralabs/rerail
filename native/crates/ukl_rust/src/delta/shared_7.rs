//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `semi_group`.
pub(super) unsafe fn i5570900bd051db77(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: R<4>, x4: R<4>, x5: R<4>, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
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
		x24 = i0fd9ac52df8aaf1f(l, lid0, splat(u32::MAX), arg0, t6.as_ptr() as *const u8, 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: R<2> = t31;
		if any(&t31) {
			let t33 = i0a5120203f8a5629(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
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
		let t43: R<2>;
		let t44 = bits(&t39);
		if t44.count_ones() <= 2 {
			let mut t45 = [0u32; 8];
			let mut t46 = t44;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t48 = splat(x22.wrapping_add(j as u32));
				let t49 = i14375ac8b7703f7c(l, lid0, splat(u32::MAX), arg0, t47, t48);
				t45[j] = vgetq_lane_u32::<0>(t49[0]);
			}
			t43 = regs2(t45);
		} else {
			t43 = i0fd9ac52df8aaf1f(l, lid0, t39, arg0, t6.as_ptr() as *const u8, 0u32, t40);
		}
		x24 = t43;
		let t50 = splat(4294967295u32);
		let t51 = cne_r(x24, t50);
		let t52 = t39 & t51;
		let mut t53: R<2> = t51;
		if any(&t52) {
			let t54 = i0a5120203f8a5629(l, lid0, t52, arg0, arg2, x2, x24, &mut x23);
			let t55 = splat(0i32 as u32);
			let t56 = cne_r(t54, t55);
			t53 = bsl_r(t52, t56, t53);
		}
		let mut t57 = Z2;
		let t58 = t39 & t53;
		let t59 = t39 & !t53;
		{
			let t60 = splat(1u32);
			t57 = bsl_r(t58, t60, t57);
		}
		{
			t57 = bsl_r(t59, t26, t57);
		}
		let t61 = x20 + t57;
		x20 = bsl_r(t39, t61, x20);
		let t62 = t39 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t63 = iota(x6);
	x25 = t63;
	let mut t64 = live;
	loop {
		let t65 = clt_r(x25, x17);
		t64 = t64 & t65;
		if !any(&t64) { break; }
		let mut t66 = Z2;
		let t67 = t7.as_ptr() as *const u8;
		let t68 = t1.as_ptr();
		let t69 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = i9cdfedbf7b60428a(l, lid0, t64, arg0, t67, 0u32, t68, t69, x25, &mut x26);
		let t70 = splat(0i32 as u32);
		let t71 = ceq_r(x27, t70);
		let t72 = t64 & t71;
		if any(&t72) {
			t66 = t66 | t72;
		}
		let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t66[r])));
		if any(&t73) {
			let mut t74 = Z2;
			let t75 = t73 & x13;
			let t76 = t73 & !x13;
			{
				let t77 = splat(1u32);
				t74 = bsl_r(t75, t77, t74);
			}
			{
				t74 = bsl_r(t76, t26, t74);
			}
			let t78 = x21 + t74;
			x21 = bsl_r(t73, t78, x21);
			let t79 = x18 & t73;
			if any(&t79) {
				let t80 = splat64(0u64);
				let t81 = i736a69975cc728f3(l, lid0, t73, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t70, 0u64 as u64 as usize as *const u8, t26, t80, t26, x19);
				let t82 = x20 + t81;
				x20 = bsl_r(t73, t82, x20);
			}
		}
		let t83 = t64 & live;
		let t84 = splat(x7);
		let t85 = x25 + t84;
		x25 = bsl_r(t83, t85, x25);
	}
	let t86 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t86);
	let t87 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t87);
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t88 = ceq_r(t63, t26);
		let t89 = live & t88;
		{
			let t90: R<2>;
			if x12 {
				t90 = i4f68bfb41868674e(l, lid0, t89, x3, x20);
			} else {
				t90 = splat(4294967295u32);
			}
			let t91 = bits(&t89);
			if t91 != 0 {
			    let j = 31 - t91.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t90)[j]);
			}
			let mut t92 = Z2;
			let t93 = t89 & x13;
			let t94 = t89 & !x13;
			if any(&t93) {
				let t95 = i4f68bfb41868674e(l, lid0, t93, x5, x21);
				t92 = bsl_r(t93, t95, t92);
			}
			{
				let t96 = splat(4294967295u32);
				t92 = bsl_r(t94, t96, t92);
			}
			let t97 = bits(&t89);
			if t97 != 0 {
			    let j = 31 - t97.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t92)[j]);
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
		let t98 = splat(4294967295u32);
		x35 = t98;
		let t99 = iota(x34);
		let t100 = splat(x16);
		let t101 = clt_r(t99, t100);
		let mut t102 = Z2;
		let t103 = !t101;
		if any(&t101) {
			let t104: R<2>;
			let t105 = bits(&t101);
			if t105.count_ones() <= 2 {
				let mut t106 = [0u32; 8];
				let mut t107 = t105;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					let t108: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t109 = splat(x34.wrapping_add(j as u32));
					let t110 = i14375ac8b7703f7c(l, lid0, splat(u32::MAX), arg0, t108, t109);
					t106[j] = vgetq_lane_u32::<0>(t110[0]);
				}
				t104 = regs2(t106);
			} else {
				t104 = i0fd9ac52df8aaf1f(l, lid0, t101, arg0, t6.as_ptr() as *const u8, 0u32, t99);
			}
			t102 = bsl_r(t101, t104, t102);
		}
		{
			t102 = bsl_r(t103, t98, t102);
		}
		x36 = t102;
		let t111 = cne_r(x36, t98);
		let mut t112 = Z2;
		let t113 = !t111;
		if any(&t111) {
			let t114 = i0a5120203f8a5629(l, lid0, t111, arg0, arg2, x2, x36, &mut x35);
			t112 = bsl_r(t111, t114, t112);
		}
		{
			let t115 = splat(0i32 as u32);
			t112 = bsl_r(t113, t115, t112);
		}
		x37 = t112;
		let t116 = splat(0i32 as u32);
		let t117 = cne_r(x37, t116);
		let mut t118 = Z2;
		let t119 = !t117;
		{
			let t120 = splat(1u32);
			t118 = bsl_r(t117, t120, t118);
		}
		{
			t118 = bsl_r(t119, t26, t118);
		}
		let t121 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t118, x6, x7, arg8);
		let t122 = iota(0u32);
		x38_0 = ld_u32((t121.as_ptr() as *const u8) as *const u8, t122, 8);
		x38_4 = ld_u32((t121.as_ptr() as *const u8).wrapping_add(4) as *const u8, t122, 8);
		let t123 = cne_r(x37, t116);
		let t124 = splat(x19);
		let t125 = ceq_r(x37, t124);
		let t126 = t123 & t125;
		let mut t127 = Z2;
		let t128 = !t126;
		{
			let t129 = splat(1u32);
			t127 = bsl_r(t126, t129, t127);
		}
		{
			t127 = bsl_r(t128, t26, t127);
		}
		let t130 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t127, x6, x7, arg8);
		x39_0 = ld_u32((t130.as_ptr() as *const u8) as *const u8, t122, 8);
		x39_4 = ld_u32((t130.as_ptr() as *const u8).wrapping_add(4) as *const u8, t122, 8);
		let t131 = cne_r(x37, t116);
		let t132 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t133 = t131 & t132;
		if any(&t133) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t134 = splat(x28);
				let t135 = t134 + x30;
				let t136 = t135 + x38_0;
				let t137 = splat64(arg0 as usize as u64);
				let t138 = splat(x40);
				let t139 = i9819091e6c25591a(l, lid0, t133, t137, x35, x36, t138);
				let t140 = bits(&t133);
				if t140.count_ones() <= 2 {
					let t141 = words4(x3);
					let t142 = words2(t136);
					let t143 = words4(t139);
					let mut t144 = t140;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = splat64((((t141[8 + j] as u64) << 32 | t141[j] as u64) as usize as *const u8) as usize as u64);
						let t146 = splat(t142[j]);
						let t147 = splat64((((t143[8 + j] as u64) << 32 | t143[j] as u64) as i64) as u64);
						i38db9bbbc7b2a317(l, lid0, splat(u32::MAX), t145, t146, x40, t147);
					}
				} else {
					i38db9bbbc7b2a317(l, lid0, t133, x3, t136, x40, t139);
				}
				let t148 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t149 = splat(x28);
			let t150 = t149 + x30;
			let t151 = t150 + x38_0;
			let t152 = bits(&t133);
			if t152.count_ones() <= 2 {
				let t153 = words4(x3);
				let t154 = words2(t151);
				let t155 = words2(x37);
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = splat64((((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8) as usize as u64);
					let t158 = splat(t154[j]);
					let t159 = splat((t155[j] as i32) as u32);
					ieb155301f9059575(l, lid0, splat(u32::MAX), t157, t158, t159);
				}
			} else {
				ieb155301f9059575(l, lid0, t133, x3, t151, x37);
			}
		}
		let t160 = cne_r(x37, t116);
		let t161 = splat(x19);
		let t162 = ceq_r(x37, t161);
		let t163 = t160 & t162;
		if any(&t163) {
			let t164 = x31 + x39_0;
			let t165 = splat64(arg0 as usize as u64);
			let t166 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t167 = i9819091e6c25591a(l, lid0, t163, t165, x35, x36, t166);
			let t168 = bits(&t163);
			if t168.count_ones() <= 2 {
				let t169 = words4(x4);
				let t170 = words2(t164);
				let t171 = words4(t167);
				let mut t172 = t168;
				while t172 != 0 {
					let j = t172.trailing_zeros() as usize;
					t172 &= t172 - 1;
					let t173 = splat64((((t169[8 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8) as usize as u64);
					let t174 = splat(t170[j]);
					let t175 = splat64((((t171[8 + j] as u64) << 32 | t171[j] as u64) as i64) as u64);
					i616b75bd3178b45a(l, lid0, splat(u32::MAX), t173, t174, t175);
				}
			} else {
				i616b75bd3178b45a(l, lid0, t163, x4, t164, t167);
			}
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		let t176 = splat(x41);
		let t177 = clt_r(t176, x17);
		if !any(&t177) { break; }
		x42 = splat64(0i64 as u64);
		let t178 = iota(x6.wrapping_add(x41));
		let t179 = splat(u32::MAX);
		let t180 = t7.as_ptr() as *const u8;
		let t181 = t1.as_ptr();
		let t182 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = i9cdfedbf7b60428a(l, lid0, t179, arg0, t180, 0u32, t181, t182, t178, &mut x42);
		let t183 = splat(1i32 as u32);
		let t184 = ceq_r(x43, t183);
		let t185: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t184[r])));
		let t186 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t187 = cne_r(t185, t186);
		let mut t188 = Z2;
		let t189 = !t187;
		{
			t188 = bsl_r(t187, t183, t188);
		}
		{
			let t190 = splat((-1i32) as u32);
			t188 = bsl_r(t189, t190, t188);
		}
		x44 = t188;
		let t191 = splat(0i32 as u32);
		let t192 = cne_r(x43, t191);
		let t193 = x18 & t192;
		let mut t194 = Z2;
		let t195 = !t193;
		if any(&t193) {
			let t196 = splat64(0u64);
			let t197 = i5f833f4ca81956b5(l, lid0, t193, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t26, t196, t26, x19);
			t194 = bsl_r(t193, t197, t194);
		}
		{
			t194 = bsl_r(t195, t26, t194);
		}
		x45 = t194;
		let t198 = cne_r(x43, t191);
		let t199 = x13 & t198;
		let mut t200 = Z2;
		let t201 = !t199;
		{
			let t202 = splat(1u32);
			t200 = bsl_r(t199, t202, t200);
		}
		{
			t200 = bsl_r(t201, t26, t200);
		}
		let t203 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t200, x6, x7, arg8);
		let t204 = iota(0u32);
		x46_0 = ld_u32((t203.as_ptr() as *const u8) as *const u8, t204, 8);
		x46_4 = ld_u32((t203.as_ptr() as *const u8).wrapping_add(4) as *const u8, t204, 8);
		let t205 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t205.as_ptr() as *const u8) as *const u8, t204, 8);
		x47_4 = ld_u32((t205.as_ptr() as *const u8).wrapping_add(4) as *const u8, t204, 8);
		let t206 = splat(x19);
		let t207 = ceq_r(x44, t206);
		let mut t208 = Z2;
		let t209 = !t207;
		{
			t208 = bsl_r(t207, x45, t208);
		}
		{
			t208 = bsl_r(t209, t26, t208);
		}
		let t210 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t208, x6, x7, arg8);
		x48_0 = ld_u32((t210.as_ptr() as *const u8) as *const u8, t204, 8);
		x48_4 = ld_u32((t210.as_ptr() as *const u8).wrapping_add(4) as *const u8, t204, 8);
		let t211 = cne_r(x43, t191);
		let t212 = x13 & t211;
		let t213 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t214 = t212 & t213;
		{
			let t215 = splat(x29);
			let t216 = t215 + x32;
			let t217 = t216 + x46_0;
			let t218 = bits(&t214);
			if t218.count_ones() <= 2 {
				let t219 = words4(x5);
				let t220 = words2(t217);
				let t221 = words4(x42);
				let mut t222 = t218;
				while t222 != 0 {
					let j = t222.trailing_zeros() as usize;
					t222 &= t222 - 1;
					let t223 = splat64((((t219[8 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8) as usize as u64);
					let t224 = splat(t220[j]);
					let t225 = splat64((((t221[8 + j] as u64) << 32 | t221[j] as u64) as i64) as u64);
					i38db9bbbc7b2a317(l, lid0, splat(u32::MAX), t223, t224, 0u32, t225);
				}
			} else {
				i38db9bbbc7b2a317(l, lid0, t214, x5, t217, 0u32, x42);
			}
			let t226 = splat(x29);
			let t227 = t226 + x32;
			let t228 = t227 + x46_0;
			let t229 = bits(&t214);
			if t229.count_ones() <= 2 {
				let t230 = words4(x5);
				let t231 = words2(t228);
				let t232 = words2(x43);
				let mut t233 = t229;
				while t233 != 0 {
					let j = t233.trailing_zeros() as usize;
					t233 &= t233 - 1;
					let t234 = splat64((((t230[8 + j] as u64) << 32 | t230[j] as u64) as usize as *const u8) as usize as u64);
					let t235 = splat(t231[j]);
					let t236 = splat((t232[j] as i32) as u32);
					ieb155301f9059575(l, lid0, splat(u32::MAX), t234, t235, t236);
				}
			} else {
				ieb155301f9059575(l, lid0, t214, x5, t228, x43);
			}
		}
		let t237 = cne_r(x45, t26);
		if any(&t237) {
			let t238: *const u8;
			if ((x28) != (4294967295u32)) {
				let t239 = (bits(&t237).trailing_zeros() as usize).min(7);
				let t240 = words4(x3);
				t238 = { let j = t239; (((t240[8 + j] as u64) << 32 | t240[j] as u64) as usize as *const u8) };
			} else {
				t238 = 0u64 as u64 as usize as *const u8;
			}
			let t241 = splat(x28);
			let t242 = t241 + x30;
			let t243 = t242 + x47_0;
			let t244 = x31 + x48_0;
			let t245 = i5f833f4ca81956b5(l, lid0, t237, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t238, t243, x4, t244, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t246 = ceq_r(t63, t26);
		let t247 = live & t246;
		{
			let t248: R<2>;
			let t249 = bits(&t247);
			if t249.count_ones() <= 2 {
				let t250 = words4(x4);
				let t251 = words2(x31);
				let mut t252 = [0u32; 8];
				let mut t253 = t249;
				while t253 != 0 {
					let j = t253.trailing_zeros() as usize;
					t253 &= t253 - 1;
					let t254 = splat64((((t250[8 + j] as u64) << 32 | t250[j] as u64) as usize as *const u8) as usize as u64);
					let t255 = splat(t251[j]);
					let t256 = i72d0159f770232ab(l, lid0, splat(u32::MAX), t254, t255);
					t252[j] = vgetq_lane_u32::<0>(t256[0]);
				}
				t248 = regs2(t252);
			} else {
				t248 = i72d0159f770232ab(l, lid0, t247, x4, x31);
			}
		}
	}
}

/// `state_owner`.
pub(super) unsafe fn i557daf38e73c8728(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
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
		let t9 = t8 & t0;
		if any(&t9) {
			let t10 = clt_r(x2, x4_36);
			let mut t11 = Z2;
			let t12 = t0 & t10;
			let t13 = t0 & !t10;
			{
				t11 = bsl_r(t12, x3, t11);
			}
			{
				t11 = bsl_r(t13, t1, t11);
			}
			res = bsl_r(t0, t11, res);
			live = live & !t0;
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
		return res;
	}
	res
}

/// `state_layers`.
pub(super) unsafe fn i55ac571237d759bc(l: &Launch, lid0: u32, arg0: *const u8, x1: u32, x2b: *const u8, x2i: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4 = Z2;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x3 = 0u32;
	x4 = splat(x1);
	loop {
		let t0 = splat(4294967295u32);
		let t1 = cne_r(x4, t0);
		let t2 = splat(if x3 < 65u32 { u32::MAX } else { 0 });
		let t3 = t1 & t2;
		if !any(&t3) { break; }
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
		let t5 = splat64(arg0 as usize as u64);
		let t6 = i863d58e2cddbc513(l, lid0, splat(u32::MAX), t5, x4);
		for j in 0..8 { { core::ptr::copy(((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), (x2b.wrapping_add((t4 as u64).wrapping_mul(64u64) as usize) as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(4160)) as *mut u8, 64); } }
		let t7 = iota(x2i);
		x4 = ld_u32(x2b.wrapping_add((x3.wrapping_sub(1u32) as u64).wrapping_mul(64u64) as usize).wrapping_add(40u64 as usize) as *const u8, t7, 4160);
	}
	res = x3;
	return res;
}

/// `sk_ranks_made`.
pub(super) unsafe fn i55c2d1c8e6dd5500(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = splat(x1);
		let t1 = id864c6828bf275a4(l, lid0, live, x0, t0);
		let t2 = x0 + splat64(80u64);
		let t3 = t2 + splat64(x1 as u64);
		let t4 = splat(t1 as u32);
		sta_u8(t3, live, t4);
		let t5 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t6 = x0 + splat64(8u64);
	let t7 = splat64(3u64);
	sta_u64(t6, live, t7);
	let t8 = x0 + splat64(16u64);
	let t9 = splat64(18446744073709551615u64);
	sta_u64(t8, live, t9);
}

/// `ukl_sg_inclusive_sum_ref`.
pub(super) unsafe fn i55f9ebaafbad9858(l: &Launch, lid0: u32, k: R<2>, mut x0: R<2>, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = 1u32;
	loop {
		if !(x2 < 8u32) { break; }
		x3 = if6a0d53e184e9146(l, lid0, live, x0, x2);
		let t0 = splat(x2);
		let t1 = cge_r(x1, t0);
		let t2 = live & t1;
		{
			let t3 = x0 + x3;
			x0 = bsl_r(t2, t3, x0);
		}
		x2 = x2.wrapping_shl(1u32 as u32);
	}
	res = x0;
	return res;
}

/// `clif_rows_put`.
pub(super) unsafe fn i56000053b2e6f9c2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: u32, x4: R<4>) -> R<2> {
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
		let t13: R<4>;
		let t14 = bits(&t12);
		if t14.count_ones() <= 2 {
			let t15 = words4(x0);
			let t16 = words4(x5);
			let t17 = words2(x6);
			let mut t18 = [0u32; 16];
			let mut t19 = t14;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = splat64((((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8) as usize as u64);
				let t21 = splat64((t16[8 + j] as u64) << 32 | t16[j] as u64);
				let t22 = splat(t17[j]);
				let t23 = i975b86c3626207bb(l, lid0, splat(u32::MAX), t20, t21, t22, x7);
				t18[j] = vgetq_lane_u32::<0>(t23[0]);
				t18[8 + j] = vgetq_lane_u32::<0>(t23[2]);
			}
			t13 = regs4(t18);
		} else {
			t13 = i975b86c3626207bb(l, lid0, t12, x0, x5, x6, x7);
		}
		x10 = t13;
		let t24: R<2>;
		let t25 = bits(&t12);
		if t25.count_ones() <= 2 {
			let t26 = words4(x0);
			let t27 = words4(x5);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat64((((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as usize as u64);
				let t31 = splat64((t27[8 + j] as u64) << 32 | t27[j] as u64);
				let t32 = if0858e134b995513(l, lid0, splat(u32::MAX), t30, t31, x7);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs2(t28);
		} else {
			t24 = if0858e134b995513(l, lid0, t12, x0, x5, x7);
		}
		x17 = t24;
		let t33 = splat(4u32);
		let t34 = ceq_r(x17, t33);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t34[r])));
		let t35 = cne_r(x18, t10);
		let t36 = t12 & t35;
		{
			x19 = lo(x8);
			let t37 = bits(&t36);
			if t37.count_ones() <= 2 {
				let t38 = words4(x0);
				let t39 = words4(x10);
				let t40 = words2(x19);
				let mut t41 = t37;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = splat64((((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8) as usize as u64);
					let t43 = splat64((t39[8 + j] as u64) << 32 | t39[j] as u64);
					let t44 = splat64((t40[j] as usize).wrapping_mul(1) as u64);
					i16370663b8869bff(l, lid0, splat(u32::MAX), t42, t43, t44);
				}
			} else {
				let t45 = cat_w(lo(x19), Z2);
				i16370663b8869bff(l, lid0, t36, x0, x10, t45);
			}
			x20 = 1u32;
			x21 = x20;
			let t46 = splat(x21);
			x11 = bsl_r(t36, t46, x11);
		}
		let t47 = t12 & !t35;
		{
			let t48 = bits(&t47);
			if t48.count_ones() <= 2 {
				let t49 = words4(x0);
				let t50 = words4(x10);
				let t51 = words4(x8);
				let mut t52 = t48;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
					let t54 = splat64((t50[8 + j] as u64) << 32 | t50[j] as u64);
					let t55 = splat64((t51[8 + j] as u64) << 32 | t51[j] as u64);
					i48dd5569f14a654a(l, lid0, splat(u32::MAX), t53, t54, t55);
				}
			} else {
				i48dd5569f14a654a(l, lid0, t47, x0, x10, x8);
			}
			x22 = 1u32;
			x23 = x22;
			let t56 = splat(x23);
			x11 = bsl_r(t47, t56, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t57 = live & !t11;
	{
		x25 = x5 + splat64(16u64);
		x26 = 1u32;
		x27 = i340994e394c209c9(l, lid0, t57, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t58 = splat(x29);
		x9 = bsl_r(t57, t58, x9);
	}
	res = x9;
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn i56167009eef23022(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i7a7854501f667186(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `rel_put`.
#[inline]
pub(super) unsafe fn i567485f0766ed501(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) {
	let mut live = k;
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = cat_w(lo(t1), Z2);
	let t3 = i56000053b2e6f9c2(l, lid0, live, x0, t2, x2, x3, x4);
}

/// `rr_child`.
pub(super) unsafe fn i56b04a9eaa99a841(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i2df5d215e65dad85(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = splat64((((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8) as usize as u64);
				let t10 = splat(t6[j]);
				let t11 = i10c8d95edc756103(l, lid0, splat(u32::MAX), t9, t10);
				t7[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t3 = regs2(t7);
		} else {
			t3 = i10c8d95edc756103(l, lid0, t0, x0, x3);
		}
		let t12 = splat(x2);
		let t13 = ceq_r(t3, t12);
		let t14 = t0 & t13;
		{
			res = bsl_r(t14, x3, res);
			live = live & !t14;
		}
		let t15 = t0 & live;
		let t16: R<2>;
		let t17 = bits(&t15);
		if t17.count_ones() <= 2 {
			let t18 = words4(x0);
			let t19 = words2(x1);
			let t20 = words2(x3);
			let mut t21 = [0u32; 8];
			let mut t22 = t17;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = splat64((((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8) as usize as u64);
				let t24 = splat(t19[j]);
				let t25 = splat(t20[j]);
				let t26 = i75e8617cf8be7b7f(l, lid0, splat(u32::MAX), t23, t24, t25);
				t21[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t16 = regs2(t21);
		} else {
			t16 = i75e8617cf8be7b7f(l, lid0, t15, x0, x1, x3);
		}
		x3 = t16;
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `merge_xpasses_items_n`.
pub(super) unsafe fn i56ee55f2c5f6de05(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
		let t18: R<2>;
		let t19 = bits(&t14);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 8];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t23 = i09079509f58307b1(l, lid0, splat(u32::MAX), t22);
				t20[j] = t23;
			}
			t18 = regs2(t20);
		} else {
			t18 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t24: R<2>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words4(t17);
			let t27 = words2(t18);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat64((((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8) as usize as u64);
				let t31 = splat(24u32);
				let t32 = splat(t27[j]);
				let t33 = i027129817c8647d9(l, lid0, splat(u32::MAX), t30, t31, t32);
				t28[j] = vgetq_lane_u32::<0>(t33[0]);
			}
			t24 = regs2(t28);
		} else {
			let t34 = splat(24u32);
			t24 = i027129817c8647d9(l, lid0, t14, t17, t34, t18);
		}
		let t35 = ix_on(t14, t4);
		let t36 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t35, 64);
		let t37 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(t14, t4);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 184);
		let t40: R<2>;
		let t41 = bits(&t14);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 8];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t45 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t44);
				t42[j] = t45;
			}
			t40 = regs2(t42);
		} else {
			t40 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t46 = t39 * t40;
		let t47: R<2>;
		let t48 = bits(&t14);
		if t48.count_ones() <= 2 {
			let t49 = words4(t36);
			let t50 = words2(t46);
			let mut t51 = [0u32; 8];
			let mut t52 = t48;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				let t53 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
				let t54 = splat(32u32);
				let t55 = splat(t50[j]);
				let t56 = i027129817c8647d9(l, lid0, splat(u32::MAX), t53, t54, t55);
				t51[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t47 = regs2(t51);
		} else {
			let t57 = splat(32u32);
			t47 = i027129817c8647d9(l, lid0, t14, t36, t57, t46);
		}
		let t58 = t24 + t47;
		t12 = bsl_r(t14, t58, t12);
	}
	res = t12;
	return res;
}

/// `parts_get`.
pub(super) unsafe fn i5746d1522e15dae0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u64(t5, live);
	return res;
}

/// `row_before`.
pub(super) unsafe fn i576caa96093a4a3e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t2, 4160);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = ix_on(t0, t1);
		let t7 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t6, 4160);
		let t8 = t7 + splat64(x4 as u64);
		x5 = lda_u8(t8, t0);
		x6 = ibcf036bf75b3b2b5(l, lid0, t0, x0b, x0i, x1, x5);
		x7 = icaf2e28603a1602e(l, lid0, t0, x2, x3, x5);
		let t9 = ne64(x6, x7);
		let t10 = t0 & t9;
		{
			let t11 = lt64s(x6, x7);
			res = bsl_r(t10, t11, res);
			live = live & !t10;
		}
		let t12 = t0 & live;
		let t13 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `k0_pass_count_inner`.
pub(super) unsafe fn i5783cfdf132f8b4c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 8];
	let mut x14 = [[0u8; 136]; 8];
	let mut x8: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [Z2; 7];
	let [mut x16, mut x17, mut x18] = [Z4; 3];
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
		let t9: R<2>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t11[j] = if t13 { u32::MAX } else { 0 };
			}
			t9 = regs2(t11);
		} else {
			let t14 = ia64281cdbdba3f28(l, lid0, t7, arg5);
			t9 = splat(if t14 { u32::MAX } else { 0 });
		}
		t8 = bsl_r(t7, t9, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t15 = splat(4294967295u32);
		x12 = t15;
		let t16 = x10.as_mut_ptr() as *const u8;
		x13 = idb5890cf94efa19e(l, lid0, live, arg0, arg1, arg2, x9, t16, 0u32, &mut x11);
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t18 = words2(live);
		for j in 0..8 { if t18[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t19 = iota(0u32);
		let t20 = words2(t19);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 136));
		let t21 = words2(live);
		for j in 0..8 { if t21[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t22 = words2(t19);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t22[j] as usize * 136));
		let t23 = words2(live);
		for j in 0..8 { if t23[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t24 = splat64(0u64);
		let t25 = words2(t19);
		stj_u64(live, t24, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t25[j] as usize * 136));
		let t26 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t27 = words2(t19);
		stj_u8(live, t26, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t27[j] as usize * 136));
		let t28 = splat(0i32 as u32);
		let t29 = words2(t19);
		stj_u32(live, t28, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t29[j] as usize * 136));
		let t30 = x10.as_mut_ptr() as *const u8;
		let t31 = x14.as_mut_ptr() as *const u8;
		x15 = icfabf8a01a917656(l, lid0, live, t30, 0u32, t31, 0u32, x13, &mut x12);
		let t32 = splat64(arg0 as usize as u64);
		let t33 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = ia3e80698c8502d14(l, lid0, live, t32, t33);
		let t34 = addrs_w(x16, live);
		x17 = id9bfec23755621fc(l, lid0, live, arg0, arg2);
		let t35 = addrs_w(x17, live);
		let t36 = splat64(arg0 as usize as u64);
		let t37 = splat((arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = ia3e80698c8502d14(l, lid0, live, t36, t37);
		let t38 = addrs_w(x18, live);
		x19 = i42e747b7a081e899(l, lid0, live, x17);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t39 = ix_on(live, t19);
			let t40 = ld_u32((x14.as_mut_ptr() as *const u8).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *const u8, t39, 136);
			let t41 = ia4bb37e588b9217d(l, lid0, live, x19);
			let t42 = t2 * x9;
			let t43 = splat(x20);
			let t44 = t42 + t43;
			let t45 = splat(4u32);
			let t46 = t45 * t44;
			let t47 = t41 + t46;
			let t48: R<2> = lo(t47);
			let t49 = x16 + cat_w(t48, Z2);
			sta_u32(t49, live, t40);
			let t50 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t51 = cne_r(x15, t15);
		let t52 = live & t51;
		{
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let t55 = words2(x19);
				let mut t56 = [0u32; 8];
				let mut t57 = t54;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = splat(t55[j]);
					let t59 = ia4bb37e588b9217d(l, lid0, splat(u32::MAX), t58);
					t56[j] = vgetq_lane_u32::<0>(t59[0]);
				}
				t53 = regs2(t56);
			} else {
				t53 = ia4bb37e588b9217d(l, lid0, t52, x19);
			}
			let t60 = t2 * x9;
			let t61 = t60 + t0;
			let t62 = splat(4u32);
			let t63 = t62 * t61;
			let t64 = t53 + t63;
			let t65: R<2> = lo(t64);
			let t66 = x16 + cat_w(t65, Z2);
			sta_u32(t66, t52, t15);
		}
	}
}

/// `consolidate_passes_again_inner`.
pub(super) unsafe fn i57c429ba91f53437(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32;
					if !t6 {
						t6 = ia64281cdbdba3f28(l, lid0, live, x9);
					}
					if t6 {
						i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t1);
						break 't5;
					}
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x10 = i1976ccc21b26a796(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let mut t11 = Z2;
					let t12 = live & x10;
					let t13 = live & !x10;
					{
						let t14 = splat(1u32);
						t11 = bsl_r(t12, t14, t11);
					}
					{
						t11 = bsl_r(t13, t1, t11);
					}
					let t15 = bits(&live);
					if t15 != 0 {
					    let j = 31 - t15.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
					}
					let t16 = x10 & live;
					if any(&t16) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t17 = Z2;
					let t18 = live & x10;
					let t19 = live & !x10;
					if any(&t18) {
						let t20: R<2>;
						let t21 = bits(&t18);
						if t21.count_ones() <= 2 {
							let mut t22 = [0u32; 8];
							let mut t23 = t21;
							while t23 != 0 {
								let j = t23.trailing_zeros() as usize;
								t23 &= t23 - 1;
								let t24: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t25: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t26: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t27: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t28 = i6354cffdf825ff52(l, lid0, splat(u32::MAX), arg0, t24, t25, x3, t26, t27);
								t22[j] = vgetq_lane_u32::<0>(t28[0]);
							}
							t20 = regs2(t22);
						} else {
							let t29: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t30: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t31: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t32: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							t20 = i6354cffdf825ff52(l, lid0, t18, arg0, t29, t30, x3, t31, t32);
						}
						t17 = bsl_r(t18, t20, t17);
					}
					{
						t17 = bsl_r(t19, t1, t17);
					}
					i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t17);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `keys_of`.
pub(super) unsafe fn i57cae44a7d4446b8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 184]; 8] {
	let mut x1 = [[0u8; 184]; 8];
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x2, mut x3, mut x5, mut x6] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 184]; 8] = [[0u8; 184]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u32(live, t0, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 184));
	x2 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	x3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x4 = 0u32;
	loop {
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(24u64);
		let t7 = lda_u32(t6, live);
		let t8 = splat(x4);
		let t9 = clt_r(t8, t7);
		let t10 = t9 & live;
		if !any(&t10) { break; }
		let t11 = ix_on(live, t3);
		let t12 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t11, 40);
		let t13 = ix_on(live, t1);
		let t14 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t13, 184);
		let t15: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t16: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t14[r])));
		let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t14[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		x5 = i0b5d542d32e8c481(l, lid0, live, t12, x4, t23);
		x6 = ceq_r(x5, x2);
		x7 = 0u32;
		loop {
			let t24 = splat(x7);
			let t25 = clt_r(t24, x5);
			let t26 = t25 & x6;
			let t27 = t26 & live;
			if !any(&t27) { break; }
			let t28 = ix_on(live, t1);
			let t29 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t28, 184);
			let t30: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t31: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t32 = cat_w(lo(t30), lo(t31));
			let t33 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			let t35: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t29[r])));
			let t36: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t29[r])));
			let t37 = cat_w(t35, t36);
			let t38 = t34 + t37;
			let t39 = t38 + splat64((x7 as u64).wrapping_mul(4u64));
			let t40 = lda_u32(t39, live);
			let t41 = splat(x7);
			x6 = ceq_r(t40, t41);
			let t42 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		x3 = x3 | x6;
		let t43 = ix_on(live, t1);
		let t44 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = t44;
		let t46 = splat(1u32);
		let t47 = t44 + t46;
		let t48 = words2(t1);
		stj_u32(live, t47, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t48[j] as usize * 184));
		let t49: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t50: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t51 = cat_w(lo(t49), lo(t50));
		let t52 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t51;
		let t53 = cat_w(lo(t52), hi(t52));
		let t54: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r])));
		let t55: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r])));
		let t56 = cat_w(t54, t55);
		let t57 = t53 + t56;
		sta_u32(t57, live, x5);
		let t58 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t59 = splat(8u32);
	let t60 = cle_r(x2, t59);
	let t61 = !x3;
	let t62 = t60 & t61;
	let t63 = t62 & live;
	if any(&t63) {
		x8 = 0u32;
		loop {
			let t64 = splat(x8);
			let t65 = clt_r(t64, x2);
			let t66 = t65 & live;
			if !any(&t66) { break; }
			let t67 = ix_on(live, t1);
			let t68 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t67, 184);
			let t69: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
			let t70: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
			let t71 = cat_w(lo(t69), lo(t70));
			let t72 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as usize as u64) + t71;
			let t73 = cat_w(lo(t72), hi(t72));
			let t74: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(t68[r])));
			let t75: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(t68[r])));
			let t76 = cat_w(t74, t75);
			let t77 = t73 + t76;
			let t78 = t77 + splat64((x8 as u64).wrapping_mul(4u64));
			let t79 = splat(x8);
			sta_u32(t78, live, t79);
			let t80 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t81 = ix_on(live, t1);
		let t82 = ld_u32((x1.as_mut_ptr() as *const u8) as *const u8, t81, 184);
		let t83 = t82;
		let t84 = splat(1u32);
		let t85 = t82 + t84;
		let t86 = words2(t1);
		stj_u32(live, t85, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t86[j] as usize * 184));
		let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(184))));
		let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(184))));
		let t89 = cat_w(lo(t87), lo(t88));
		let t90 = splat64((x1.as_mut_ptr() as *const u8).wrapping_add(4u64 as usize) as usize as u64) + t89;
		let t91 = cat_w(lo(t90), hi(t90));
		let t92: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t83[r])));
		let t93: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t83[r])));
		let t94 = cat_w(t92, t93);
		let t95 = t91 + t94;
		sta_u32(t95, live, x2);
	}
	for j in 0..8 { { res[j] = (((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)) as *const [u8; 184]).read_unaligned(); } }
	return res;
}

/// `intern_scan_items_n`.
#[inline]
pub(super) unsafe fn i57ef14194d3e33ab(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `sk_labels_begin`.
pub(super) unsafe fn i588d315592b8772c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = splat64(128u64);
	sta_u64(t0, live, t1);
	x1 = 0u32;
	loop {
		if !(x1 < 128u32) { break; }
		let t2 = x0 + splat64(18768u64);
		let t3 = t2 + splat64((x1 as u64).wrapping_mul(16u64));
		let t4 = t3 + splat64(0u64.wrapping_mul(8u64));
		let t5 = splat64((-1i64) as u64);
		sta_u64(t4, live, t5);
		let t6 = x0 + splat64(18768u64);
		let t7 = t6 + splat64((x1 as u64).wrapping_mul(16u64));
		let t8 = t7 + splat64(1u64.wrapping_mul(8u64));
		let t9 = splat64(0i64 as u64);
		sta_u64(t8, live, t9);
		let t10 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	let t11 = x0 + splat64(72u64);
	let t12 = splat64(0u64);
	sta_u64(t11, live, t12);
	let t13 = x0 + splat64(64u64);
	sta_u64(t13, live, t12);
	let t14 = x0 + splat64(56u64);
	sta_u64(t14, live, t12);
	let t15 = x0 + splat64(8u64);
	let t16 = splat64(2u64);
	sta_u64(t15, live, t16);
	let t17 = x0 + splat64(16u64);
	let t18 = splat64(18446744073709551615u64);
	sta_u64(t17, live, t18);
}

/// `clif_f16_length`.
#[inline]
pub(super) unsafe fn i58a26a0d6e011db3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i030a943bcd05b64a(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = lo(t0);
	return res;
}

/// `merge_ranges_items_n`.
pub(super) unsafe fn i58cf8c3dddb5ec36(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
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
		let t16: R<2>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20: *const u8 = ((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t21 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), t20);
				t18[j] = t21;
			}
			t16 = regs2(t18);
		} else {
			t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		}
		let t22 = splat(8u32);
		let t23 = t16 + t22;
		let t24 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t25 = ix_on(t14, t4);
		let t26 = ld_u32((t24.as_ptr() as *const u8) as *const u8, t25, 184);
		let t27: R<2>;
		let t28 = bits(&t14);
		if t28.count_ones() <= 2 {
			let mut t29 = [0u32; 8];
			let mut t30 = t28;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31: *const u8 = ((t7.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t32 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t31);
				t29[j] = t32;
			}
			t27 = regs2(t29);
		} else {
			t27 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		}
		let t33 = t26 * t27;
		let t34: R<2>;
		let t35 = bits(&t14);
		if t35.count_ones() <= 2 {
			let t36 = words2(t23);
			let t37 = words2(t33);
			let mut t38 = [0u32; 8];
			let mut t39 = t35;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = splat(t36[j]);
				let t41 = splat(t37[j]);
				let t42 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t40, t41);
				t38[j] = vgetq_lane_u32::<0>(t42[0]);
			}
			t34 = regs2(t38);
		} else {
			t34 = i82ac3939e193989a(l, lid0, t14, t23, t33);
		}
		t12 = bsl_r(t14, t34, t12);
	}
	res = t12;
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn i59b9e762b07ac965(l: &Launch, lid0: u32, x0: R<4>, x1: R<4>, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x7, mut x13, mut x16, mut x18, mut x19, mut x23, mut x25, mut x27, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 15];
	let [mut x11, mut x26] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, splat(u32::MAX));
	x6 = lo(t1);
	let t2 = addrs_w(x0, splat(u32::MAX));
	let t3 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t4 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t3);
	x7 = splat(2u32.wrapping_add(t4));
	let t5 = ne64(x1, splat64(0u64));
	let t6 = iota(x3);
	let t7 = Z2;
	let t8 = ceq_r(t6, t7);
	let t9 = t5 & t8;
	{
		let t10 = x1 + splat64(x2 as u64);
		let t11 = splat(1u8 as u32);
		sta_u8(t10, t9, t11);
		let t12: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(255))));
		let t13 = x1 + splat64(x2.wrapping_add(1u32) as u64);
		sta_u8(t13, t9, t12);
		let t14 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
		let t15: R<2>;
		let t16 = bits(&t9);
		if t16.count_ones() <= 2 {
			let t17 = words4(x1);
			let t18 = words4(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8) as usize as u64);
				let t22 = splat(x2.wrapping_add(2u32));
				let t23 = splat64((t18[8 + j] as u64) << 32 | t18[j] as u64);
				let t24 = ib916d68bcc2c1c3e(l, lid0, splat(u32::MAX), t21, t22, t23);
				t19[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t15 = regs2(t19);
		} else {
			let t25 = splat(x2.wrapping_add(2u32));
			t15 = ib916d68bcc2c1c3e(l, lid0, t9, x1, t25, t14);
		}
	}
	let t26 = ne64(x1, splat64(0u64));
	if any(&t26) {
		x8 = x3;
		loop {
			let t27 = iota(x8);
			let t28 = splat(256u32);
			let t29 = clt_r(t27, t28);
			if !all(&t29) { break; }
			let t30 = x0 + splat64(80u64);
			let t31: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t32: R<2> = lo(t27);
			let t33 = t30 + cat_w(t32, Z2);
			let t34 = lda_u8(t33, splat(u32::MAX));
			let t35 = splat(x2);
			let t36 = t35 + x7;
			let t37 = t36 + t27;
			let t38: R<2> = lo(t37);
			let t39 = x1 + cat_w(t38, Z2);
			staf_u8(t39, t34);
			x8 = x8.wrapping_add(x4);
		}
		let mut t40 = live;
		loop {
			let t41 = iota(x8);
			let t42 = splat(256u32);
			let t43 = clt_r(t41, t42);
			t40 = t40 & t43;
			if !any(&t40) { break; }
			let t44 = x0 + splat64(80u64);
			let t45: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(80u64 as u64 as usize));
			let t46: R<2> = lo(t41);
			let t47 = t44 + cat_w(t46, Z2);
			let t48 = lda_u8(t47, t40);
			let t49 = splat(x2);
			let t50 = t49 + x7;
			let t51 = t50 + t41;
			let t52: R<2> = lo(t51);
			let t53 = x1 + cat_w(t52, Z2);
			sta_u8(t53, t40, t48);
			let t54 = t40 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t55 = splat(256u32);
	x7 = x7 + t55;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t56 = iota(x10);
		let t57 = clt_r(t56, t55);
		let mut t58 = Z4;
		let t59 = !t57;
		if any(&t57) {
			let t60 = x0 + splat64(336u64);
			let t61: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(336u64 as u64 as usize));
			let t62: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t56[r])));
			let t63: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t56[r])));
			let t64 = cat_w(t62, t63);
			let t65 = t60 + t64;
			let t66 = lda_u32(t65, t57);
			let t67 = sx64(t66);
			let t68: R<4>;
			let t69 = bits(&t57);
			if t69.count_ones() <= 2 {
				let t70 = words4(t67);
				let mut t71 = [0u32; 16];
				let mut t72 = t69;
				while t72 != 0 {
					let j = t72.trailing_zeros() as usize;
					t72 &= t72 - 1;
					let t73 = splat64((((t70[8 + j] as u64) << 32 | t70[j] as u64) as i64) as u64);
					let t74 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t73);
					t71[j] = vgetq_lane_u32::<0>(t74[0]);
					t71[8 + j] = vgetq_lane_u32::<0>(t74[2]);
				}
				t68 = regs4(t71);
			} else {
				t68 = i26baeda43a1752b9(l, lid0, t57, t67);
			}
			t58 = bsl_w(t57, t68, t58);
		}
		{
			let t75 = splat64(0u64);
			t58 = bsl_w(t59, t75, t58);
		}
		x11 = t58;
		let t76 = clt_r(t56, t55);
		let mut t77 = Z2;
		let t78 = !t76;
		if any(&t76) {
			let t79: R<2>;
			let t80 = bits(&t76);
			if t80.count_ones() <= 2 {
				let t81 = words4(x11);
				let mut t82 = [0u32; 8];
				let mut t83 = t80;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = splat64((t81[8 + j] as u64) << 32 | t81[j] as u64);
					let t85 = iccde66a80b979156(l, lid0, splat(u32::MAX), t84);
					t82[j] = vgetq_lane_u32::<0>(t85[0]);
				}
				t79 = regs2(t82);
			} else {
				t79 = iccde66a80b979156(l, lid0, t76, x11);
			}
			t77 = bsl_r(t76, t79, t77);
		}
		{
			t77 = bsl_r(t78, t7, t77);
		}
		let t86 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t77, x3, x4, arg8);
		let t87 = iota(0u32);
		x12_0 = ld_u32((t86.as_ptr() as *const u8) as *const u8, t87, 8);
		x12_4 = ld_u32((t86.as_ptr() as *const u8).wrapping_add(4) as *const u8, t87, 8);
		let t88 = ne64(x1, splat64(0u64));
		let t89 = clt_r(t56, t55);
		let t90 = t88 & t89;
		{
			let t91 = splat(x2);
			let t92 = t91 + x7;
			let t93 = t92 + x12_0;
			let t94: R<2>;
			let t95 = bits(&t90);
			if t95.count_ones() <= 2 {
				let t96 = words4(x1);
				let t97 = words2(t93);
				let t98 = words4(x11);
				let mut t99 = [0u32; 8];
				let mut t100 = t95;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = splat64((((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8) as usize as u64);
					let t102 = splat(t97[j]);
					let t103 = splat64((t98[8 + j] as u64) << 32 | t98[j] as u64);
					let t104 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t101, t102, t103);
					t99[j] = vgetq_lane_u32::<0>(t104[0]);
				}
				t94 = regs2(t99);
			} else {
				t94 = icfbf8716a3017b01(l, lid0, t90, x1, t93, x11);
			}
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	let t105 = ceq_r(x6, t7);
	if any(&t105) {
		let t106 = x0 + splat64(16u64);
		let t107: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(16u64 as u64 as usize));
		let t108 = ldj_u64(|j| (t107[j] as *const u8) as *const u8);
		x13 = lo(t108);
		let t109 = cat_w(lo(x13), Z2);
		x14 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t109);
		x15 = 0u32;
		loop {
			let t110 = splat(x15);
			let t111 = clt_r(t110, x13);
			if !any(&t111) { break; }
			let t112 = x0 + splat64(1360u64);
			let t113: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t114 = t112 + splat64((x15 as u64).wrapping_mul(16u64));
			let t115: [usize; 8] = core::array::from_fn(|j| t113[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t116 = t114 + splat64(0u64.wrapping_mul(8u64));
			let t117: [usize; 8] = core::array::from_fn(|j| t115[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
			let t118 = ldj_u64(|j| (t117[j] as *const u8) as *const u8);
			let t119 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t118);
			let t120 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t119);
			let t121 = x0 + splat64(1360u64);
			let t122: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
			let t123 = t121 + splat64((x15 as u64).wrapping_mul(16u64));
			let t124: [usize; 8] = core::array::from_fn(|j| t122[j].wrapping_add((x15 as u64).wrapping_mul(16u64) as u64 as usize));
			let t125 = t123 + splat64(1u64.wrapping_mul(8u64));
			let t126: [usize; 8] = core::array::from_fn(|j| t124[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
			let t127 = ldj_u64(|j| (t126[j] as *const u8) as *const u8);
			let t128 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t127);
			x14 = x14.wrapping_add(t120.wrapping_add(t128));
			let t129 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t130 = ne64(x1, splat64(0u64));
		let t131 = ceq_r(t6, t7);
		let t132 = t130 & t131;
		{
			let t133 = splat(x2);
			let t134 = t133 + x7;
			let t135: R<2>;
			let t136 = bits(&t132);
			if t136.count_ones() <= 2 {
				let t137 = words4(x1);
				let t138 = words2(t134);
				let t139 = words2(x13);
				let mut t140 = [0u32; 8];
				let mut t141 = t136;
				while t141 != 0 {
					let j = t141.trailing_zeros() as usize;
					t141 &= t141 - 1;
					let t142 = splat64((((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8) as usize as u64);
					let t143 = splat(t138[j]);
					let t144 = splat64((t139[j] as usize).wrapping_mul(1) as u64);
					let t145 = ib916d68bcc2c1c3e(l, lid0, splat(u32::MAX), t142, t143, t144);
					t140[j] = vgetq_lane_u32::<0>(t145[0]);
				}
				t135 = regs2(t140);
			} else {
				let t146 = cat_w(lo(x13), Z2);
				t135 = ib916d68bcc2c1c3e(l, lid0, t132, x1, t134, t146);
			}
			x16 = t135;
			x17 = 0u32;
			loop {
				let t147 = splat(x17);
				let t148 = clt_r(t147, x13);
				let t149 = t148 & t132;
				if !any(&t149) { break; }
				let t150 = x0 + splat64(1360u64);
				let t151: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t152 = t150 + splat64((x17 as u64).wrapping_mul(16u64));
				let t153: [usize; 8] = core::array::from_fn(|j| t151[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t154 = t152 + splat64(0u64.wrapping_mul(8u64));
				let t155: [usize; 8] = core::array::from_fn(|j| t153[j].wrapping_add(0u64.wrapping_mul(8u64) as u64 as usize));
				let t156 = ldj_u64(|j| (t155[j] as *const u8) as *const u8);
				let t157: R<4>;
				let t158 = bits(&t132);
				if t158.count_ones() <= 2 {
					let t159 = words4(t156);
					let mut t160 = [0u32; 16];
					let mut t161 = t158;
					while t161 != 0 {
						let j = t161.trailing_zeros() as usize;
						t161 &= t161 - 1;
						let t162 = splat64((((t159[8 + j] as u64) << 32 | t159[j] as u64) as i64) as u64);
						let t163 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t162);
						t160[j] = vgetq_lane_u32::<0>(t163[0]);
						t160[8 + j] = vgetq_lane_u32::<0>(t163[2]);
					}
					t157 = regs4(t160);
				} else {
					t157 = i26baeda43a1752b9(l, lid0, t132, t156);
				}
				let t164: R<2>;
				let t165 = bits(&t132);
				if t165.count_ones() <= 2 {
					let t166 = words4(x1);
					let t167 = words2(x16);
					let t168 = words4(t157);
					let mut t169 = [0u32; 8];
					let mut t170 = t165;
					while t170 != 0 {
						let j = t170.trailing_zeros() as usize;
						t170 &= t170 - 1;
						let t171 = splat64((((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8) as usize as u64);
						let t172 = splat(t167[j]);
						let t173 = splat64((t168[8 + j] as u64) << 32 | t168[j] as u64);
						let t174 = ib916d68bcc2c1c3e(l, lid0, splat(u32::MAX), t171, t172, t173);
						t169[j] = vgetq_lane_u32::<0>(t174[0]);
					}
					t164 = regs2(t169);
				} else {
					t164 = ib916d68bcc2c1c3e(l, lid0, t132, x1, x16, t157);
				}
				let t175 = x0 + splat64(1360u64);
				let t176: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(1360u64 as u64 as usize));
				let t177 = t175 + splat64((x17 as u64).wrapping_mul(16u64));
				let t178: [usize; 8] = core::array::from_fn(|j| t176[j].wrapping_add((x17 as u64).wrapping_mul(16u64) as u64 as usize));
				let t179 = t177 + splat64(1u64.wrapping_mul(8u64));
				let t180: [usize; 8] = core::array::from_fn(|j| t178[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
				let t181 = ldj_u64(|j| (t180[j] as *const u8) as *const u8);
				let t182: R<2>;
				let t183 = bits(&t132);
				if t183.count_ones() <= 2 {
					let t184 = words4(x1);
					let t185 = words2(t164);
					let t186 = words4(t181);
					let mut t187 = [0u32; 8];
					let mut t188 = t183;
					while t188 != 0 {
						let j = t188.trailing_zeros() as usize;
						t188 &= t188 - 1;
						let t189 = splat64((((t184[8 + j] as u64) << 32 | t184[j] as u64) as usize as *const u8) as usize as u64);
						let t190 = splat(t185[j]);
						let t191 = splat64((t186[8 + j] as u64) << 32 | t186[j] as u64);
						let t192 = ib916d68bcc2c1c3e(l, lid0, splat(u32::MAX), t189, t190, t191);
						t187[j] = vgetq_lane_u32::<0>(t192[0]);
					}
					t182 = regs2(t187);
				} else {
					t182 = ib916d68bcc2c1c3e(l, lid0, t132, x1, t164, t181);
				}
				x16 = t182;
				let t193 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t194 = splat(x14);
		res = x7 + t194;
		return res;
	}
	let t195 = splat(2u32);
	let t196 = ceq_r(x6, t195);
	if any(&t196) {
		let t197 = x0 + splat64(48u64);
		let t198: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(48u64 as u64 as usize));
		let t199 = ldj_u64(|j| (t198[j] as *const u8) as *const u8);
		x18 = lo(t199);
		x19 = t7;
		x20 = x3;
		let mut t200 = live;
		loop {
			let t201 = bits(&t200);
			if t201.count_ones() <= 2 {
				let mut t202 = t201;
				while t202 != 0 {
					let j = t202.trailing_zeros() as usize;
					t202 &= t202 - 1;
					let t203 = words4(x0);
					let mut x0_j: *const u8 = ((t203[8 + j] as u64) << 32 | t203[j] as u64) as usize as *const u8;
					let t204 = words2(x18);
					let mut x18_j: u32 = t204[j];
					let t205 = words2(x19);
					let mut x19_j: u32 = t205[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18_j) { break; }
						let mut t206: bool = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t206 {
							t206 = (x0_j.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t207: u32;
						if t206 {
							t207 = 1u32;
						} else {
							t207 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t207);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t208 = words2(x19);
					t208[j] = x19_j as u32;
					x19 = regs2(t208);
				}
				break;
			}
			let t209 = iota(x20);
			let t210 = clt_r(t209, x18);
			t200 = t200 & t210;
			if !any(&t200) { break; }
			let t211 = x0 + splat64(18768u64);
			let t212: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t213: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t209[r])));
			let t214: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t209[r])));
			let t215 = cat_w(t213, t214);
			let t216 = t211 + t215;
			let t217 = t216 + splat64(0u64.wrapping_mul(8u64));
			let t218 = lda_u64(t217, t200);
			let t219 = ne64(t218, splat64((-1i64) as u64));
			let t220 = x0 + splat64(18768u64);
			let t221: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t222: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t209[r])));
			let t223: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t209[r])));
			let t224 = cat_w(t222, t223);
			let t225 = t220 + t224;
			let t226 = t225 + splat64(1u64.wrapping_mul(8u64));
			let t227 = lda_u64(t226, t200);
			let t228 = lt64s(splat64(0i64 as u64), t227);
			let t229 = t219 & t228;
			let mut t230 = Z2;
			let t231 = t200 & t229;
			let t232 = t200 & !t229;
			{
				let t233 = splat(1u32);
				t230 = bsl_r(t231, t233, t230);
			}
			{
				t230 = bsl_r(t232, t7, t230);
			}
			let t234 = x19 + t230;
			x19 = bsl_r(t200, t234, x19);
			let t235 = t200 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t236 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t236);
		let t237 = ne64(x1, splat64(0u64));
		let t238 = ceq_r(t6, t7);
		let t239 = t237 & t238;
		{
			let t240 = splat(x2);
			let t241 = t240 + x7;
			let t242: R<2>;
			let t243 = bits(&t239);
			if t243.count_ones() <= 2 {
				let t244 = words4(x1);
				let t245 = words2(t241);
				let t246 = words2(x19);
				let mut t247 = [0u32; 8];
				let mut t248 = t243;
				while t248 != 0 {
					let j = t248.trailing_zeros() as usize;
					t248 &= t248 - 1;
					let t249 = splat64((((t244[8 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8) as usize as u64);
					let t250 = splat(t245[j]);
					let t251 = splat64((t246[j] as usize).wrapping_mul(1) as u64);
					let t252 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t249, t250, t251);
					t247[j] = vgetq_lane_u32::<0>(t252[0]);
				}
				t242 = regs2(t247);
			} else {
				let t253 = cat_w(lo(x19), Z2);
				t242 = icfbf8716a3017b01(l, lid0, t239, x1, t241, t253);
			}
		}
		let t254 = cat_w(lo(x19), Z2);
		let t255 = iccde66a80b979156(l, lid0, splat(u32::MAX), t254);
		x7 = x7 + t255;
		x21 = 0u32;
		loop {
			let t256 = splat(x21);
			let t257 = clt_r(t256, x18);
			if !any(&t257) { break; }
			x22 = x3.wrapping_add(x21);
			let t258 = iota(x22);
			let t259 = clt_r(t258, x18);
			let t260 = x0 + splat64(18768u64);
			let t261: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t262: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
			let t263: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
			let t264 = cat_w(t262, t263);
			let t265 = t260 + t264;
			let t266 = t265 + splat64(0u64.wrapping_mul(8u64));
			let t267 = lda_u64(t266, splat(u32::MAX));
			let t268 = ne64(t267, splat64((-1i64) as u64));
			let t269 = t259 & t268;
			let t270 = x0 + splat64(18768u64);
			let t271: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
			let t272: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
			let t273: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
			let t274 = cat_w(t272, t273);
			let t275 = t270 + t274;
			let t276 = t275 + splat64(1u64.wrapping_mul(8u64));
			let t277 = lda_u64(t276, splat(u32::MAX));
			let t278 = lt64s(splat64(0i64 as u64), t277);
			x23 = t269 & t278;
			let mut t279 = Z2;
			let t280 = !x23;
			if any(&x23) {
				let t281 = x0 + splat64(18768u64);
				let t282: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t283: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
				let t284: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
				let t285 = cat_w(t283, t284);
				let t286 = t281 + t285;
				let t287 = t286 + splat64(0u64.wrapping_mul(8u64));
				let t288 = lda_u64(t287, x23);
				let t289: R<2>;
				let t290 = bits(&x23);
				if t290.count_ones() <= 2 {
					let t291 = words4(t288);
					let mut t292 = [0u32; 8];
					let mut t293 = t290;
					while t293 != 0 {
						let j = t293.trailing_zeros() as usize;
						t293 &= t293 - 1;
						let t294 = splat64((t291[8 + j] as u64) << 32 | t291[j] as u64);
						let t295 = iccde66a80b979156(l, lid0, splat(u32::MAX), t294);
						t292[j] = vgetq_lane_u32::<0>(t295[0]);
					}
					t289 = regs2(t292);
				} else {
					t289 = iccde66a80b979156(l, lid0, x23, t288);
				}
				let t296 = x0 + splat64(18768u64);
				let t297: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t298: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
				let t299: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
				let t300 = cat_w(t298, t299);
				let t301 = t296 + t300;
				let t302 = t301 + splat64(1u64.wrapping_mul(8u64));
				let t303 = lda_u64(t302, x23);
				let t304: R<2>;
				let t305 = bits(&x23);
				if t305.count_ones() <= 2 {
					let t306 = words4(t303);
					let mut t307 = [0u32; 8];
					let mut t308 = t305;
					while t308 != 0 {
						let j = t308.trailing_zeros() as usize;
						t308 &= t308 - 1;
						let t309 = splat64((t306[8 + j] as u64) << 32 | t306[j] as u64);
						let t310 = iccde66a80b979156(l, lid0, splat(u32::MAX), t309);
						t307[j] = vgetq_lane_u32::<0>(t310[0]);
					}
					t304 = regs2(t307);
				} else {
					t304 = iccde66a80b979156(l, lid0, x23, t303);
				}
				let t311 = t289 + t304;
				t279 = bsl_r(x23, t311, t279);
			}
			{
				t279 = bsl_r(t280, t7, t279);
			}
			let t312 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t279, x3, x4, arg8);
			let t313 = iota(0u32);
			x24_0 = ld_u32((t312.as_ptr() as *const u8) as *const u8, t313, 8);
			x24_4 = ld_u32((t312.as_ptr() as *const u8).wrapping_add(4) as *const u8, t313, 8);
			let t314 = ne64(x1, splat64(0u64));
			let t315 = t314 & x23;
			{
				let t316 = splat(x2);
				let t317 = t316 + x7;
				let t318 = t317 + x24_0;
				let t319 = x0 + splat64(18768u64);
				let t320: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t321: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
				let t322: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
				let t323 = cat_w(t321, t322);
				let t324 = t319 + t323;
				let t325 = t324 + splat64(0u64.wrapping_mul(8u64));
				let t326 = lda_u64(t325, t315);
				let t327: R<2>;
				let t328 = bits(&t315);
				if t328.count_ones() <= 2 {
					let t329 = words4(x1);
					let t330 = words2(t318);
					let t331 = words4(t326);
					let mut t332 = [0u32; 8];
					let mut t333 = t328;
					while t333 != 0 {
						let j = t333.trailing_zeros() as usize;
						t333 &= t333 - 1;
						let t334 = splat64((((t329[8 + j] as u64) << 32 | t329[j] as u64) as usize as *const u8) as usize as u64);
						let t335 = splat(t330[j]);
						let t336 = splat64((t331[8 + j] as u64) << 32 | t331[j] as u64);
						let t337 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t334, t335, t336);
						t332[j] = vgetq_lane_u32::<0>(t337[0]);
					}
					t327 = regs2(t332);
				} else {
					t327 = icfbf8716a3017b01(l, lid0, t315, x1, t318, t326);
				}
				let t338 = x0 + splat64(18768u64);
				let t339: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(18768u64 as u64 as usize));
				let t340: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(t258[r])));
				let t341: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(t258[r])));
				let t342 = cat_w(t340, t341);
				let t343 = t338 + t342;
				let t344 = t343 + splat64(1u64.wrapping_mul(8u64));
				let t345 = lda_u64(t344, t315);
				let t346: R<2>;
				let t347 = bits(&t315);
				if t347.count_ones() <= 2 {
					let t348 = words4(x1);
					let t349 = words2(t327);
					let t350 = words4(t345);
					let mut t351 = [0u32; 8];
					let mut t352 = t347;
					while t352 != 0 {
						let j = t352.trailing_zeros() as usize;
						t352 &= t352 - 1;
						let t353 = splat64((((t348[8 + j] as u64) << 32 | t348[j] as u64) as usize as *const u8) as usize as u64);
						let t354 = splat(t349[j]);
						let t355 = splat64((t350[8 + j] as u64) << 32 | t350[j] as u64);
						let t356 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t353, t354, t355);
						t351[j] = vgetq_lane_u32::<0>(t356[0]);
					}
					t346 = regs2(t351);
				} else {
					t346 = icfbf8716a3017b01(l, lid0, t315, x1, t327, t345);
				}
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	let t357 = splat(1u32);
	x25 = ceq_r(x6, t357);
	let mut t358 = Z4;
	let t359 = !x25;
	{
		let t360 = x0 + splat64(2384u64);
		let t361: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(2384u64 as u64 as usize));
		t358 = bsl_w(x25, t360, t358);
	}
	{
		let t362 = x0 + splat64(51536u64);
		let t363: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(51536u64 as u64 as usize));
		t358 = bsl_w(t359, t362, t358);
	}
	x26 = t358;
	let t364 = addrs_w(x26, splat(u32::MAX));
	let mut t365 = Z2;
	let t366 = !x25;
	{
		let t367 = splat(4096u32);
		t365 = bsl_r(x25, t367, t365);
	}
	{
		let t368 = splat(8192u32);
		t365 = bsl_r(t366, t368, t365);
	}
	x27 = t365;
	x28 = t7;
	x29 = x3;
	let mut t369 = live;
	loop {
		let t370 = bits(&t369);
		if t370.count_ones() <= 2 {
			let mut t371 = t370;
			while t371 != 0 {
				let j = t371.trailing_zeros() as usize;
				t371 &= t371 - 1;
				let t372 = words4(x26);
				let mut x26_j: *const u8 = ((t372[8 + j] as u64) << 32 | t372[j] as u64) as usize as *const u8;
				let t373 = words2(x27);
				let mut x27_j: u32 = t373[j];
				let t374 = words2(x28);
				let mut x28_j: u32 = t374[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27_j) { break; }
					let t375: u32;
					if (((x26_j.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t375 = 1u32;
					} else {
						t375 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t375);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t376 = words2(x28);
				t376[j] = x28_j as u32;
				x28 = regs2(t376);
			}
			break;
		}
		let t377 = iota(x29);
		let t378 = clt_r(t377, x27);
		t369 = t369 & t378;
		if !any(&t369) { break; }
		let t379: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t377[r])));
		let t380: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t377[r])));
		let t381 = cat_w(t379, t380);
		let t382 = x26 + t381;
		let t383 = lda_u32(t382, t369);
		let t384 = cne_r(t383, t7);
		let mut t385 = Z2;
		let t386 = t369 & t384;
		let t387 = t369 & !t384;
		{
			t385 = bsl_r(t386, t357, t385);
		}
		{
			t385 = bsl_r(t387, t7, t385);
		}
		let t388 = x28 + t385;
		x28 = bsl_r(t369, t388, x28);
		let t389 = t369 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t390 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t390);
	let t391 = ne64(x1, splat64(0u64));
	let t392 = ceq_r(t6, t7);
	let t393 = t391 & t392;
	{
		let t394 = splat(x2);
		let t395 = t394 + x7;
		let t396: R<2>;
		let t397 = bits(&t393);
		if t397.count_ones() <= 2 {
			let t398 = words4(x1);
			let t399 = words2(t395);
			let t400 = words2(x28);
			let mut t401 = [0u32; 8];
			let mut t402 = t397;
			while t402 != 0 {
				let j = t402.trailing_zeros() as usize;
				t402 &= t402 - 1;
				let t403 = splat64((((t398[8 + j] as u64) << 32 | t398[j] as u64) as usize as *const u8) as usize as u64);
				let t404 = splat(t399[j]);
				let t405 = splat64((t400[j] as usize).wrapping_mul(1) as u64);
				let t406 = icfbf8716a3017b01(l, lid0, splat(u32::MAX), t403, t404, t405);
				t401[j] = vgetq_lane_u32::<0>(t406[0]);
			}
			t396 = regs2(t401);
		} else {
			let t407 = cat_w(lo(x28), Z2);
			t396 = icfbf8716a3017b01(l, lid0, t393, x1, t395, t407);
		}
		x30 = t396;
		let t408 = x25 & t393;
		if any(&t408) {
			let t409 = x0 + splat64(24u64);
			let t410: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
			let t411 = ldj_u64(|j| (t410[j] as *const u8) as *const u8);
			let t412: R<4>;
			let t413 = bits(&t393);
			if t413.count_ones() <= 2 {
				let t414 = words4(t411);
				let mut t415 = [0u32; 16];
				let mut t416 = t413;
				while t416 != 0 {
					let j = t416.trailing_zeros() as usize;
					t416 &= t416 - 1;
					let t417 = splat64((((t414[8 + j] as u64) << 32 | t414[j] as u64) as i64) as u64);
					let t418 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t417);
					t415[j] = vgetq_lane_u32::<0>(t418[0]);
					t415[8 + j] = vgetq_lane_u32::<0>(t418[2]);
				}
				t412 = regs4(t415);
			} else {
				t412 = i26baeda43a1752b9(l, lid0, t393, t411);
			}
			let t419: R<2>;
			let t420 = bits(&t393);
			if t420.count_ones() <= 2 {
				let t421 = words4(x1);
				let t422 = words2(x30);
				let t423 = words4(t412);
				let mut t424 = [0u32; 8];
				let mut t425 = t420;
				while t425 != 0 {
					let j = t425.trailing_zeros() as usize;
					t425 &= t425 - 1;
					let t426 = splat64((((t421[8 + j] as u64) << 32 | t421[j] as u64) as usize as *const u8) as usize as u64);
					let t427 = splat(t422[j]);
					let t428 = splat64((t423[8 + j] as u64) << 32 | t423[j] as u64);
					let t429 = ib916d68bcc2c1c3e(l, lid0, splat(u32::MAX), t426, t427, t428);
					t424[j] = vgetq_lane_u32::<0>(t429[0]);
				}
				t419 = regs2(t424);
			} else {
				t419 = ib916d68bcc2c1c3e(l, lid0, t393, x1, x30, t412);
			}
		}
	}
	let t430 = cat_w(lo(x28), Z2);
	let t431 = iccde66a80b979156(l, lid0, splat(u32::MAX), t430);
	let mut t432 = Z2;
	let t433 = !x25;
	if any(&x25) {
		let t434 = x0 + splat64(24u64);
		let t435: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(24u64 as u64 as usize));
		let t436 = ldj_u64(|j| (t435[j] as *const u8) as *const u8);
		let t437: R<4>;
		let t438 = bits(&x25);
		if t438.count_ones() <= 2 {
			let t439 = words4(t436);
			let mut t440 = [0u32; 16];
			let mut t441 = t438;
			while t441 != 0 {
				let j = t441.trailing_zeros() as usize;
				t441 &= t441 - 1;
				let t442 = splat64((((t439[8 + j] as u64) << 32 | t439[j] as u64) as i64) as u64);
				let t443 = i26baeda43a1752b9(l, lid0, splat(u32::MAX), t442);
				t440[j] = vgetq_lane_u32::<0>(t443[0]);
				t440[8 + j] = vgetq_lane_u32::<0>(t443[2]);
			}
			t437 = regs4(t440);
		} else {
			t437 = i26baeda43a1752b9(l, lid0, x25, t436);
		}
		let t444: R<2>;
		let t445 = bits(&x25);
		if t445.count_ones() <= 2 {
			let t446 = words4(t437);
			let mut t447 = [0u32; 8];
			let mut t448 = t445;
			while t448 != 0 {
				let j = t448.trailing_zeros() as usize;
				t448 &= t448 - 1;
				let t449 = splat64((t446[8 + j] as u64) << 32 | t446[j] as u64);
				let t450 = i005315b70f6ef787(l, lid0, splat(u32::MAX), t449);
				t447[j] = t450;
			}
			t444 = regs2(t447);
		} else {
			let t451 = i005315b70f6ef787(l, lid0, x25, t437);
			t444 = splat(t451);
		}
		t432 = bsl_r(x25, t444, t432);
	}
	{
		t432 = bsl_r(t433, t7, t432);
	}
	let t452 = t431 + t432;
	x7 = x7 + t452;
	res = i9c2132ca78dc1e4d(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `replaced_one`.
pub(super) unsafe fn i5aa129c70db7c8ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<4>, x3: R<2>, x4: u32, x5: u32, x6: R<4>, x7: R<2>) -> R<2> {
	let mut x8 = [[0u8; 112]; 8];
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x9, mut x10, mut x11, mut x14] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3a9a1e2bf6fa96be(l, lid0, live, x2, x3);
	let t1 = splat(0i32 as u32);
	let t2: R<2> = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(t0[r]), vreinterpretq_s32_u32(t1[r]))));
	let t3 = live & t2;
	{
		let t4 = Z2;
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<4>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x2);
			let t8 = words2(x3);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8) as usize as u64);
				let t12 = splat(t8[j]);
				let t13 = Z2;
				let t14 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t11, t12, t13);
				t9[j] = vgetq_lane_u32::<0>(t14[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t14[2]);
			}
			t5 = regs4(t9);
		} else {
			let t15 = Z2;
			t5 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t15);
		}
		let t16 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t5);
		let t17 = words2(live);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
		let t18 = iota(0u32);
		let t19: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
		let t20: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
		let t21 = cat_w(lo(t19), lo(t20));
		let t22 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t21;
		let t23 = cat_w(lo(t22), hi(t22));
		x9 = i375e0d51641a6f66(l, lid0, live, t23);
		let mut t24 = live;
		loop {
			let t25 = splat(4294967295u32);
			let t26 = cne_r(x9, t25);
			t24 = t24 & t26;
			if !any(&t24) { break; }
			let t27 = i0f6a8e700794dfa4(l, lid0, t24, arg0, x1, x9, x2, x3, x4);
			let t28 = t24 & t27;
			{
				let t29 = Z2;
				res = bsl_r(t28, t29, res);
				live = live & !t28;
			}
			let t30 = t24 & live;
			let t31: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
			let t32: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
			let t33 = cat_w(lo(t31), lo(t32));
			let t34 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			x9 = i375e0d51641a6f66(l, lid0, t30, t35);
			t24 = t24 & live;
		}
		if any(&live) {
			let t36 = Z2;
			x10 = t36;
			if ((x5) > (0u32)) {
				let t37: R<4>;
				let t38 = bits(&live);
				if t38.count_ones() <= 2 {
					let t39 = words4(x2);
					let t40 = words2(x3);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = splat64((((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8) as usize as u64);
						let t44 = splat(t40[j]);
						let t45 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t43, t44, t36);
						t41[j] = vgetq_lane_u32::<0>(t45[0]);
						t41[8 + j] = vgetq_lane_u32::<0>(t45[2]);
					}
					t37 = regs4(t41);
				} else {
					t37 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t36);
				}
				let t46 = i29449ef87ecca910(l, lid0, live, arg0, x1, 0u32, t37);
				let t47 = words2(live);
				for j in 0..8 { if t47[j] != 0 { core::ptr::copy(((t46.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)), ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *mut u8, 112); } }
				let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
				let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
				let t50 = cat_w(lo(t48), lo(t49));
				let t51 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t50;
				let t52 = cat_w(lo(t51), hi(t51));
				x11 = i375e0d51641a6f66(l, lid0, live, t52);
				let mut t53 = live;
				loop {
					let t54 = splat(4294967295u32);
					let t55 = cne_r(x11, t54);
					t53 = t53 & t55;
					if !any(&t53) { break; }
					let t56 = i0f6a8e700794dfa4(l, lid0, t53, arg0, x1, x11, x2, x3, x5);
					let t57 = t53 & t56;
					if any(&t57) {
						let t58 = ne64(x6, splat64(0u64));
						let t59 = t58 & t57;
						if any(&t59) {
							x12 = 0u32;
							loop {
								if !(x12 < x4) { break; }
								let t60 = x7 + x10;
								let t61 = splat64(arg0 as usize as u64);
								let t62 = splat(x1);
								let t63 = splat(x12);
								let t64 = icd93a33c675e0c2e(l, lid0, t57, t61, t62, x11, t63);
								let t65 = bits(&t57);
								if t65.count_ones() <= 2 {
									let t66 = words4(x6);
									let t67 = words2(t60);
									let t68 = words4(t64);
									let mut t69 = t65;
									while t69 != 0 {
										let j = t69.trailing_zeros() as usize;
										t69 &= t69 - 1;
										let t70 = splat64((((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8) as usize as u64);
										let t71 = splat(t67[j]);
										let t72 = splat64((((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64) as u64);
										iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t70, t71, x12, t72);
									}
								} else {
									iedffcc8985d70d1a(l, lid0, t57, x6, t60, x12, t64);
								}
								let t73 = x12;
								x12 = x12.wrapping_add(1u32);
							}
							let t74 = x7 + x10;
							let t75 = bits(&t57);
							if t75.count_ones() <= 2 {
								let t76 = words4(x6);
								let t77 = words2(t74);
								let mut t78 = t75;
								while t78 != 0 {
									let j = t78.trailing_zeros() as usize;
									t78 &= t78 - 1;
									let t79 = splat64((((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8) as usize as u64);
									let t80 = splat(t77[j]);
									let t81 = splat((-1i32) as u32);
									ieb155301f9059575(l, lid0, splat(u32::MAX), t79, t80, t81);
								}
							} else {
								let t82 = splat((-1i32) as u32);
								ieb155301f9059575(l, lid0, t57, x6, t74, t82);
							}
						}
						let t83 = x10;
						x10 = x10 - t57;
					}
					let t84 = t53 & live;
					let t85: R<2> = R(core::array::from_fn(|r| vmulq_u32(t18[r], vdupq_n_u32(112))));
					let t86: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t18[r], vdupq_n_u32(112))));
					let t87 = cat_w(lo(t85), lo(t86));
					let t88 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t87;
					let t89 = cat_w(lo(t88), hi(t88));
					x11 = i375e0d51641a6f66(l, lid0, t84, t89);
				}
			} else {
				x13 = 0u32;
				let t90: R<2>;
				let t91 = bits(&live);
				if t91.count_ones() <= 2 {
					let mut t92 = [0u32; 8];
					let mut t93 = t91;
					while t93 != 0 {
						let j = t93.trailing_zeros() as usize;
						t93 &= t93 - 1;
						let t94 = i161e9e68252a271d(l, lid0, splat(u32::MAX), arg0, x1);
						t92[j] = t94;
					}
					t90 = regs2(t92);
				} else {
					let t95 = i161e9e68252a271d(l, lid0, live, arg0, x1);
					t90 = splat(t95);
				}
				x14 = t90;
				loop {
					let t96 = splat(x13);
					let t97 = clt_r(t96, x14);
					let t98 = t97 & live;
					if !any(&t98) { break; }
					let t99 = splat64(arg0 as usize as u64);
					let t100 = splat(x1);
					let t101 = splat(x13);
					let t102 = i5d33d2aa01d32f85(l, lid0, live, t99, t100, t101);
					let t103 = live & t102;
					if any(&t103) {
						let t104 = ne64(x6, splat64(0u64));
						let t105 = t104 & t103;
						if any(&t105) {
							x15 = 0u32;
							loop {
								if !(x15 < x4) { break; }
								let t106 = x7 + x10;
								let t107 = splat64(arg0 as usize as u64);
								let t108 = splat(x1);
								let t109 = splat(x13);
								let t110 = splat(x15);
								let t111 = icd93a33c675e0c2e(l, lid0, t103, t107, t108, t109, t110);
								let t112 = bits(&t103);
								if t112.count_ones() <= 2 {
									let t113 = words4(x6);
									let t114 = words2(t106);
									let t115 = words4(t111);
									let mut t116 = t112;
									while t116 != 0 {
										let j = t116.trailing_zeros() as usize;
										t116 &= t116 - 1;
										let t117 = splat64((((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8) as usize as u64);
										let t118 = splat(t114[j]);
										let t119 = splat64((((t115[8 + j] as u64) << 32 | t115[j] as u64) as i64) as u64);
										iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t117, t118, x15, t119);
									}
								} else {
									iedffcc8985d70d1a(l, lid0, t103, x6, t106, x15, t111);
								}
								let t120 = x15;
								x15 = x15.wrapping_add(1u32);
							}
							let t121 = x7 + x10;
							let t122 = bits(&t103);
							if t122.count_ones() <= 2 {
								let t123 = words4(x6);
								let t124 = words2(t121);
								let mut t125 = t122;
								while t125 != 0 {
									let j = t125.trailing_zeros() as usize;
									t125 &= t125 - 1;
									let t126 = splat64((((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8) as usize as u64);
									let t127 = splat(t124[j]);
									let t128 = splat((-1i32) as u32);
									ieb155301f9059575(l, lid0, splat(u32::MAX), t126, t127, t128);
								}
							} else {
								let t129 = splat((-1i32) as u32);
								ieb155301f9059575(l, lid0, t103, x6, t121, t129);
							}
						}
						let t130 = x10;
						x10 = x10 - t103;
					}
					let t131 = x13;
					x13 = x13.wrapping_add(1u32);
				}
			}
			let t132 = ne64(x6, splat64(0u64));
			let t133 = t132 & live;
			if any(&t133) {
				x16 = 0u32;
				loop {
					if !(x16 < x4) { break; }
					let t134 = x7 + x10;
					let t135: R<4>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = words4(x2);
						let t138 = words2(x3);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141 = splat64((((t137[8 + j] as u64) << 32 | t137[j] as u64) as usize as *const u8) as usize as u64);
							let t142 = splat(t138[j]);
							let t143 = splat(x16);
							let t144 = i1c5ec8f209decd30(l, lid0, splat(u32::MAX), t141, t142, t143);
							t139[j] = vgetq_lane_u32::<0>(t144[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t144[2]);
						}
						t135 = regs4(t139);
					} else {
						let t145 = splat(x16);
						t135 = i1c5ec8f209decd30(l, lid0, live, x2, x3, t145);
					}
					let t146 = bits(&live);
					if t146.count_ones() <= 2 {
						let t147 = words4(x6);
						let t148 = words2(t134);
						let t149 = words4(t135);
						let mut t150 = t146;
						while t150 != 0 {
							let j = t150.trailing_zeros() as usize;
							t150 &= t150 - 1;
							let t151 = splat64((((t147[8 + j] as u64) << 32 | t147[j] as u64) as usize as *const u8) as usize as u64);
							let t152 = splat(t148[j]);
							let t153 = splat64((((t149[8 + j] as u64) << 32 | t149[j] as u64) as i64) as u64);
							iedffcc8985d70d1a(l, lid0, splat(u32::MAX), t151, t152, x16, t153);
						}
					} else {
						iedffcc8985d70d1a(l, lid0, live, x6, t134, x16, t135);
					}
					let t154 = x16;
					x16 = x16.wrapping_add(1u32);
				}
				let t155 = x7 + x10;
				let t156 = bits(&live);
				if t156.count_ones() <= 2 {
					let t157 = words4(x6);
					let t158 = words2(t155);
					let mut t159 = t156;
					while t159 != 0 {
						let j = t159.trailing_zeros() as usize;
						t159 &= t159 - 1;
						let t160 = splat64((((t157[8 + j] as u64) << 32 | t157[j] as u64) as usize as *const u8) as usize as u64);
						let t161 = splat(t158[j]);
						let t162 = splat(1i32 as u32);
						ieb155301f9059575(l, lid0, splat(u32::MAX), t160, t161, t162);
					}
				} else {
					let t163 = splat(1i32 as u32);
					ieb155301f9059575(l, lid0, live, x6, t155, t163);
				}
			}
			let t164 = splat(1u32);
			let t165 = x10 + t164;
			res = bsl_r(live, t165, res);
			live = live & !live;
		}
	}
	res
}

/// `merge_digests_items_n`.
pub(super) unsafe fn i5aec4d7c40684d69(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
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
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let mut t17 = [0u32; 8];
			let mut t18 = t16;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
				let t20 = i09079509f58307b1(l, lid0, splat(u32::MAX), t19);
				t17[j] = t20;
			}
			t15 = regs2(t17);
		} else {
			t15 = i64061235876550ca(l, lid0, t13, t6.as_ptr() as *const u8, 0u32);
		}
		let t21 = splat(64u32);
		let t22 = t15 + t21;
		let t23 = splat(1u32);
		let t24 = t22 - t23;
		let t25: R<2> = R(core::array::from_fn(|r| vshlq_u32(t24[r], vdupq_n_s32(-6))));
		t11 = bsl_r(t13, t25, t11);
	}
	res = t11;
	return res;
}

/// `phase_ixoffs`.
pub(super) unsafe fn i5aeed5284be068e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: *const u8, x3: R<2>, x4: R<2>) {
    let a0: u32 = (x2.wrapping_add(196usize) as *const u32).read_unaligned();
    let a1: u32 = (x2.wrapping_add(188usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a3: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(a0.wrapping_add(1u32));
	let mut t1x = [0u32; 8];
	let mut t1y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), t0[r]); }
	for j in 0..8 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4))]);
	let t2 = splat(a0.wrapping_add(1u32));
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x4[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_rem(t3y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	x7 = i2b170609c6dafd00(l, lid0, live, x0, x2, x5);
	let t4 = ied74c4a31b290486(l, lid0, live, x0, x2, x5);
	let t5 = live & t4;
	{
		live = live & !t5;
	}
	if any(&live) {
		x8 = Z2;
		let t6 = splat(a1);
		x9 = t6;
		let mut t7 = live;
		loop {
			let t8 = bits(&t7);
			if t8.count_ones() <= 2 {
				let mut t9 = t8;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = words2(x3);
					let mut x3_j: u32 = t10[j];
					let t11 = words2(x5);
					let mut x5_j: u32 = t11[j];
					let t12 = words2(x6);
					let mut x6_j: u32 = t12[j];
					let t13 = words2(x8);
					let mut x8_j: u32 = t13[j];
					let t14 = words2(x9);
					let mut x9_j: u32 = t14[j];
					let t15 = words2(x10);
					let mut x10_j: u32 = t15[j];
					let t16 = words2(x11);
					let mut x11_j: u32 = t16[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = (a2.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(a1).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((a2.wrapping_add((((a3).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & ((a0).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t17 = words2(x8);
					t17[j] = x8_j as u32;
					x8 = regs2(t17);
					let mut t18 = words2(x9);
					t18[j] = x9_j as u32;
					x9 = regs2(t18);
					let mut t19 = words2(x10);
					t19[j] = x10_j as u32;
					x10 = regs2(t19);
					let mut t20 = words2(x11);
					t20[j] = x11_j as u32;
					x11 = regs2(t20);
				}
				break;
			}
			let t21 = clt_r(x8, x9);
			t7 = t7 & t21;
			if !any(&t7) { break; }
			let t22 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t22[r], vdupq_n_s32(-1))));
			let t23 = x5 * t6;
			let t24 = t23 + x10;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = x3 + t26;
			let t28 = ix_on(t7, t27);
			x11 = ld_u32(a2 as *const u8, t28, 1);
			let t29 = splat(8u32);
			let t30 = t29 * x11;
			let t31 = splat(a3);
			let t32 = t31 + t30;
			let t33 = ix_on(t7, t32);
			let t34 = ld_u64(a2 as *const u8, t33, 1);
			let t35: R<2> = lo(t34);
			let t36 = splat(a0.wrapping_sub(1u32));
			let t37 = t35 & t36;
			let t38 = clt_r(t37, x6);
			let t39 = t7 & t38;
			{
				let t40 = splat(1u32);
				let t41 = x10 + t40;
				x8 = bsl_r(t39, t41, x8);
			}
			let t42 = t7 & !t38;
			{
				x9 = bsl_r(t42, x10, x9);
			}
		}
		let t43 = splat(32u32);
		let t44 = x7 + t43;
		let t45 = i1c43e472eaa43ec5(l, lid0, live, x0, t44, 4u32);
		let t46 = splat(4u32);
		let t47 = t46 * x6;
		let t48 = t45 + t47;
		let t49: R<2> = lo(t48);
		let t50 = x0 + cat_w(t49, Z2);
		sta_u32(t50, live, x8);
	}
}

/// `text_unicode`.
pub(super) unsafe fn i5afd0da7ddce97c2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: R<2> = lo(x2);
	let t7 = t5 + cat_w(t6, Z2);
	let t8 = lda_u8(t7, live);
	let t9 = splat(123i32 as u32);
	let t10 = ceq_r(t8, t9);
	let t11 = t3 & t10;
	let t12 = live & t11;
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = x2 + t13;
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words2(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(24)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t19 { break; }
						let t20 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t21 = words2(x4);
					t21[j] = x4_j as u32;
					x4 = regs2(t21);
				}
				break;
			}
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: R<2> = lo(x4);
			let t28 = t26 + cat_w(t27, Z2);
			let t29 = lda_u8(t28, t15);
			let t30 = splat(125i32 as u32);
			let t31 = cne_r(t29, t30);
			let t32 = t24 & t31;
			t15 = t15 & t32;
			if !any(&t15) { break; }
			let t33 = t15 & live;
			let t34 = x4;
			x4 = x4 - t33;
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = Z2;
		let t39 = t12 & t37;
		let t40 = t12 & !t37;
		{
			let t41 = x4 + t13;
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = live & !t11;
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 24);
		let t47: R<2>;
		let t48 = bits(&t42);
		if t48.count_ones() <= 2 {
			let t49 = words4(t44);
			let t50 = words2(x2);
			let t51 = words2(t46);
			let mut t52 = [0u32; 8];
			let mut t53 = t48;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = splat64((((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8) as usize as u64);
				let t55 = splat(t50[j]);
				let t56 = splat(t51[j]);
				let t57 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t54, t55, t56, 4u32);
				t52[j] = vgetq_lane_u32::<0>(t57[0]);
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t58 = splat(4294967295u32);
		let t59 = ceq_r(x4, t58);
		let t60 = t42 & t59;
		{
			res = bsl_r(t60, t58, res);
			live = live & !t60;
		}
	}
	if any(&live) {
		let t61 = ix_on(live, t0);
		let t62 = ld_u64(x0b as *const u8, t61, 24);
		let t63: R<2>;
		let t64 = bits(&live);
		if t64.count_ones() <= 2 {
			let t65 = words4(t62);
			let t66 = words2(x3);
			let t67 = words2(x4);
			let mut t68 = [0u32; 8];
			let mut t69 = t64;
			while t69 != 0 {
				let j = t69.trailing_zeros() as usize;
				t69 &= t69 - 1;
				let t70 = splat64((((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8) as usize as u64);
				let t71 = splat(t66[j]);
				let t72 = splat(t67[j]);
				let t73 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t70, t71, t72);
				t68[j] = vgetq_lane_u32::<0>(t73[0]);
			}
			t63 = regs2(t68);
		} else {
			t63 = i3e28a35b8784092f(l, lid0, live, t62, x3, x4);
		}
		x6 = t63;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t74 = splat(4294967295u32);
		let t75 = ceq_r(x6, t74);
		let t76 = live & t75;
		{
			res = bsl_r(t76, t74, res);
			live = live & !t76;
		}
		if any(&live) {
			let t77 = splat(55296u32);
			let t78 = cge_r(x6, t77);
			let t79 = splat(56320u32);
			let t80 = clt_r(x6, t79);
			let t81 = t78 & t80;
			let t82 = splat(1u32);
			let t83 = x5 + t82;
			let t84 = ix_on(live, t0);
			let t85 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t84, 24);
			let t86 = clt_r(t83, t85);
			let t87 = t81 & t86;
			let t88 = ix_on(live, t0);
			let t89 = ld_u64(x0b as *const u8, t88, 24);
			let t90: R<2> = lo(x5);
			let t91 = t89 + cat_w(t90, Z2);
			let t92 = lda_u8(t91, live);
			let t93 = splat(92i32 as u32);
			let t94 = ceq_r(t92, t93);
			let t95 = t87 & t94;
			let t96 = ix_on(live, t0);
			let t97 = ld_u64(x0b as *const u8, t96, 24);
			let t98 = x5 + t82;
			let t99: R<2> = lo(t98);
			let t100 = t97 + cat_w(t99, Z2);
			let t101 = lda_u8(t100, live);
			let t102 = splat(117i32 as u32);
			let t103 = ceq_r(t101, t102);
			let t104 = t95 & t103;
			let t105 = live & t104;
			if any(&t105) {
				let t106 = ix_on(t105, t0);
				let t107 = ld_u64(x0b as *const u8, t106, 24);
				let t108 = splat(2u32);
				let t109 = x5 + t108;
				let t110 = ix_on(t105, t0);
				let t111 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t110, 24);
				let t112: R<2>;
				let t113 = bits(&t105);
				if t113.count_ones() <= 2 {
					let t114 = words4(t107);
					let t115 = words2(t109);
					let t116 = words2(t111);
					let mut t117 = [0u32; 8];
					let mut t118 = t113;
					while t118 != 0 {
						let j = t118.trailing_zeros() as usize;
						t118 &= t118 - 1;
						let t119 = splat64((((t114[8 + j] as u64) << 32 | t114[j] as u64) as usize as *const u8) as usize as u64);
						let t120 = splat(t115[j]);
						let t121 = splat(t116[j]);
						let t122 = ia06205cb649db67e(l, lid0, splat(u32::MAX), t119, t120, t121, 4u32);
						t117[j] = vgetq_lane_u32::<0>(t122[0]);
					}
					t112 = regs2(t117);
				} else {
					t112 = ia06205cb649db67e(l, lid0, t105, t107, t109, t111, 4u32);
				}
				x7 = t112;
				let t123 = ceq_r(x7, t74);
				let mut t124 = Z2;
				let t125 = t105 & t123;
				let t126 = t105 & !t123;
				{
					t124 = bsl_r(t125, t74, t124);
				}
				if any(&t126) {
					let t127 = ix_on(t126, t0);
					let t128 = ld_u64(x0b as *const u8, t127, 24);
					let t129 = x5 + t108;
					let t130: R<2>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = words4(t128);
						let t133 = words2(t129);
						let t134 = words2(x7);
						let mut t135 = [0u32; 8];
						let mut t136 = t131;
						while t136 != 0 {
							let j = t136.trailing_zeros() as usize;
							t136 &= t136 - 1;
							let t137 = splat64((((t132[8 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8) as usize as u64);
							let t138 = splat(t133[j]);
							let t139 = splat(t134[j]);
							let t140 = i3e28a35b8784092f(l, lid0, splat(u32::MAX), t137, t138, t139);
							t135[j] = vgetq_lane_u32::<0>(t140[0]);
						}
						t130 = regs2(t135);
					} else {
						t130 = i3e28a35b8784092f(l, lid0, t126, t128, t129, x7);
					}
					t124 = bsl_r(t126, t130, t124);
				}
				x8 = t124;
				let t141 = cge_r(x8, t79);
				let t142 = splat(57344u32);
				let t143 = clt_r(x8, t142);
				let t144 = t141 & t143;
				let t145 = t105 & t144;
				if any(&t145) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t145, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t146 = x6 - t77;
					let t147: R<2> = R(core::array::from_fn(|r| vshlq_u32(t146[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t148 = splat(65536u32);
					let t149 = t148 + t147;
					let t150 = x8 - t79;
					let t151 = t149 + t150;
					res = bsl_r(t145, t151, res);
					live = live & !t145;
				}
			}
			if any(&live) {
				let t152: R<2>;
				let t153 = bits(&live);
				if t153.count_ones() <= 2 {
					let t154 = words2(x6);
					let mut t155 = [0u32; 8];
					let mut t156 = t153;
					while t156 != 0 {
						let j = t156.trailing_zeros() as usize;
						t156 &= t156 - 1;
						let t157 = splat(t154[j]);
						let t158 = i39de85c81bc55f60(l, lid0, splat(u32::MAX), t157);
						t155[j] = vgetq_lane_u32::<0>(t158[0]);
					}
					t152 = regs2(t155);
				} else {
					t152 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t159 = Z2;
				let t160 = live & t152;
				let t161 = live & !t152;
				{
					t159 = bsl_r(t160, x6, t159);
				}
				{
					t159 = bsl_r(t161, t74, t159);
				}
				res = bsl_r(live, t159, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i5cc56717bc2e52cd(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = ic54c08a21d158e23(l, lid0, live, t0, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<4>; 21])), x1);
	return res;
}

/// `state_live`.
pub(super) unsafe fn i5d33d2aa01d32f85(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x5] = [Z2; 2];
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = i4f33b62979af996e(l, lid0, live, x0, x3);
		x4 = ibe79bed9171ef447(l, lid0, live, t4.as_ptr() as *const u8, 0u32, x2);
		x5 = x1;
		let mut t5 = live;
		loop {
			let t6 = cne_r(x5, x3);
			t5 = t5 & t6;
			if !any(&t5) { break; }
			let t7 = i4f33b62979af996e(l, lid0, t5, x0, x5);
			let t8 = ie6bdfd49698c683c(l, lid0, t5, t7.as_ptr() as *const u8, 0u32, x4, x2);
			let t9 = t5 & t8;
			{
				let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t9, t10, res);
				live = live & !t9;
			}
			let t11 = t5 & live;
			if any(&t11) {
				let t12 = iota(0u32);
				let t13 = ix_on(t11, t12);
				x5 = ld_u32((t7.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t13, 64);
			}
			let t14 = t5 & live;
			t5 = t5 & live;
		}
		if any(&live) {
			let t15 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t15, res);
			live = live & !live;
		}
	}
	res
}

