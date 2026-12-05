//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i53377d6d21872e80(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x19: bool = false;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x44: u32 = 0;
	let mut x59: u32 = 0;
	let mut x68: u32 = 0;
	let mut x79: u32 = 0;
	let mut x87: u32 = 0;
	let [mut x11, mut x15, mut x16, mut x17, mut x18, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x29, mut x31, mut x33, mut x34, mut x35, mut x36, mut x38, mut x39, mut x41, mut x45, mut x47, mut x52, mut x53, mut x54, mut x55, mut x56, mut x57, mut x58, mut x60, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x76, mut x77, mut x78, mut x80, mut x82, mut x83, mut x84, mut x85, mut x86, mut x88, mut x90, mut x91, mut x92, mut x93] = [Z2; 56];
	let [mut x8, mut x9, mut x10, mut x12, mut x13, mut x14, mut x20, mut x21, mut x28, mut x32, mut x43, mut x46, mut x48, mut x49, mut x50, mut x51, mut x61, mut x75, mut x81, mut x89] = [Z4; 20];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0783555482ba722f(l, lid0, live, x0, x2);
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
		let t7 = Z2;
		x8 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t7);
		let t8 = splat(1u32);
		x9 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t8);
		let t9 = splat(2u32);
		x10 = i6fd4fd02b9903dc0(l, lid0, live, t5, t6, x2, t9);
		x11 = ifaaddb657c01ec76(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t10 = splat64(t16 as u64);
		}
		x12 = t10;
		let t17: R<4>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let mut t19 = [0u32; 16];
			let mut t20 = t18;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t17 = splat64(t23 as u64);
		}
		x13 = t17;
		let t24: R<4>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let mut t26 = [0u32; 16];
			let mut t27 = t25;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t24 = regs4(t26);
		} else {
			let t30 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t24 = splat64(t30 as u64);
		}
		x14 = t24;
		x15 = t1;
		x16 = t1;
		x17 = t7;
		x18 = t7;
		x19 = 1i32 != 0;
		let t31 = splat64(0i64 as u64);
		x20 = t31;
		x21 = t31;
		x22 = i0394297a2d3236d8(l, lid0, live, x0, x8, x9, 1i32 != 0, t31, t31);
		let mut t32 = live;
		loop {
			let t33 = cne_r(x22, t1);
			t32 = t32 & t33;
			if !any(&t32) { break; }
			x20 = i1402d12c24b15e5d(l, lid0, t32, x0, x22);
			x21 = ic73746ec1e691f71(l, lid0, t32, x0, x22);
			x19 = 0i32 != 0;
			let t34 = splat(a2);
			let t35 = splat(4u32);
			let t36 = i6fd4fd02b9903dc0(l, lid0, t32, t5, t34, x22, t35);
			let t37: R<2>;
			let t38 = bits(&t32);
			if t38.count_ones() <= 2 {
				let t39 = words4(t36);
				let mut t40 = [0u32; 8];
				let mut t41 = t38;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t37 = regs2(t40);
			} else {
				let t43 = splat64(x1 as usize as u64);
				t37 = i8b09ae887d7f6382(l, lid0, t32, t43, t36);
			}
			let t44 = !t37;
			let t45 = t32 & t44;
			{
				let t46 = x18;
				x18 = x18 - t45;
				let t47 = cgt_r(x3, t7);
				let t48 = ceq_r(x18, x3);
				let t49 = t47 & t48;
				let t50 = t45 & t49;
				{
					x15 = bsl_r(t50, x22, x15);
					x16 = bsl_r(t50, x17, x16);
				}
			}
			let t51 = x17;
			x17 = x17 - t32;
			let t52 = t32 & live;
			x22 = i0394297a2d3236d8(l, lid0, t52, x0, x8, x9, x19, x20, x21);
		}
		let t53 = !x11;
		let t54 = x18 + t8;
		let t55 = ceq_r(x3, t54);
		x23 = t53 & t55;
		let t56 = splat64(((-1i32) as i64) as u64);
		let t57 = splat64(((-1i32) as i64) as u64);
		x24 = i0fef4c6c6236848c(l, lid0, live, x0, x8, x9, t56, t57);
		let t58: R<2> = lo(x8);
		let t59 = x4 + t7;
		let t60 = words2(t59);
		stj_u32(live, t58, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61: R<2> = lo(x9);
		let t62 = splat(4u32);
		let t63 = x4 + t62;
		let t64 = words2(t63);
		stj_u32(live, t61, |j| (x1 as *mut u8).add(t64[j] as usize * 1));
		let t65: R<2> = lo(x10);
		let t66 = splat(8u32);
		let t67 = x4 + t66;
		let t68 = words2(t67);
		stj_u32(live, t65, |j| (x1 as *mut u8).add(t68[j] as usize * 1));
		let t69 = iec52126f3e375dfb(l, lid0, live, x0, x8);
		let t70 = splat(12u32);
		let t71 = x4 + t70;
		let t72 = words2(t71);
		stj_u32(live, t69, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let t73 = splat(16u32);
		let t74 = x4 + t73;
		let t75 = words2(t74);
		stj_u32(live, x16, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
		let mut t76 = Z2;
		let t77 = live & x11;
		let t78 = live & !x11;
		{
			t76 = bsl_r(t77, t7, t76);
		}
		{
			let mut t79 = Z2;
			let t80 = t78 & x23;
			let t81 = t78 & !x23;
			{
				t79 = bsl_r(t80, t9, t79);
			}
			{
				t79 = bsl_r(t81, t8, t79);
			}
			t76 = bsl_r(t78, t79, t76);
		}
		let t82 = splat(20u32);
		let t83 = x4 + t82;
		let t84 = words2(t83);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let mut t85 = Z2;
		let t86 = live & x23;
		let t87 = live & !x23;
		{
			t85 = bsl_r(t86, t8, t85);
		}
		{
			t85 = bsl_r(t87, t7, t85);
		}
		let t88 = x17 + t85;
		let t89 = splat(24u32);
		let t90 = x4 + t89;
		let t91 = words2(t90);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t91[j] as usize * 1));
		let t92 = splat(28u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95 = splat(32u32);
		let t96 = x4 + t95;
		let t97 = words2(t96);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
		let t98 = splat(36u32);
		let t99 = x4 + t98;
		let t100 = words2(t99);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101 = splat(40u32);
		let t102 = x4 + t101;
		let t103 = words2(t102);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t103[j] as usize * 1));
		let t104 = splat(44u32);
		let t105 = x4 + t104;
		let t106 = words2(t105);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		x25 = t70;
		x26 = t7;
		x27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x28 = splat64(0u64);
		let t107 = live & x23;
		if any(&t107) {
			let t108 = t62 * x25;
			let t109 = x4 + t108;
			let t110 = splat(7u32);
			let t111 = words2(t109);
			stj_u32(t107, t110, |j| (x1 as *mut u8).add(t111[j] as usize * 1));
			let t112: R<2> = lo(x10);
			let t113 = x25 + t8;
			let t114 = t62 * t113;
			let t115 = x4 + t114;
			let t116 = words2(t115);
			stj_u32(t107, t112, |j| (x1 as *mut u8).add(t116[j] as usize * 1));
			let t117 = x25 + t9;
			let t118 = t62 * t117;
			let t119 = x4 + t118;
			let t120 = words2(t119);
			stj_u32(t107, x24, |j| (x1 as *mut u8).add(t120[j] as usize * 1));
			let t121 = splat(3u32);
			let t122 = x25 + t121;
			let t123 = t62 * t122;
			let t124 = x4 + t123;
			let t125 = splat(511u32);
			let t126 = words2(t124);
			stj_u32(t107, t125, |j| (x1 as *mut u8).add(t126[j] as usize * 1));
			let t127 = x25 + t62;
			let t128 = t62 * t127;
			let t129 = x4 + t128;
			let t130 = words2(t129);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t130[j] as usize * 1));
			let t131 = splat(5u32);
			let t132 = x25 + t131;
			let t133 = t62 * t132;
			let t134 = x4 + t133;
			let t135 = words2(t134);
			stj_u32(t107, t1, |j| (x1 as *mut u8).add(t135[j] as usize * 1));
			let t136 = splat(6u32);
			let t137 = x25 + t136;
			let t138 = t62 * t137;
			let t139 = x4 + t138;
			let t140 = words2(t139);
			stj_u32(t107, t7, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
			x29 = t7;
			x30 = 0u32;
			let mut t141 = t107;
			loop {
				let t142 = splat(x30);
				let t143 = clt_r(t142, x24);
				t141 = t141 & t143;
				if !any(&t141) { break; }
				let t144 = splat64(((-1i32) as i64) as u64);
				let t145 = splat64(((-1i32) as i64) as u64);
				let t146 = splat64((x30 as i64) as u64);
				x31 = i6b9055e007f22be3(l, lid0, t141, x0, x8, x9, t144, t145, t146);
				let t147 = ceq_r(x31, t1);
				let t148 = t141 & t147;
				{
					res = bsl_r(t148, t66, res);
					live = live & !t148;
				}
				let t149 = t141 & live;
				if any(&t149) {
					let t150 = cat_w(lo(x31), Z2);
					x33 = idda650566f6ef327(l, lid0, t149, x0, x8, t150, &mut x32);
					x34 = t7;
					let t151 = x25 + t66;
					let t152 = splat(4u32.wrapping_mul(x30));
					x35 = t151 + t152;
					let t153 = t62 * x35;
					let t154 = x4 + t153;
					let t155 = words2(t154);
					stj_u32(t149, t7, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
					let t156 = ceq_r(x33, t8);
					let t157 = t149 & t156;
					if any(&t157) {
						let t158: R<2>;
						let t159 = bits(&t157);
						if t159.count_ones() <= 2 {
							let t160 = words2(x4);
							let t161 = words2(x35);
							let t162 = words4(x32);
							let mut t163 = [0u32; 8];
							let mut t164 = t159;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t160[j], t161[j], ((t162[8 + j] as u64) << 32 | t162[j] as u64) as i64);
								t163[j] = t165;
							}
							t158 = regs2(t163);
						} else {
							t158 = i54bcb1da4862f156(l, lid0, t157, x1, x4, x35, x32);
						}
						x36 = t158;
						let t166 = cne_r(x36, t1);
						let t167 = t157 & t166;
						if any(&t167) {
							x33 = bsl_r(t167, t121, x33);
							let t168 = x36 + t8;
							let t169 = t62 * t168;
							let t170 = x4 + t169;
							let t171 = ix_on(t167, t170);
							let t172 = ld_u32(x1 as *const u8, t171, 1);
							x34 = bsl_r(t167, t172, x34);
						}
						let t173 = t157 & !t166;
						{
							let t174: R<2>;
							let t175 = bits(&t173);
							if t175.count_ones() <= 2 {
								let mut t176 = [0u32; 8];
								let mut t177 = t175;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x30);
									t176[j] = t178;
								}
								t174 = regs2(t176);
							} else {
								let t179 = i1810c14a5cd977f1(l, lid0, t173, 0u32, 254u32, x30);
								t174 = splat(t179);
							}
							x34 = bsl_r(t173, t174, x34);
						}
					}
					let t180 = t149 & !t156;
					if any(&t180) {
						let t181 = ceq_r(x33, t136);
						let t182 = t180 & t181;
						{
							res = bsl_r(t182, t136, res);
							live = live & !t182;
						}
						let t183 = t180 & !t181;
						if any(&t183) {
							let t184 = ceq_r(x33, t7);
							let t185 = t183 & t184;
							{
								res = bsl_r(t185, t66, res);
								live = live & !t185;
							}
						}
					}
					let t186 = t149 & live;
					if any(&t186) {
						let t187 = ceq_r(x33, t62);
						let t188 = ceq_r(x33, t131);
						let t189 = t187 | t188;
						let t190 = t186 & t189;
						{
							let t191 = splat(1u32.wrapping_shl(x30 as u32));
							let t192 = x29 | t191;
							x29 = bsl_r(t190, t192, x29);
						}
						let t193 = t62 * x35;
						let t194 = x4 + t193;
						let t195 = words2(t194);
						stj_u32(t186, x33, |j| (x1 as *mut u8).add(t195[j] as usize * 1));
						let t196 = x35 + t8;
						let t197 = t62 * t196;
						let t198 = x4 + t197;
						let t199 = words2(t198);
						stj_u32(t186, x34, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
						let t200: R<2> = lo(x32);
						let t201 = x35 + t9;
						let t202 = t62 * t201;
						let t203 = x4 + t202;
						let t204 = words2(t203);
						stj_u32(t186, t200, |j| (x1 as *mut u8).add(t204[j] as usize * 1));
						let t205 = shr64(x32, 32u64 as u32);
						let t206: R<2> = lo(t205);
						let t207 = x35 + t121;
						let t208 = t62 * t207;
						let t209 = x4 + t208;
						let t210 = words2(t209);
						stj_u32(t186, t206, |j| (x1 as *mut u8).add(t210[j] as usize * 1));
					}
				}
				let t211 = t141 & live;
				let t212 = x30;
				x30 = x30.wrapping_add(1u32);
				t141 = t141 & live;
			}
			let t213 = t107 & live;
			if any(&t213) {
				let t214 = x25 + t110;
				let t215 = t62 * t214;
				let t216 = x4 + t215;
				let t217 = words2(t216);
				stj_u32(t213, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = t62 * x24;
				let t219 = t66 + t218;
				let t220 = x25 + t219;
				x25 = bsl_r(t213, t220, x25);
				x26 = bsl_r(t213, t8, x26);
				let t221 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x27 = bsl_r(t213, t221, x27);
			}
		}
		if any(&live) {
			x37 = 0u32;
			let mut t222 = live;
			loop {
				let t223 = splat(x37);
				let t224 = clt_r(t223, x17);
				t222 = t222 & t224;
				if !any(&t222) { break; }
				let mut t225 = Z2;
				x38 = t1;
				let t226 = cne_r(x15, t1);
				let t227: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t226[r])));
				let t228 = t222 & t227;
				{
					x38 = bsl_r(t228, x16, x38);
				}
				let t229 = t222 & !t227;
				if any(&t229) {
					let t230 = cne_r(x15, t1);
					let t231: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x37 > 0u32 { u32::MAX } else { 0 }), t230[r])));
					x39 = t231 | x23;
					x40 = 0u32;
					let mut t232 = t229;
					loop {
						let t233 = splat(x40);
						let t234 = clt_r(t233, x17);
						let t235 = ceq_r(x38, t1);
						let t236 = t234 & t235;
						let t237 = t236 & x39;
						t232 = t232 & t237;
						if !any(&t232) { break; }
						let t238 = shr64(x28, (x40 as u64) as u32);
						let t239 = lo(t238) & t8;
						let t240 = eq64(cat_w(t239, Z2), splat64(0u64));
						let t241 = t232 & t240;
						let mut t242: R<2> = t240;
						if any(&t241) {
							let t243 = splat(x40);
							let t244 = if325b24a298b10d1(l, lid0, t241, x0, x8, x9, t243);
							let t245 = ib27a59d256730c23(l, lid0, t241, x0, x1, x4, x25, x8, x9, t244, x11, x23, x10);
							t242 = bsl_r(t241, t245, t242);
						}
						let t246 = t232 & t242;
						{
							let t247 = splat(x40);
							x38 = bsl_r(t246, t247, x38);
						}
						let t248 = t232 & live;
						let t249 = x40;
						x40 = x40.wrapping_add(1u32);
					}
					x41 = cne_r(x38, t1);
					x42 = 0u32;
					let mut t250 = t229;
					loop {
						let t251 = bits(&t250);
						if t251.count_ones() <= 2 {
							let mut t252 = t251;
							while t252 != 0 {
								let j = t252.trailing_zeros() as usize;
								t252 &= t252 - 1;
								let t253 = words2(x17);
								let mut x17_j: u32 = t253[j];
								let t254 = words4(x28);
								let mut x28_j: u64 = (t254[8 + j] as u64) << 32 | t254[j] as u64;
								let t255 = words2(x38);
								let mut x38_j: u32 = t255[j];
								let mut x42_j: u32 = x42;
								loop {
									let mut t256: bool = x42_j < x17_j;
									if t256 {
										t256 = x38_j == 4294967295u32;
									}
									if !t256 { break; }
									if (((((x28_j).wrapping_shr((((x42_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x38_j = x42_j;
									}
									let t257 = x42_j;
									x42_j = x42_j.wrapping_add(1u32);
								}
								let mut t258 = words2(x38);
								t258[j] = x38_j as u32;
								x38 = regs2(t258);
							}
							break;
						}
						let t259 = splat(x42);
						let t260 = clt_r(t259, x17);
						let t261 = ceq_r(x38, t1);
						let t262 = t260 & t261;
						t250 = t250 & t262;
						if !any(&t250) { break; }
						let t263 = shr64(x28, (x42 as u64) as u32);
						let t264 = lo(t263) & t8;
						let t265 = eq64(cat_w(t264, Z2), splat64(0u64));
						let t266 = t250 & t265;
						{
							let t267 = splat(x42);
							x38 = bsl_r(t266, t267, x38);
						}
						let t268 = t250 & live;
						let t269 = x42;
						x42 = x42.wrapping_add(1u32);
					}
					let t270 = cne_r(x38, t1);
					let t271 = splat(if x7 { u32::MAX } else { 0 });
					let t272 = t270 & t271;
					let t273 = !x41;
					let t274 = t272 & t273;
					let t275 = t229 & t274;
					if any(&t275) {
						let t276 = if325b24a298b10d1(l, lid0, t275, x0, x8, x9, x38);
						let t277 = splat(a2);
						x43 = i6fd4fd02b9903dc0(l, lid0, t275, t5, t277, t276, t62);
						let t278 = ne64(x43, x12);
						let t279 = ne64(x43, x13);
						let t280 = t278 & t279;
						let t281 = ne64(x43, x14);
						let t282 = t280 & t281;
						let t283 = t275 & t282;
						if any(&t283) {
							x38 = bsl_r(t283, t1, x38);
							x44 = 0u32;
							let mut t284 = t283;
							loop {
								let t285 = ceq_r(x38, t1);
								let t286: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x44 < 64u32 { u32::MAX } else { 0 }), t285[r])));
								t284 = t284 & t286;
								if !any(&t284) { break; }
								let t287 = splat(x44);
								let t288 = x6 + t287;
								let t289 = ix_on(t284, t288);
								x45 = ld_u8(x5 as *const u8, t289, 1);
								let t290 = clt_r(x45, x17);
								let mut t291 = Z4;
								let t292 = t284 & t290;
								let t293 = t284 & !t290;
								if any(&t292) {
									let t294 = if325b24a298b10d1(l, lid0, t292, x0, x8, x9, x45);
									let t295 = i6fd4fd02b9903dc0(l, lid0, t292, t5, t277, t294, t62);
									t291 = bsl_w(t292, t295, t291);
								}
								{
									t291 = bsl_w(t293, x12, t291);
								}
								x46 = t291;
								let t296 = clt_r(x45, x17);
								let t297: R<2> = lo(x45);
								let t298 = shrv64(x28, t297);
								let t299 = lo(t298) & t8;
								let t300 = eq64(cat_w(t299, Z2), splat64(0u64));
								let t301 = t296 & t300;
								let t302 = ne64(x46, x12);
								let t303 = t301 & t302;
								let t304 = ne64(x46, x13);
								let t305 = t303 & t304;
								let t306 = ne64(x46, x14);
								let t307 = t305 & t306;
								let t308 = t284 & t307;
								{
									x38 = bsl_r(t308, x45, x38);
								}
								let t309 = t284 & live;
								let t310 = x44;
								x44 = x44.wrapping_add(1u32);
							}
						}
					}
				}
				let t311: R<2> = lo(x38);
				let t312 = shlv64(splat64(1u64), t311);
				let t313 = x28 | t312;
				x28 = bsl_w(t222, t313, x28);
				x47 = if325b24a298b10d1(l, lid0, t222, x0, x8, x9, x38);
				x48 = i1402d12c24b15e5d(l, lid0, t222, x0, x47);
				x49 = ic73746ec1e691f71(l, lid0, t222, x0, x47);
				let t314 = splat(a2);
				x50 = i6fd4fd02b9903dc0(l, lid0, t222, t5, t314, x47, t62);
				let t315 = splat(5u32);
				x51 = i6fd4fd02b9903dc0(l, lid0, t222, t5, t314, x47, t315);
				x52 = i0fef4c6c6236848c(l, lid0, t222, x0, x8, x9, x48, x49);
				let t316 = eq64(x50, x14);
				let t317 = t222 & t316;
				if any(&t317) {
					x53 = x25;
					x54 = id1dbc8c2be39cb56(l, lid0, t317, x0, x1, x4, x25, x8, x9, x47, &mut x26, &mut x53);
					let t318 = cne_r(x54, t7);
					let t319 = t317 & t318;
					{
						res = bsl_r(t319, x54, res);
						live = live & !t319;
					}
					let t320: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t317[r], live[r]), t225[r])));
					if any(&t320) {
						x25 = bsl_r(t320, x53, x25);
						t225 = t225 | t320;
					}
				}
				let t321: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t222[r], live[r]), t225[r])));
				if any(&t321) {
					let t322 = cne_r(x15, t1);
					x55 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), t322[r])));
					let t323 = ceq_r(x15, t1);
					let t324 = eq64(x50, x12);
					let t325 = t323 | t324;
					let mut t326 = Z2;
					let t327 = t321 & t325;
					let t328 = t321 & !t325;
					{
						t326 = bsl_r(t327, t7, t326);
					}
					{
						let mut t329 = Z2;
						let t330 = t328 & x55;
						let t331 = t328 & !x55;
						{
							t329 = bsl_r(t330, t9, t329);
						}
						{
							let t332 = clt_r(x38, x16);
							let mut t333 = Z2;
							let t334 = t331 & t332;
							let t335 = t331 & !t332;
							{
								t333 = bsl_r(t334, t62, t333);
							}
							{
								let t336 = splat(3u32);
								t333 = bsl_r(t335, t336, t333);
							}
							t329 = bsl_r(t331, t333, t329);
						}
						t326 = bsl_r(t328, t329, t326);
					}
					x56 = t326;
					x57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x59 = 0u32;
					let mut t337 = t321;
					loop {
						let t338 = splat(x59);
						let t339 = clt_r(t338, x52);
						t337 = t337 & t339;
						if !any(&t337) { break; }
						let t340 = splat64((x59 as i64) as u64);
						x60 = i6b9055e007f22be3(l, lid0, t337, x0, x8, x9, x48, x49, t340);
						let t341 = ceq_r(x60, t1);
						let t342 = t337 & t341;
						{
							res = bsl_r(t342, t66, res);
							live = live & !t342;
						}
						let t343 = t337 & live;
						if any(&t343) {
							let t344 = cat_w(lo(x60), Z2);
							x62 = idda650566f6ef327(l, lid0, t343, x0, x8, t344, &mut x61);
							let t345 = ceq_r(x62, t7);
							let t346 = t343 & t345;
							{
								res = bsl_r(t346, t66, res);
								live = live & !t346;
							}
							let t347 = t343 & live;
							if any(&t347) {
								let t348 = ceq_r(x62, t8);
								let t349 = t347 & t348;
								let mut t350: R<2> = t348;
								if any(&t349) {
									let t351: R<2>;
									let t352 = bits(&t349);
									if t352.count_ones() <= 2 {
										let t353 = words2(x4);
										let t354 = words2(x25);
										let t355 = words4(x61);
										let mut t356 = [0u32; 8];
										let mut t357 = t352;
										while t357 != 0 {
											let j = t357.trailing_zeros() as usize;
											t357 &= t357 - 1;
											let t358 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t353[j], t354[j], ((t355[8 + j] as u64) << 32 | t355[j] as u64) as i64);
											t356[j] = t358;
										}
										t351 = regs2(t356);
									} else {
										t351 = i54bcb1da4862f156(l, lid0, t349, x1, x4, x25, x61);
									}
									let t359 = ceq_r(t351, t1);
									t350 = bsl_r(t349, t359, t350);
								}
								let t360 = t347 & t350;
								{
									let t361 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x57 = bsl_r(t360, t361, x57);
								}
								let t362 = splat(6u32);
								let t363 = ceq_r(x62, t362);
								let t364 = t347 & t363;
								{
									let t365 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
									x58 = bsl_r(t364, t365, x58);
								}
							}
						}
						let t366 = t337 & live;
						let t367 = x59;
						x59 = x59.wrapping_add(1u32);
						t337 = t337 & live;
					}
					let t368: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t321[r], live[r]), t225[r])));
					if any(&t368) {
						let t369 = eq64(x50, x12);
						let mut t370 = Z2;
						let t371 = t368 & t369;
						let t372 = t368 & !t369;
						{
							t370 = bsl_r(t371, t1, t370);
						}
						if any(&t372) {
							let t373: R<2>;
							let t374 = bits(&t372);
							if t374.count_ones() <= 2 {
								let t375 = words4(x51);
								let t376 = words2(x52);
								let mut t377 = [0u32; 8];
								let mut t378 = t374;
								while t378 != 0 {
									let j = t378.trailing_zeros() as usize;
									t378 &= t378 - 1;
									let t379 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t375[8 + j] as u64) << 32 | t375[j] as u64) as i64, t376[j]);
									t377[j] = t379;
								}
								t373 = regs2(t377);
							} else {
								let t380 = splat64(x1 as usize as u64);
								t373 = iec951196566f6949(l, lid0, t372, t380, x51, x52);
							}
							t370 = bsl_r(t372, t373, t370);
						}
						x63 = t370;
						x66 = t7;
						let t381 = eq64(x50, x12);
						let t382 = t368 & t381;
						if any(&t382) {
							x67 = t1;
							x68 = 0u32;
							let mut t383 = t382;
							loop {
								let t384 = ceq_r(x67, t1);
								let t385: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x68 < 6u32 { u32::MAX } else { 0 }), t384[r])));
								t383 = t383 & t385;
								if !any(&t383) { break; }
								let t386: R<4>;
								let t387 = bits(&t383);
								if t387.count_ones() <= 2 {
									let mut t388 = [0u32; 16];
									let mut t389 = t387;
									while t389 != 0 {
										let j = t389.trailing_zeros() as usize;
										t389 &= t389 - 1;
										let t390 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
										let t391: u64 = t390 as u64;
										t388[j] = t391 as u32;
										t388[8 + j] = (t391 >> 32) as u32;
									}
									t386 = regs4(t388);
								} else {
									let t392 = i2d811dd0d40d6ed8(l, lid0, t383, x1, 7u32.wrapping_add(x68));
									t386 = splat64(t392 as u64);
								}
								let t393 = ne64(t386, splat64(0i64 as u64));
								let t394 = t383 & t393;
								let mut t395: R<2> = t393;
								if any(&t394) {
									let t396: R<4>;
									let t397 = bits(&t394);
									if t397.count_ones() <= 2 {
										let mut t398 = [0u32; 16];
										let mut t399 = t397;
										while t399 != 0 {
											let j = t399.trailing_zeros() as usize;
											t399 &= t399 - 1;
											let t400 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x68));
											let t401: u64 = t400 as u64;
											t398[j] = t401 as u32;
											t398[8 + j] = (t401 >> 32) as u32;
										}
										t396 = regs4(t398);
									} else {
										let t402 = i2d811dd0d40d6ed8(l, lid0, t394, x1, 7u32.wrapping_add(x68));
										t396 = splat64(t402 as u64);
									}
									let t403 = eq64(t396, x51);
									t395 = bsl_r(t394, t403, t395);
								}
								let t404 = t383 & t395;
								{
									let t405 = splat(x68);
									x67 = bsl_r(t404, t405, x67);
								}
								let t406 = t383 & live;
								let t407 = x68;
								x68 = x68.wrapping_add(1u32);
							}
							let t408 = ceq_r(x67, t1);
							let t409 = t382 & t408;
							{
								let t410 = splat(7u32);
								res = bsl_r(t409, t410, res);
								live = live & !t409;
							}
							let t411: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t382[r], live[r]), t225[r])));
							if any(&t411) {
								let t412 = x57 | x58;
								let t413 = t411 & t412;
								{
									res = bsl_r(t413, t315, res);
									live = live & !t413;
								}
								let t414: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t411[r], live[r]), t225[r])));
								if any(&t414) {
									x64 = bsl_r(t414, t315, x64);
									x65 = bsl_r(t414, x67, x65);
								}
							}
						}
						let t415 = t368 & !t381;
						if any(&t415) {
							let t416 = eq64(x50, x13);
							let t417 = t415 & t416;
							if any(&t417) {
								let t418 = !x55;
								let t419 = t418 & x57;
								let t420 = t417 & t419;
								{
									res = bsl_r(t420, t62, res);
									live = live & !t420;
								}
								let t421: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t417[r], live[r]), t225[r])));
								if any(&t421) {
									let mut t422 = Z2;
									let t423 = t421 & x55;
									let t424 = t421 & !x55;
									{
										t422 = bsl_r(t423, t8, t422);
									}
									{
										t422 = bsl_r(t424, t62, t422);
									}
									x64 = bsl_r(t421, t422, x64);
									let t425 = ceq_r(x63, t1);
									let mut t426 = Z2;
									let t427 = t421 & t425;
									let t428 = t421 & !t425;
									{
										let t429 = splat(255u32);
										t426 = bsl_r(t427, t429, t426);
									}
									{
										t426 = bsl_r(t428, x63, t426);
									}
									x65 = bsl_r(t421, t426, x65);
									x66 = bsl_r(t421, t8, x66);
								}
							}
							let t430 = t415 & !t416;
							if any(&t430) {
								let t431 = !x11;
								let t432 = x58 & t431;
								let t433 = !x23;
								let t434 = t432 & t433;
								let t435 = x57 | t434;
								let t436 = t430 & !t435;
								let mut t437: R<2> = t435;
								if any(&t436) {
									let t438 = !x11;
									let t439 = t436 & t438;
									let mut t440: R<2> = t438;
									if any(&t439) {
										let t441 = eq64(x51, x10);
										let t442 = t439 & !t441;
										let mut t443: R<2> = t441;
										if any(&t442) {
											let t444 = i9aea369e64cc41cb(l, lid0, t442, x0, x51);
											t443 = bsl_r(t442, t444, t443);
										}
										t440 = bsl_r(t439, t443, t440);
									}
									t437 = bsl_r(t436, t440, t437);
								}
								x69 = t437;
								let t445 = x69 & x27;
								let t446 = x55 | t445;
								let mut t447 = Z2;
								let t448 = t430 & t446;
								let t449 = t430 & !t446;
								{
									t447 = bsl_r(t448, t8, t447);
								}
								{
									let mut t450 = Z2;
									let t451 = t449 & x69;
									let t452 = t449 & !x69;
									{
										t450 = bsl_r(t451, t9, t450);
									}
									{
										let t453 = splat(3u32);
										t450 = bsl_r(t452, t453, t450);
									}
									t447 = bsl_r(t449, t450, t447);
								}
								x64 = bsl_r(t430, t447, x64);
								let t454 = ceq_r(x63, t1);
								let mut t455 = Z2;
								let t456 = t430 & t454;
								let t457 = t430 & !t454;
								{
									let t458 = splat(255u32);
									t455 = bsl_r(t456, t458, t455);
								}
								{
									t455 = bsl_r(t457, x63, t455);
								}
								x65 = bsl_r(t430, t455, x65);
							}
						}
						let t459: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t368[r], live[r]), t225[r])));
						if any(&t459) {
							x70 = t1;
							x71 = splat(255u32);
							let t460 = ceq_r(x64, t8);
							let t461 = ceq_r(x64, t9);
							let t462 = t460 | t461;
							let t463 = t459 & t462;
							if any(&t463) {
								let t464 = ceq_r(x63, t1);
								let mut t465 = Z2;
								let t466 = t463 & t464;
								let t467 = t463 & !t464;
								{
									t465 = bsl_r(t466, t1, t465);
								}
								if any(&t467) {
									let t468: R<2>;
									let t469 = bits(&t467);
									if t469.count_ones() <= 2 {
										let t470 = words2(x63);
										let mut t471 = [0u32; 8];
										let mut t472 = t469;
										while t472 != 0 {
											let j = t472.trailing_zeros() as usize;
											t472 &= t472 - 1;
											let t473 = icf4397005e52595b(l, lid0, splat(u32::MAX), t470[j]);
											t471[j] = t473;
										}
										t468 = regs2(t471);
									} else {
										t468 = i85d1fdb37ae7eb81(l, lid0, t467, x63);
									}
									t465 = bsl_r(t467, t468, t465);
								}
								x72 = t465;
								x73 = t1;
								let t474 = cne_r(x72, t1);
								let t475 = t463 & t474;
								if any(&t475) {
									let t476 = cat_w(lo(x72), Z2);
									x74 = i6b9055e007f22be3(l, lid0, t475, x0, x8, x9, x48, x49, t476);
									let t477 = cne_r(x74, t1);
									let t478 = t475 & t477;
									let mut t479: R<2> = t477;
									if any(&t478) {
										let t480 = cat_w(lo(x74), Z2);
										let t481 = idda650566f6ef327(l, lid0, t478, x0, x8, t480, &mut x75);
										let t482 = ceq_r(t481, t8);
										t479 = bsl_r(t478, t482, t479);
									}
									let t483 = t475 & t479;
									if any(&t483) {
										let t484: R<2>;
										let t485 = bits(&t483);
										if t485.count_ones() <= 2 {
											let t486 = words2(x4);
											let t487 = words2(x25);
											let t488 = words4(x75);
											let mut t489 = [0u32; 8];
											let mut t490 = t485;
											while t490 != 0 {
												let j = t490.trailing_zeros() as usize;
												t490 &= t490 - 1;
												let t491 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t486[j], t487[j], ((t488[8 + j] as u64) << 32 | t488[j] as u64) as i64);
												t489[j] = t491;
											}
											t484 = regs2(t489);
										} else {
											t484 = i54bcb1da4862f156(l, lid0, t483, x1, x4, x25, x75);
										}
										x76 = t484;
										let t492 = cne_r(x76, t1);
										let t493 = t483 & t492;
										if any(&t493) {
											let t494 = x76 + t8;
											let t495 = t62 * t494;
											let t496 = x4 + t495;
											let t497 = ix_on(t493, t496);
											x77 = ld_u32(x1 as *const u8, t497, 1);
											let t498: R<2>;
											let t499 = bits(&t493);
											if t499.count_ones() <= 2 {
												let t500 = words2(x77);
												let mut t501 = [0u32; 8];
												let mut t502 = t499;
												while t502 != 0 {
													let j = t502.trailing_zeros() as usize;
													t502 &= t502 - 1;
													let t503 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t500[j]);
													t501[j] = t503;
												}
												t498 = regs2(t501);
											} else {
												t498 = i08a8dcbf66ebc119(l, lid0, t493, x77);
											}
											let t504 = splat(6u32);
											let t505 = clt_r(t498, t504);
											let t506 = t493 & t505;
											let mut t507: R<2> = t505;
											if any(&t506) {
												let t508: R<2>;
												let t509 = bits(&t506);
												if t509.count_ones() <= 2 {
													let t510 = words2(x77);
													let mut t511 = [0u32; 8];
													let mut t512 = t509;
													while t512 != 0 {
														let j = t512.trailing_zeros() as usize;
														t512 &= t512 - 1;
														let t513 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t510[j]);
														t511[j] = t513;
													}
													t508 = regs2(t511);
												} else {
													t508 = i573ef13bf854d876(l, lid0, t506, x77);
												}
												let t514: R<2>;
												let t515 = bits(&t506);
												if t515.count_ones() <= 2 {
													let t516 = words2(x77);
													let mut t517 = [0u32; 8];
													let mut t518 = t515;
													while t518 != 0 {
														let j = t518.trailing_zeros() as usize;
														t518 &= t518 - 1;
														let t519 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t516[j]);
														t517[j] = t519;
													}
													t514 = regs2(t517);
												} else {
													t514 = i08a8dcbf66ebc119(l, lid0, t506, x77);
												}
												let t520: R<2>;
												let t521 = bits(&t506);
												if t521.count_ones() <= 2 {
													let t522 = words2(t514);
													let mut t523 = [0u32; 8];
													let mut t524 = t521;
													while t524 != 0 {
														let j = t524.trailing_zeros() as usize;
														t524 &= t524 - 1;
														let t525 = icf4397005e52595b(l, lid0, splat(u32::MAX), t522[j]);
														t523[j] = t525;
													}
													t520 = regs2(t523);
												} else {
													t520 = i85d1fdb37ae7eb81(l, lid0, t506, t514);
												}
												let t526 = ceq_r(t508, t520);
												t507 = bsl_r(t506, t526, t507);
											}
											let t527 = t493 & t507;
											{
												x73 = bsl_r(t527, x77, x73);
											}
										}
									}
								}
								let t528 = cne_r(x73, t1);
								let t529 = t463 & t528;
								{
									let t530: R<2>;
									let t531 = bits(&t529);
									if t531.count_ones() <= 2 {
										let t532 = words2(x73);
										let mut t533 = [0u32; 8];
										let mut t534 = t531;
										while t534 != 0 {
											let j = t534.trailing_zeros() as usize;
											t534 &= t534 - 1;
											let t535 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t532[j]);
											t533[j] = t535;
										}
										t530 = regs2(t533);
									} else {
										t530 = ia483ae27748a776f(l, lid0, t529, x73);
									}
									x71 = bsl_r(t529, t530, x71);
								}
								let t536 = t463 & !t528;
								{
									let t537 = splat(6u32);
									let t538 = ceq_r(x63, t537);
									let t539 = x11 & t538;
									let t540 = !t539;
									let t541 = t540 | x55;
									let t542 = t536 & t541;
									{
										x70 = bsl_r(t542, x26, x70);
										x71 = bsl_r(t542, x26, x71);
										let t543 = x26;
										x26 = x26 - t542;
									}
								}
							}
							let t544 = t62 * x25;
							let t545 = x4 + t544;
							let t546 = words2(t545);
							stj_u32(t459, x64, |j| (x1 as *mut u8).add(t546[j] as usize * 1));
							let t547: R<2> = lo(x51);
							let t548 = x25 + t8;
							let t549 = t62 * t548;
							let t550 = x4 + t549;
							let t551 = words2(t550);
							stj_u32(t459, t547, |j| (x1 as *mut u8).add(t551[j] as usize * 1));
							let t552 = x25 + t9;
							let t553 = t62 * t552;
							let t554 = x4 + t553;
							let t555 = words2(t554);
							stj_u32(t459, x52, |j| (x1 as *mut u8).add(t555[j] as usize * 1));
							let t556: R<2> = R(core::array::from_fn(|r| vshlq_u32(x56[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t557 = x65 | t556;
							let t558: R<2> = R(core::array::from_fn(|r| vshlq_u32(x66[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t559 = t557 | t558;
							let t560 = splat(3u32);
							let t561 = x25 + t560;
							let t562 = t62 * t561;
							let t563 = x4 + t562;
							let t564 = words2(t563);
							stj_u32(t459, t559, |j| (x1 as *mut u8).add(t564[j] as usize * 1));
							let t565: R<2> = lo(x48);
							let t566 = x25 + t62;
							let t567 = t62 * t566;
							let t568 = x4 + t567;
							let t569 = words2(t568);
							stj_u32(t459, t565, |j| (x1 as *mut u8).add(t569[j] as usize * 1));
							let t570: R<2> = lo(x49);
							let t571 = x25 + t315;
							let t572 = t62 * t571;
							let t573 = x4 + t572;
							let t574 = words2(t573);
							stj_u32(t459, t570, |j| (x1 as *mut u8).add(t574[j] as usize * 1));
							let t575 = splat(6u32);
							let t576 = x25 + t575;
							let t577 = t62 * t576;
							let t578 = x4 + t577;
							let t579 = words2(t578);
							stj_u32(t459, x70, |j| (x1 as *mut u8).add(t579[j] as usize * 1));
							x78 = t7;
							x79 = 0u32;
							let mut t580 = t459;
							loop {
								let t581 = splat(x79);
								let t582 = clt_r(t581, x52);
								t580 = t580 & t582;
								if !any(&t580) { break; }
								let t583 = splat64((x79 as i64) as u64);
								x80 = i6b9055e007f22be3(l, lid0, t580, x0, x8, x9, x48, x49, t583);
								let t584 = cat_w(lo(x80), Z2);
								x82 = idda650566f6ef327(l, lid0, t580, x0, x8, t584, &mut x81);
								x83 = t7;
								let t585 = x25 + t66;
								let t586 = splat(4u32.wrapping_mul(x79));
								x84 = t585 + t586;
								let t587 = t62 * x84;
								let t588 = x4 + t587;
								let t589 = words2(t588);
								stj_u32(t580, t7, |j| (x1 as *mut u8).add(t589[j] as usize * 1));
								let t590 = ceq_r(x82, t8);
								let t591 = t580 & t590;
								if any(&t591) {
									let t592: R<2>;
									let t593 = bits(&t591);
									if t593.count_ones() <= 2 {
										let t594 = words2(x4);
										let t595 = words2(x84);
										let t596 = words4(x81);
										let mut t597 = [0u32; 8];
										let mut t598 = t593;
										while t598 != 0 {
											let j = t598.trailing_zeros() as usize;
											t598 &= t598 - 1;
											let t599 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t594[j], t595[j], ((t596[8 + j] as u64) << 32 | t596[j] as u64) as i64);
											t597[j] = t599;
										}
										t592 = regs2(t597);
									} else {
										t592 = i54bcb1da4862f156(l, lid0, t591, x1, x4, x84, x81);
									}
									x85 = t592;
									let t600 = cne_r(x85, t1);
									let t601 = cge_r(x85, x25);
									let t602 = t600 & t601;
									let t603 = t591 & t602;
									if any(&t603) {
										x82 = bsl_r(t603, t560, x82);
										let t604 = x85 + t8;
										let t605 = t62 * t604;
										let t606 = x4 + t605;
										let t607 = ix_on(t603, t606);
										let t608 = ld_u32(x1 as *const u8, t607, 1);
										x83 = bsl_r(t603, t608, x83);
									}
									let t609 = t591 & !t602;
									if any(&t609) {
										let t610 = cne_r(x85, t1);
										let t611 = t609 & t610;
										if any(&t611) {
											x82 = bsl_r(t611, t9, x82);
											let t612 = x85 + t8;
											let t613 = t62 * t612;
											let t614 = x4 + t613;
											let t615 = ix_on(t611, t614);
											let t616 = ld_u32(x1 as *const u8, t615, 1);
											x83 = bsl_r(t611, t616, x83);
										}
										let t617 = t609 & !t610;
										{
											let t618 = cne_r(x63, t1);
											let t619 = x11 & t618;
											let t620 = splat(if x79 == 0u32 { u32::MAX } else { 0 });
											let t621 = t619 & t620;
											let t622 = t617 & t621;
											{
												let t623: R<2>;
												let t624 = bits(&t622);
												if t624.count_ones() <= 2 {
													let mut t625 = [0u32; 8];
													let mut t626 = t624;
													while t626 != 0 {
														let j = t626.trailing_zeros() as usize;
														t626 &= t626 - 1;
														let t627 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t625[j] = t627;
													}
													t623 = regs2(t625);
												} else {
													let t628 = i1810c14a5cd977f1(l, lid0, t622, 255u32, 255u32, 0u32);
													t623 = splat(t628);
												}
												x83 = bsl_r(t622, t623, x83);
											}
											let t629 = t617 & !t621;
											{
												let t630 = ceq_r(x63, t1);
												let mut t631 = Z2;
												let t632 = t629 & t630;
												let t633 = t629 & !t630;
												{
													let t634 = splat(254u32);
													t631 = bsl_r(t632, t634, t631);
												}
												{
													t631 = bsl_r(t633, x63, t631);
												}
												let t635: R<2>;
												let t636 = bits(&t629);
												if t636.count_ones() <= 2 {
													let t637 = words2(x71);
													let t638 = words2(t631);
													let mut t639 = [0u32; 8];
													let mut t640 = t636;
													while t640 != 0 {
														let j = t640.trailing_zeros() as usize;
														t640 &= t640 - 1;
														let t641 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t637[j], t638[j], x79);
														t639[j] = t641;
													}
													t635 = regs2(t639);
												} else {
													t635 = ice59b9c68fba87dd(l, lid0, t629, x71, t631, x79);
												}
												x83 = bsl_r(t629, t635, x83);
											}
										}
									}
								}
								let t642 = ceq_r(x82, t9);
								let t643 = ceq_r(x82, t62);
								let t644 = t642 | t643;
								let t645 = ceq_r(x82, t315);
								let t646 = t644 | t645;
								let t647 = t580 & t646;
								{
									let t648 = splat(1u32.wrapping_shl(x79 as u32));
									let t649 = x78 | t648;
									x78 = bsl_r(t647, t649, x78);
								}
								let t650 = t62 * x84;
								let t651 = x4 + t650;
								let t652 = words2(t651);
								stj_u32(t580, x82, |j| (x1 as *mut u8).add(t652[j] as usize * 1));
								let t653 = x84 + t8;
								let t654 = t62 * t653;
								let t655 = x4 + t654;
								let t656 = words2(t655);
								stj_u32(t580, x83, |j| (x1 as *mut u8).add(t656[j] as usize * 1));
								let t657: R<2> = lo(x81);
								let t658 = x84 + t9;
								let t659 = t62 * t658;
								let t660 = x4 + t659;
								let t661 = words2(t660);
								stj_u32(t580, t657, |j| (x1 as *mut u8).add(t661[j] as usize * 1));
								let t662 = shr64(x81, 32u64 as u32);
								let t663: R<2> = lo(t662);
								let t664 = x84 + t560;
								let t665 = t62 * t664;
								let t666 = x4 + t665;
								let t667 = words2(t666);
								stj_u32(t580, t663, |j| (x1 as *mut u8).add(t667[j] as usize * 1));
								let t668 = t580 & live;
								let t669 = x79;
								x79 = x79.wrapping_add(1u32);
							}
							let t670 = splat(7u32);
							let t671 = x25 + t670;
							let t672 = t62 * t671;
							let t673 = x4 + t672;
							let t674 = words2(t673);
							stj_u32(t459, x78, |j| (x1 as *mut u8).add(t674[j] as usize * 1));
							let t675 = t62 * x52;
							let t676 = t66 + t675;
							let t677 = x25 + t676;
							x25 = bsl_r(t459, t677, x25);
							let t678 = ne64(x50, x12);
							let t679 = t459 & t678;
							{
								let t680 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x27 = bsl_r(t679, t680, x27);
							}
						}
					}
				}
				let t681 = t222 & live;
				let t682 = x37;
				x37 = x37.wrapping_add(1u32);
				t222 = t222 & live;
			}
			if any(&live) {
				let t683 = live & x23;
				if any(&t683) {
					let t684 = t62 * x25;
					let t685 = x4 + t684;
					let t686 = words2(t685);
					stj_u32(t683, t66, |j| (x1 as *mut u8).add(t686[j] as usize * 1));
					let t687: R<2> = lo(x10);
					let t688 = x25 + t8;
					let t689 = t62 * t688;
					let t690 = x4 + t689;
					let t691 = words2(t690);
					stj_u32(t683, t687, |j| (x1 as *mut u8).add(t691[j] as usize * 1));
					let t692 = x25 + t9;
					let t693 = t62 * t692;
					let t694 = x4 + t693;
					let t695 = words2(t694);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t695[j] as usize * 1));
					let t696 = splat(3u32);
					let t697 = x25 + t696;
					let t698 = t62 * t697;
					let t699 = x4 + t698;
					let t700 = splat(255u32);
					let t701 = words2(t699);
					stj_u32(t683, t700, |j| (x1 as *mut u8).add(t701[j] as usize * 1));
					let t702 = x25 + t62;
					let t703 = t62 * t702;
					let t704 = x4 + t703;
					let t705 = words2(t704);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
					let t706 = splat(5u32);
					let t707 = x25 + t706;
					let t708 = t62 * t707;
					let t709 = x4 + t708;
					let t710 = words2(t709);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t710[j] as usize * 1));
					let t711 = splat(6u32);
					let t712 = x25 + t711;
					let t713 = t62 * t712;
					let t714 = x4 + t713;
					let t715 = words2(t714);
					stj_u32(t683, t1, |j| (x1 as *mut u8).add(t715[j] as usize * 1));
					let t716 = splat(7u32);
					let t717 = x25 + t716;
					let t718 = t62 * t717;
					let t719 = x4 + t718;
					let t720 = words2(t719);
					stj_u32(t683, t7, |j| (x1 as *mut u8).add(t720[j] as usize * 1));
					let t721 = x4 + t92;
					let t722 = words2(t721);
					stj_u32(t683, x26, |j| (x1 as *mut u8).add(t722[j] as usize * 1));
					res = bsl_r(t683, t7, res);
					live = live & !t683;
				}
				if any(&live) {
					let t723 = t62 * x25;
					let t724 = x4 + t723;
					let t725 = splat(6u32);
					let t726 = words2(t724);
					stj_u32(live, t725, |j| (x1 as *mut u8).add(t726[j] as usize * 1));
					let t727: R<2> = lo(x10);
					let t728 = x25 + t8;
					let t729 = t62 * t728;
					let t730 = x4 + t729;
					let t731 = words2(t730);
					stj_u32(live, t727, |j| (x1 as *mut u8).add(t731[j] as usize * 1));
					let t732 = x25 + t9;
					let t733 = t62 * t732;
					let t734 = x4 + t733;
					let t735 = words2(t734);
					stj_u32(live, x24, |j| (x1 as *mut u8).add(t735[j] as usize * 1));
					let t736 = splat(3u32);
					let t737 = x25 + t736;
					let t738 = t62 * t737;
					let t739 = x4 + t738;
					let t740 = splat(255u32);
					let t741 = words2(t739);
					stj_u32(live, t740, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
					let t742 = x25 + t62;
					let t743 = t62 * t742;
					let t744 = x4 + t743;
					let t745 = words2(t744);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t745[j] as usize * 1));
					let t746 = splat(5u32);
					let t747 = x25 + t746;
					let t748 = t62 * t747;
					let t749 = x4 + t748;
					let t750 = words2(t749);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t750[j] as usize * 1));
					let t751 = x25 + t725;
					let t752 = t62 * t751;
					let t753 = x4 + t752;
					let t754 = words2(t753);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t754[j] as usize * 1));
					x86 = bsl_r(live, t7, x86);
					x87 = 0u32;
					let mut t755 = live;
					loop {
						let t756 = splat(x87);
						let t757 = clt_r(t756, x24);
						t755 = t755 & t757;
						if !any(&t755) { break; }
						let t758 = splat64(((-1i32) as i64) as u64);
						let t759 = splat64(((-1i32) as i64) as u64);
						let t760 = splat64((x87 as i64) as u64);
						x88 = i6b9055e007f22be3(l, lid0, t755, x0, x8, x9, t758, t759, t760);
						let t761 = ceq_r(x88, t1);
						let t762 = t755 & t761;
						{
							res = bsl_r(t762, t66, res);
							live = live & !t762;
						}
						let t763 = t755 & live;
						if any(&t763) {
							let t764 = cat_w(lo(x88), Z2);
							x90 = idda650566f6ef327(l, lid0, t763, x0, x8, t764, &mut x89);
							x91 = t7;
							let t765 = x25 + t66;
							let t766 = splat(4u32.wrapping_mul(x87));
							x92 = t765 + t766;
							let t767 = ceq_r(x90, t8);
							let t768 = t763 & t767;
							if any(&t768) {
								let t769: R<2>;
								let t770 = bits(&t768);
								if t770.count_ones() <= 2 {
									let t771 = words2(x4);
									let t772 = words2(x25);
									let t773 = words4(x89);
									let mut t774 = [0u32; 8];
									let mut t775 = t770;
									while t775 != 0 {
										let j = t775.trailing_zeros() as usize;
										t775 &= t775 - 1;
										let t776 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t771[j], t772[j], ((t773[8 + j] as u64) << 32 | t773[j] as u64) as i64);
										t774[j] = t776;
									}
									t769 = regs2(t774);
								} else {
									t769 = i54bcb1da4862f156(l, lid0, t768, x1, x4, x25, x89);
								}
								x93 = t769;
								let t777 = ceq_r(x93, t1);
								let t778 = t768 & t777;
								{
									res = bsl_r(t778, t725, res);
									live = live & !t778;
								}
								let t779 = t768 & live;
								if any(&t779) {
									x90 = bsl_r(t779, t9, x90);
									let t780 = x93 + t8;
									let t781 = t62 * t780;
									let t782 = x4 + t781;
									let t783 = ix_on(t779, t782);
									let t784 = ld_u32(x1 as *const u8, t783, 1);
									x91 = bsl_r(t779, t784, x91);
								}
							}
							let t785 = t763 & !t767;
							if any(&t785) {
								let t786 = ceq_r(x90, t725);
								let t787 = t785 & t786;
								{
									res = bsl_r(t787, t725, res);
									live = live & !t787;
								}
								let t788 = t785 & !t786;
								if any(&t788) {
									let t789 = ceq_r(x90, t7);
									let t790 = t788 & t789;
									{
										res = bsl_r(t790, t66, res);
										live = live & !t790;
									}
								}
							}
							let t791 = t763 & live;
							if any(&t791) {
								let t792 = splat(1u32.wrapping_shl(x87 as u32));
								let t793 = x86 | t792;
								x86 = bsl_r(t791, t793, x86);
								let t794 = t62 * x92;
								let t795 = x4 + t794;
								let t796 = words2(t795);
								stj_u32(t791, x90, |j| (x1 as *mut u8).add(t796[j] as usize * 1));
								let t797 = x92 + t8;
								let t798 = t62 * t797;
								let t799 = x4 + t798;
								let t800 = words2(t799);
								stj_u32(t791, x91, |j| (x1 as *mut u8).add(t800[j] as usize * 1));
								let t801: R<2> = lo(x89);
								let t802 = x92 + t9;
								let t803 = t62 * t802;
								let t804 = x4 + t803;
								let t805 = words2(t804);
								stj_u32(t791, t801, |j| (x1 as *mut u8).add(t805[j] as usize * 1));
								let t806 = shr64(x89, 32u64 as u32);
								let t807: R<2> = lo(t806);
								let t808 = x92 + t736;
								let t809 = t62 * t808;
								let t810 = x4 + t809;
								let t811 = words2(t810);
								stj_u32(t791, t807, |j| (x1 as *mut u8).add(t811[j] as usize * 1));
							}
						}
						let t812 = t755 & live;
						let t813 = x87;
						x87 = x87.wrapping_add(1u32);
						t755 = t755 & live;
					}
					if any(&live) {
						let t814 = splat(7u32);
						let t815 = x25 + t814;
						let t816 = t62 * t815;
						let t817 = x4 + t816;
						let t818 = words2(t817);
						stj_u32(live, x86, |j| (x1 as *mut u8).add(t818[j] as usize * 1));
						let t819 = x4 + t92;
						let t820 = words2(t819);
						stj_u32(live, x26, |j| (x1 as *mut u8).add(t820[j] as usize * 1));
						res = bsl_r(live, t7, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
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

/// `text_ok`.
pub(super) unsafe fn i535435037c83ca3a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let mut t0 = live;
	loop {
		let t1 = i11cc80dd59980fbb(l, lid0, t0, x0, &mut x1, &mut x2);
		x3 = t1;
		let t2 = Z2;
		let t3 = cne_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x3, t4);
		let t6 = t0 & t5;
		{
			let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t6, t7, res);
			live = live & !t6;
		}
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `merge_places_inner`.
pub(super) unsafe fn i53a41e8ed4aef794(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = i4367f4c19bc20b8b(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i61832cb40e1ea3a8(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			iabef349c68c7f698(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = i4367f4c19bc20b8b(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			ibf05fa951f3c5007(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i4367f4c19bc20b8b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i4367f4c19bc20b8b(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i12d9a258c735a3ef(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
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

/// `src_less`.
pub(super) unsafe fn i548c77de3e1dded3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = if06aaa78f10bec1e(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r]))));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = t2 & t3;
	res = t1 | t4;
	return res;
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

/// `phase_freeze`.
pub(super) unsafe fn i54bfba3838f86ed2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = ib9507f17ac7b4be4(l, lid0, live, x1);
	let t1 = i506ec0c0a150216d(l, lid0, live, x0);
	i5593c94f1575f9de(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	let t3 = id0f7700759e2e227(l, lid0, live, t2.as_ptr());
	let t4 = ib9507f17ac7b4be4(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = i9d514009506246fc(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = ieae8c45a690e4b58(l, lid0, live, x1);
	i5593c94f1575f9de(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `k0_pass_header_items_inner`.
pub(super) unsafe fn i54c942f5d2e1aa94(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i7d95f306e190d22a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i7d95f306e190d22a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_xown`.
pub(super) unsafe fn i5509b4d9d2ba88f5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i363b06b5ed58c25c(l, lid0, live, a1, x1);
	x2 = i2b9699e1792e407b(l, lid0, live, a0, t0);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x2, t1);
	let t3 = live & !t2;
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
				let t9 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), a1, x1);
				t7[j] = t9;
			}
			t5 = regs2(t7);
		} else {
			let t10 = i0f1bf1c1546fc93c(l, lid0, t3, a1, x1);
			t5 = splat(t10);
		}
		let t11 = splat(2u32);
		let t12 = ceq_r(t5, t11);
		t4 = bsl_r(t3, t12, t4);
	}
	let t13 = live & !t4;
	let mut t14: R<2> = t4;
	if any(&t13) {
		let t15: R<2>;
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words2(x2);
			let mut t18 = [0u32; 8];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a0, x0.wrapping_add(40usize), t17[j]);
				t18[j] = t20;
			}
			t15 = regs2(t18);
		} else {
			let t21 = splat64(a0 as usize as u64);
			t15 = i2d64cac5f5fe05c4(l, lid0, t13, t21, x0.wrapping_add(40usize), x2);
		}
		let t22 = cne_r(t15, t1);
		t14 = bsl_r(t13, t22, t14);
	}
	res = t14;
	return res;
}

/// `n_add`.
#[inline]
pub(super) unsafe fn i5530df9743aa1ba0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(4usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_decode_in`.
pub(super) unsafe fn i553d7b907fafb6fb(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: bool) -> bool {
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
		let t6 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), t5);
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
			let t9 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), t8);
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
			let t13 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), t12);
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

/// `wv_lost`.
pub(super) unsafe fn i55481fb557eee282(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, x2, x3, 2u32);
	let mut t1 = splat(if ((x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t0) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t2 = i4f49256f8d20c8e1(l, lid0, live, x0, x1, x2, x3, x4);
		let t3 = splat(4294967295u32);
		t1 = ceq_r(t2, t3);
	}
	res = t1;
	return res;
}

/// `rel_seal`.
pub(super) unsafe fn i5593c94f1575f9de(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0: u32;
	if ((x2) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		t0 = x2;
	}
	(x0.wrapping_add((x1 as u64) as usize).wrapping_add(16usize) as *mut u16).write_unaligned(t0 as u16);
	let t1: u32;
	if ((x2) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	(x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((x1.wrapping_add(36u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	let t2 = iab27b13fd62717fc(l, lid0, live, x0, x1);
	(x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t2);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() | 1u32);
}

/// `merge_enc_items_inner`.
pub(super) unsafe fn i55d89b8fa9aada0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i77af2356d3756bb7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i77af2356d3756bb7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_reindex`.
pub(super) unsafe fn i5628afa93e096e5a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = t11 & t20;
			let mut t22: R<2> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, x7);
				let t24 = ld_u32(x0 as *const u8, t23, 1);
				let t25 = splat(4294967295u32);
				let t26 = cne_r(t24, t25);
				t22 = bsl_r(t21, t26, t22);
			}
			let t27 = t22 & t11;
			if any(&t27) {
				let t28 = bits(&t11);
				let t29 = words2(x7);
				let mut t30 = t28;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					ib82c6cb66658fbd0(l, lid0, splat(u32::MAX), x0, t29[j]);
				}
			}
			let t31: R<2>;
			let t32 = bits(&t11);
			let t33 = words2(x7);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t33[j]);
				t34[j] = t36;
			}
			t31 = regs2(t34);
			x7 = t31;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}

/// `wv_key_hash`.
pub(super) unsafe fn i564e14d94ddf54b0(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut [R<4>; 16], x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = x4 as usize;
		x5 = (*x1)[t4];
		let t5: R<2> = lo(x5);
		let t6 = x3 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x3 = bsl_r(t1, t8, x3);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x3 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x3 = bsl_r(t1, t13, x3);
		let t14 = t1 & live;
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t16;
	return res;
}

/// `own_get`.
pub(super) unsafe fn i568a0c6776401c6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12 = t11 * x1;
		let t13 = t10 + t12;
		let t14: R<2> = lo(t13);
		let t15 = t8 + cat_w(t14, Z2);
		let t16 = lda_u32(t15, t5);
		let t17 = i599791473095fe86(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = bsl_w(t5, t17, t4);
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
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

/// `span_set`.
pub(super) unsafe fn i56bee6919b727b41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: u32) {
	let mut x5 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(!x4.wrapping_sub(1u32));
	let t1 = x1 & t0;
	x5 = cat_w(lo(t1), Z2);
	let t2 = Z2;
	let t3 = ceq_r(x3, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat(0i32 as u32);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		let t8: R<2> = lo(x2);
		let t9 = cat_w(t8, Z2) - x5;
		let t10: u64 = (x4 as i64) as u64;
		let t11 = splat(t10 as u32);
		let t12 = splat((t10 >> 32) as u32);
		let (mut t13xl, mut t13xh, mut t13yl, mut t13yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t13xl.as_mut_ptr().add(0), t9[0]); vst1q_u32(t13xh.as_mut_ptr().add(0), t9[2]); vst1q_u32(t13yl.as_mut_ptr().add(0), t11[0]); vst1q_u32(t13yh.as_mut_ptr().add(0), t12[0]);
		vst1q_u32(t13xl.as_mut_ptr().add(4), t9[1]); vst1q_u32(t13xh.as_mut_ptr().add(4), t9[3]); vst1q_u32(t13yl.as_mut_ptr().add(4), t11[1]); vst1q_u32(t13yh.as_mut_ptr().add(4), t12[1]);
		for j in 0..8 { let q = (((t13xh[j] as u64) << 32 | t13xl[j] as u64) as i64).checked_div(((t13yh[j] as u64) << 32 | t13yl[j] as u64) as i64).unwrap_or(0) as u64; t13xl[j] = q as u32; t13xh[j] = (q >> 32) as u32; }
		let t14: R<2> = R([vld1q_u32(t13xl.as_ptr().add(0)), vld1q_u32(t13xl.as_ptr().add(4))]);
		let t15: R<2> = R([vld1q_u32(t13xh.as_ptr().add(0)), vld1q_u32(t13xh.as_ptr().add(4))]);
		let t16 = cat_w(t14, t15);
		let t17: R<2> = lo(t16);
		t4 = bsl_r(t6, t17, t4);
	}
	let t18 = words2(x1);
	stj_u32(live, t4, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
	let t19 = splat(4u32);
	let t20 = x1 + t19;
	let t21 = words2(t20);
	stj_u32(live, x3, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
}

/// `ch_fn_state`.
pub(super) unsafe fn i57119e23a1124164(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: R<2>, x8: &mut R<2>, x9: &mut R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
	(*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0] = bsl_r(live, t0, (*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0]);
	x10 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x10);
		let t3 = clt_r(t2, x7);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = splat64(x1 as usize as u64);
		let t5 = splat(x10);
		x11 = i16d54155c91d1f36(l, lid0, t1, x0, t4, x4, x5, x6, t5);
		x12 = splat64(0i64 as u64);
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x11, t6);
		let mut t8 = Z2;
		let t9 = t1 & t7;
		let t10 = t1 & !t7;
		{
			t8 = bsl_r(t9, t0, t8);
		}
		if any(&t10) {
			let t11 = cat_w(lo(x11), Z2);
			let t12 = idda650566f6ef327(l, lid0, t10, x0, x4, t11, &mut x12);
			t8 = bsl_r(t10, t12, t8);
		}
		x13 = t8;
		let t13 = splat(4u32);
		let t14 = ceq_r(x13, t13);
		let t15 = splat(5u32);
		let t16 = ceq_r(x13, t15);
		let t17 = t14 | t16;
		let t18 = t1 & t17;
		if any(&t18) {
			let t19 = splat(1u32.wrapping_shl(x10 as u32));
			let t20 = (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] | t19;
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(t18, t20, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
		}
		let t21 = t1 & !t17;
		if any(&t21) {
			let t22 = splat(1u32);
			let t23 = ceq_r(x13, t22);
			let t24 = t21 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26: R<2>;
				let t27 = bits(&t24);
				if t27.count_ones() <= 2 {
					let t28 = words2(x2);
					let t29 = words2(x3);
					let t30 = words4(x12);
					let mut t31 = [0u32; 8];
					let mut t32 = t27;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t28[j], t29[j], ((t30[8 + j] as u64) << 32 | t30[j] as u64) as i64);
						t31[j] = t33;
					}
					t26 = regs2(t31);
				} else {
					t26 = i54bcb1da4862f156(l, lid0, t24, x1, x2, x3, x12);
				}
				let t34 = cne_r(t26, t6);
				t25 = bsl_r(t24, t34, t25);
			}
			let t35 = t21 & t25;
			if any(&t35) {
				let t36 = splat(1u32.wrapping_shl(x10 as u32));
				let t37 = (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] | t36;
				(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(t35, t37, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
			}
			let t38 = t21 & !t25;
			if any(&t38) {
				let t39 = splat(6u32);
				let t40 = ceq_r(x13, t39);
				let t41 = t38 & t40;
				if any(&t41) {
					let t42 = splat(1u32.wrapping_shl(x10 as u32));
					let t43 = (*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0] | t42;
					(*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0] = bsl_r(t41, t43, (*(core::ptr::addr_of_mut!(*x9) as *mut [R<2>; 1]))[0]);
				}
				let t44 = t38 & !t40;
				if any(&t44) {
					let t45 = ceq_r(x13, t0);
					let t46 = splat(x10.wrapping_add(1u32));
					let t47 = clt_r(t46, x7);
					let t48 = t45 & t47;
					let t49 = t44 & t48;
					{
						let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t49, t50, res);
						live = live & !t49;
					}
				}
			}
		}
		let t51 = t1 & live;
		let t52 = x10;
		x10 = x10.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t53 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t53, res);
		live = live & !live;
	}
	res
}

/// `wave_retract_write_items_n`.
#[inline]
pub(super) unsafe fn i572007173314cc42(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = id97af64fc56f8a79(l, lid0, live, t0);
	return res;
}

/// `k0_is_shape`.
pub(super) unsafe fn i5733858b14f3ed87(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t1, 272);
	let t3 = eq64(t2, splat64(0i64 as u64));
	let t4 = live & !t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6: R<2>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let t8 = words2(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ie30197174507ac87(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t8[j]);
				t9[j] = vgetq_lane_u32::<0>(t11[0]);
			}
			t6 = regs2(t9);
		} else {
			let t12: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(272))));
			let t13: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(272))));
			let t14 = cat_w(lo(t12), lo(t13));
			let t15 = splat64(x0b as usize as u64) + t14;
			let t16 = cat_w(lo(t15), hi(t15));
			t6 = icd83627117990083(l, lid0, t4, t16, x1);
		}
		let t17 = splat(18u32);
		let t18 = cne_r(t6, t17);
		t5 = bsl_r(t4, t18, t5);
	}
	let t19 = live & t5;
	{
		let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t19, t20, res);
		live = live & !t19;
	}
	if any(&live) {
		let t21: R<2>;
		let t22 = bits(&live);
		if t22.count_ones() <= 2 {
			let t23 = words2(x1);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t23[j], 2u32);
				t24[j] = vgetq_lane_u32::<0>(t26[0]);
			}
			t21 = regs2(t24);
		} else {
			let t27: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(272))));
			let t28: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(272))));
			let t29 = cat_w(lo(t27), lo(t28));
			let t30 = splat64(x0b as usize as u64) + t29;
			let t31 = cat_w(lo(t30), hi(t30));
			t21 = i52a52a764aff6ca5(l, lid0, live, t31, x1, 2u32);
		}
		x2 = t21;
		let t32 = splat(4294967295u32);
		let t33 = cne_r(x2, t32);
		let t34 = live & t33;
		let mut t35: R<2> = t33;
		if any(&t34) {
			let t36: R<4>;
			let t37 = bits(&t34);
			if t37.count_ones() <= 2 {
				let t38 = words2(x2);
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t38[j]);
					let t42: u64 = t41 as u64;
					t39[j] = t42 as u32;
					t39[8 + j] = (t42 >> 32) as u32;
				}
				t36 = regs4(t39);
			} else {
				let t43: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(272))));
				let t44: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(272))));
				let t45 = cat_w(lo(t43), lo(t44));
				let t46 = splat64(x0b as usize as u64) + t45;
				let t47 = cat_w(lo(t46), hi(t46));
				t36 = i1191676f798a88c6(l, lid0, t34, t47, x2);
			}
			let t48 = ix_on(t34, t0);
			let t49 = ld_u64(x0b.wrapping_add(224u64 as usize) as *const u8, t48, 272);
			let t50 = eq64(t36, t49);
			t35 = bsl_r(t34, t50, t35);
		}
		res = bsl_r(live, t35, res);
		live = live & !live;
	}
	res
}

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i573ef13bf854d876(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t1 = splat(255u32);
	res = t0 & t1;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
pub(super) unsafe fn i574d8ee121029aee(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `k0_atom`.
pub(super) unsafe fn i574f776aa0c12f83(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<2>, x6: &mut R<2>) -> R<2> {
	let [mut x8, mut x9] = [Z2; 2];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = iae3e3f1481268e5d(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x8, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x8, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t6, 272);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z2);
		let t10 = splat64(((-1i32) as i64) as u64);
		i72022d2461ad8206(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, t10, x4, x7);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x5);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(272)), t13[j], 30u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = regs2(t14);
		} else {
			let t17: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(272))));
			let t18: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(272))));
			let t19 = cat_w(lo(t17), lo(t18));
			let t20 = splat64(x0b as usize as u64) + t19;
			let t21 = cat_w(lo(t20), hi(t20));
			t11 = i52a52a764aff6ca5(l, lid0, live, t21, x5, 30u32);
		}
		x9 = t11;
		let t22 = splat(4294967295u32);
		let t23 = ceq_r(x9, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			t24 = bsl_r(t25, t22, t24);
		}
		if any(&t26) {
			let t27 = i040a599482d3cbd8(l, lid0, t26, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t24 = bsl_r(t26, t27, t24);
		}
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `st_op`.
#[inline]
pub(super) unsafe fn i57573a10148c7564(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	res = lda_u32(t1, live);
	return res;
}

/// `src_of`.
pub(super) unsafe fn i57a1c2a52ee79454(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 48]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x4_8: *const u8 = core::ptr::null();
	let mut x5_8: u32 = 0;
	let mut x4_16: *const u8 = core::ptr::null();
	let mut x4_24: *const u8 = core::ptr::null();
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let [mut x6, mut x4_44] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4_16 = t0.wrapping_add(432usize);
	if x3 {
		x4_8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_24 = x4_8.wrapping_add(344usize);
		x4_40 = (x2 as *const u32).read_unaligned();
		let t1 = ib982d6185cf64269(l, lid0, live, x4_8);
		x4_44 = splat(t1);
		x4_32 = 4294967295u32;
		x4_36 = 0u32;
		let mut t2 = [[0u8; 48]; 8];
		let t3 = words2(x4_44);
		for j in 0..8 { (t2[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t2[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t2[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t2[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t2[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t2[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t2[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t2[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = 0u64 as u64 as usize as *const u8;
	x4_32 = x5_0;
	x4_36 = x5_4;
	x4_40 = x5_8;
	let t4 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t5 = if760e5411abc21d8(l, lid0, live, arg0, x5_0);
	let t6 = idd17666eae9f8eed(l, lid0, live, t5);
	let t7: u32;
	if t6 {
		t7 = 344u32;
	} else {
		t7 = 432u32;
	}
	x4_24 = t4.wrapping_add((t7 as u64) as usize);
	x4_44 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t8 = splat64(arg0 as usize as u64);
		let t9 = ic82fd22c545d7b01(l, lid0, live, t8, x6);
		let t10 = iota(0u32);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		let t15 = t12 - t14;
		let t16 = i20da1b892bfed53a(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		let t17 = t15 + t16;
		x4_44 = x4_44 + t17;
		let t18 = ix_on(live, t10);
		x6 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t19 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t20 = [[0u8; 48]; 8];
	let t21 = words2(x4_44);
	for j in 0..8 { (t20[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t20[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x4_8); (t20[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(x4_16); (t20[j].as_mut_ptr().add(24) as *mut *const u8).write_unaligned(x4_24); (t20[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t20[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36); (t20[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40); (t20[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t21[j]); }
	for j in 0..8 { { res[j] = (((t20.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `wv_room_value`.
pub(super) unsafe fn i57c85fee6628e56a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1 = t0 * x1;
	let t2 = splat(384u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u64(t5, live);
	return res;
}

/// `sk_rho`.
pub(super) unsafe fn i57e3d928ef3cb995(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = x0.wrapping_shl(8u64 as u32) | 128u64;
	x2 = 0u32;
	loop {
		if !((x1 & 9223372036854775808u64) == 0u64) { break; }
		x1 = x1.wrapping_shl(1u64 as u32);
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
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

/// `ch_first2`.
pub(super) unsafe fn i58101d936f54d633(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: R<4>, x3: R<4>) -> R<2> {
	let mut x4 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x1) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = idb88899c82cb6d22(l, lid0, live, x0, x1, 0u32, x2, 1u32, x3);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	res = ia1e5bde1aff41bb7(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `perm_span`.
pub(super) unsafe fn i581794477f5ef7a3(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> [[u8; 8]; 8] {
	let [mut x4, mut x5_0, mut x5_4] = [Z2; 3];
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x2 = x0 + splat64(8u64);
	let t0 = addrs_w(x2, live);
	x3 = x0 + splat64(72u64);
	let t1 = addrs_w(x3, live);
	x4 = i47ada9de22539ade(l, lid0, live, x2, x1);
	let t2 = Z2;
	x5_0 = t2;
	x5_4 = t2;
	x5_0 = t2;
	x5_4 = t2;
	let t3 = ia91eaf7b013fae08(l, lid0, live, x2);
	let t4 = clt_r(x4, t3);
	let t5 = live & t4;
	let mut t6: R<2> = t4;
	if any(&t5) {
		let t7: R<4>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = words4(x2);
			let t10 = words2(x4);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				let t14: u64 = t13 as u64;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			t7 = i9429ea1a8ac414d9(l, lid0, t5, x2, x4);
		}
		let t15 = eq64(t7, x1);
		t6 = bsl_r(t5, t15, t6);
	}
	let t16 = live & t6;
	{
		let t17: R<4>;
		let t18 = bits(&t16);
		if t18.count_ones() <= 2 {
			let t19 = words4(x3);
			let t20 = words2(x4);
			let mut t21 = [0u32; 16];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				let t24: u64 = t23 as u64;
				t21[j] = t24 as u32;
				t21[8 + j] = (t24 >> 32) as u32;
			}
			t17 = regs4(t21);
		} else {
			t17 = i9429ea1a8ac414d9(l, lid0, t16, x3, x4);
		}
		let t25: R<2> = lo(t17);
		x5_0 = bsl_r(t16, t25, x5_0);
		let t26 = splat(1u32);
		let t27 = x4 + t26;
		let t28: R<4>;
		let t29 = bits(&t16);
		if t29.count_ones() <= 2 {
			let t30 = words4(x3);
			let t31 = words2(t27);
			let mut t32 = [0u32; 16];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j]);
				let t35: u64 = t34 as u64;
				t32[j] = t35 as u32;
				t32[8 + j] = (t35 >> 32) as u32;
			}
			t28 = regs4(t32);
		} else {
			t28 = i9429ea1a8ac414d9(l, lid0, t16, x3, t27);
		}
		let t36: R<2> = lo(t28);
		x5_4 = bsl_r(t16, t36, x5_4);
	}
	let mut t37 = [[0u8; 8]; 8];
	let t38 = words2(x5_0);
	let t39 = words2(x5_4);
	for j in 0..8 { (t37[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t38[j]); (t37[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t39[j]); }
	for j in 0..8 { { res[j] = (((t37.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn i5818e9d9f297462b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned((x0.wrapping_add((x1 as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add((x1.wrapping_add(48u32) as u64) as usize) as *const u64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned((x0.wrapping_add((x1.wrapping_add(60u32) as u64) as usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(64u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(72u32) as u64) as usize) as *const i64).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned((x0.wrapping_add((x1.wrapping_add(80u32) as u64) as usize) as *const i64).read_unaligned());
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

