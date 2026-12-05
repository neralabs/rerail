//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
pub(super) unsafe fn i4536b81a3d0588eb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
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
		x11 = ie75283f2733718dc(l, lid0, live, x0, x1, x8, x9);
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 16];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t10 = regs4(t12);
		} else {
			let t16 = i2d811dd0d40d6ed8(l, lid0, live, x1, 29u32);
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
				let t21 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 28u32);
				let t22: u64 = t21 as u64;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t17 = regs4(t19);
		} else {
			let t23 = i2d811dd0d40d6ed8(l, lid0, live, x1, 28u32);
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
				let t28 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 30u32);
				let t29: u64 = t28 as u64;
				t26[j] = t29 as u32;
				t26[8 + j] = (t29 >> 32) as u32;
			}
			t24 = regs4(t26);
		} else {
			let t30 = i2d811dd0d40d6ed8(l, lid0, live, x1, 30u32);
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
					let t42 = iafb73b35071155ff(l, lid0, splat(u32::MAX), x1, ((t39[8 + j] as u64) << 32 | t39[j] as u64) as i64);
					t40[j] = if t42 { u32::MAX } else { 0 };
				}
				t37 = regs2(t40);
			} else {
				let t43 = splat64(x1 as usize as u64);
				t37 = i1fd7a0c059d4645f(l, lid0, t32, t43, t36);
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
							let t245 = if55a6b1dd1e1deae(l, lid0, t241, x0, x1, x4, x25, x8, x9, t244, x11, x23, x10);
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
					x54 = i46fc3f1cd6c20fe7(l, lid0, t317, x0, x1, x4, x25, x8, x9, x47, &mut x26, &mut x53);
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

/// `k0_walk`.
pub(super) unsafe fn i455d0bdced0dca9a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x27: u32 = 0;
	let mut x31: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x32, mut x33] = [Z2; 26];
	let [mut x4, mut x8] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64(x0b as usize as u64) + t3;
	x4 = cat_w(lo(t4), hi(t4));
	let t5 = addrs_w(x4, live);
	let t6 = i25e9e3f81f4fd389(l, lid0, live, x0b, x0i, x2);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = i225fad5b05195b47(l, lid0, t7, x0b, x0i, x1b, x1i, x2, &mut (*x3));
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9: R<2>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let t11 = words4(x4);
			let t12 = words2(x2);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j]);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t9 = regs2(t13);
		} else {
			t9 = icd83627117990083(l, lid0, live, x4, x2);
		}
		let t16 = splat(21u32);
		let t17 = cne_r(t9, t16);
		let t18 = live & t17;
		if any(&t18) {
			let mut t19 = t18;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t19, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t20 = splat(4u32);
				res = bsl_r(t19, t20, res);
				live = live & !t19;
				t19 = t19 & live;
				if any(&t19) {
					let t21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t19 = t19 & t21;
				}
				if !any(&t19) { break; }
			}
		}
		if any(&live) {
			let t22 = splat(4294967295u32);
			x5 = t22;
			let t23 = Z2;
			x6 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words4(x4);
				let t27 = words2(x2);
				let mut t28 = [0u32; 8];
				let mut t29 = t25;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t26[8 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8, t27[j]);
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t24 = regs2(t28);
			} else {
				t24 = iea4eee967b6b08c6(l, lid0, live, x4, x2);
			}
			x7 = t24;
			let mut t31 = live;
			loop {
				let t32 = cne_r(x7, t22);
				t31 = t31 & t32;
				if !any(&t31) { break; }
				let t33: R<2>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = words4(x4);
					let t36 = words2(x7);
					let mut t37 = [0u32; 8];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = i7da9cde435c5ddae(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j]);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = regs2(t37);
				} else {
					t33 = ifba2ebb051417312(l, lid0, t31, x4, x7);
				}
				let t40 = splat(26u32);
				let t41 = ceq_r(t33, t40);
				let t42 = t31 & t41;
				{
					let t43 = ceq_r(x6, t23);
					let mut t44 = Z2;
					let t45 = t42 & t43;
					let t46 = t42 & !t43;
					{
						t44 = bsl_r(t45, x7, t44);
					}
					{
						t44 = bsl_r(t46, x5, t44);
					}
					x5 = bsl_r(t42, t44, x5);
					let t47 = x6;
					x6 = x6 - t42;
				}
				let t48 = t31 & live;
				let t49: R<2>;
				let t50 = bits(&t48);
				if t50.count_ones() <= 2 {
					let t51 = words4(x4);
					let t52 = words2(x2);
					let t53 = words2(x7);
					let mut t54 = [0u32; 8];
					let mut t55 = t50;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j], t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t49 = regs2(t54);
				} else {
					t49 = i2ee9ccd76df894b7(l, lid0, t48, x4, x2, x7);
				}
				x7 = t49;
			}
			let t57 = splat(1u32);
			let t58 = cne_r(x6, t57);
			let t59 = live & t58;
			if any(&t59) {
				let mut t60 = t59;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t60, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t61 = splat(5u32);
					res = bsl_r(t60, t61, res);
					live = live & !t60;
					t60 = t60 & live;
					if any(&t60) {
						let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t60 = t60 & t62;
					}
					if !any(&t60) { break; }
				}
			}
			if any(&live) {
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = words4(x4);
					let t66 = words2(x5);
					let mut t67 = [0u32; 8];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 29u32);
						t67[j] = vgetq_lane_u32::<0>(t69[0]);
					}
					t63 = regs2(t67);
				} else {
					t63 = i52a52a764aff6ca5(l, lid0, live, x4, x5, 29u32);
				}
				let t70 = cne_r(t63, t22);
				let t71 = live & t70;
				if any(&t71) {
					let mut t72 = t71;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t72, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t73 = splat(6u32);
						res = bsl_r(t72, t73, res);
						live = live & !t72;
						t72 = t72 & live;
						if any(&t72) {
							let t74 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t72 = t72 & t74;
						}
						if !any(&t72) { break; }
					}
				}
				if any(&live) {
					let t75: R<2>;
					let t76 = bits(&live);
					if t76.count_ones() <= 2 {
						let t77 = words4(x4);
						let t78 = words2(x2);
						let mut t79 = [0u32; 8];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], 28u32);
							t79[j] = vgetq_lane_u32::<0>(t81[0]);
						}
						t75 = regs2(t79);
					} else {
						t75 = i52a52a764aff6ca5(l, lid0, live, x4, x2, 28u32);
					}
					let t82 = cne_r(t75, t22);
					let t83 = live & t82;
					if any(&t83) {
						let mut t84 = t83;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t84, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t85 = splat(7u32);
							res = bsl_r(t84, t85, res);
							live = live & !t84;
							t84 = t84 & live;
							if any(&t84) {
								let t86 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t84 = t84 & t86;
							}
							if !any(&t84) { break; }
						}
					}
					if any(&live) {
						let mut t87 = live;
						loop {
							x9 = ie1bc6075f82523d3(l, lid0, t87, x0b, x0i, x5, &mut x8, &mut (*x3));
							let t88 = cne_r(x9, t22);
							let t89 = t87 & t88;
							{
								res = bsl_r(t89, x9, res);
								live = live & !t89;
							}
							t87 = t87 & live;
							if any(&t87) {
								let t90 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t87 = t87 & t90;
							}
							if !any(&t87) { break; }
						}
						if any(&live) {
							let t91 = ix_on(live, t0);
							let t92 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t91, 296);
							let t93 = cat_w(lo(x2), Z2);
							let t94 = splat64(0i64 as u64);
							i72022d2461ad8206(l, lid0, live, x1b, x1i, 0u32, t92, t93, x8, t94, t94, t94);
							let t95: R<2>;
							let t96 = bits(&live);
							if t96.count_ones() <= 2 {
								let t97 = words4(x4);
								let t98 = words2(x5);
								let mut t99 = [0u32; 8];
								let mut t100 = t96;
								while t100 != 0 {
									let j = t100.trailing_zeros() as usize;
									t100 &= t100 - 1;
									let t101 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], 30u32);
									t99[j] = vgetq_lane_u32::<0>(t101[0]);
								}
								t95 = regs2(t99);
							} else {
								t95 = i52a52a764aff6ca5(l, lid0, live, x4, x5, 30u32);
							}
							x10 = t95;
							let t102 = cne_r(x10, t22);
							let t103 = live & t102;
							if any(&t103) {
								let mut t104 = t103;
								loop {
									let t105 = splat((-1i32) as u32);
									x11 = iad0c1212c4c18ed2(l, lid0, t104, x0b, x0i, x1b, x1i, x2, t105, x10, &mut (*x3));
									let t106 = cne_r(x11, t22);
									let t107 = t104 & t106;
									{
										res = bsl_r(t107, x11, res);
										live = live & !t107;
									}
									t104 = t104 & live;
									if any(&t104) {
										let t108 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t104 = t104 & t108;
									}
									if !any(&t104) { break; }
								}
							}
							if any(&live) {
								let t109: R<2>;
								let t110 = bits(&live);
								if t110.count_ones() <= 2 {
									let t111 = words4(x4);
									let t112 = words2(x2);
									let mut t113 = [0u32; 8];
									let mut t114 = t110;
									while t114 != 0 {
										let j = t114.trailing_zeros() as usize;
										t114 &= t114 - 1;
										let t115 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t111[8 + j] as u64) << 32 | t111[j] as u64) as usize as *const u8, t112[j], 27u32);
										t113[j] = vgetq_lane_u32::<0>(t115[0]);
									}
									t109 = regs2(t113);
								} else {
									t109 = i52a52a764aff6ca5(l, lid0, live, x4, x2, 27u32);
								}
								x12 = t109;
								let t116 = ceq_r(x12, t22);
								let t117 = live & t116;
								{
									res = bsl_r(t117, t22, res);
									live = live & !t117;
								}
								if any(&live) {
									let t118: R<2>;
									let t119 = bits(&live);
									if t119.count_ones() <= 2 {
										let t120 = words4(x4);
										let t121 = words2(x12);
										let mut t122 = [0u32; 8];
										let mut t123 = t119;
										while t123 != 0 {
											let j = t123.trailing_zeros() as usize;
											t123 &= t123 - 1;
											let t124 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t120[8 + j] as u64) << 32 | t120[j] as u64) as usize as *const u8, t121[j]);
											t122[j] = vgetq_lane_u32::<0>(t124[0]);
										}
										t118 = regs2(t122);
									} else {
										t118 = icd83627117990083(l, lid0, live, x4, x12);
									}
									let t125 = splat(23u32);
									let t126 = cne_r(t118, t125);
									let t127 = live & t126;
									if any(&t127) {
										let mut t128 = t127;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t128, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
											let t129 = splat(8u32);
											res = bsl_r(t128, t129, res);
											live = live & !t128;
											t128 = t128 & live;
											if any(&t128) {
												let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t128 = t128 & t130;
											}
											if !any(&t128) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										let t131: R<2>;
										let t132 = bits(&live);
										if t132.count_ones() <= 2 {
											let t133 = words4(x4);
											let t134 = words2(x12);
											let mut t135 = [0u32; 8];
											let mut t136 = t132;
											while t136 != 0 {
												let j = t136.trailing_zeros() as usize;
												t136 &= t136 - 1;
												let t137 = i8c3dee87bf7742df(l, lid0, splat(u32::MAX), ((t133[8 + j] as u64) << 32 | t133[j] as u64) as usize as *const u8, t134[j]);
												t135[j] = vgetq_lane_u32::<0>(t137[0]);
											}
											t131 = regs2(t135);
										} else {
											t131 = iea4eee967b6b08c6(l, lid0, live, x4, x12);
										}
										x14 = t131;
										let mut t138 = live;
										loop {
											let t139 = cne_r(x14, t22);
											t138 = t138 & t139;
											if !any(&t138) { break; }
											let mut t140 = Z2;
											let t141: R<2>;
											let t142 = bits(&t138);
											if t142.count_ones() <= 2 {
												let t143 = words4(x4);
												let t144 = words2(x14);
												let mut t145 = [0u32; 8];
												let mut t146 = t142;
												while t146 != 0 {
													let j = t146.trailing_zeros() as usize;
													t146 &= t146 - 1;
													let t147 = ide0b91f5240ed81a(l, lid0, splat(u32::MAX), ((t143[8 + j] as u64) << 32 | t143[j] as u64) as usize as *const u8, t144[j]);
													t145[j] = vgetq_lane_u32::<0>(t147[0]);
												}
												t141 = regs2(t145);
											} else {
												t141 = i2ec516cdbf5d05e8(l, lid0, t138, x4, x14);
											}
											let t148 = !t141;
											let t149 = t138 & t148;
											if any(&t149) {
												t140 = t140 | t149;
											}
											let t150: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t138[r], live[r]), t140[r])));
											if any(&t150) {
												let t151: R<2>;
												let t152 = bits(&t150);
												if t152.count_ones() <= 2 {
													let t153 = words4(x4);
													let t154 = words2(x14);
													let mut t155 = [0u32; 8];
													let mut t156 = t152;
													while t156 != 0 {
														let j = t156.trailing_zeros() as usize;
														t156 &= t156 - 1;
														let t157 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
														t155[j] = vgetq_lane_u32::<0>(t157[0]);
													}
													t151 = regs2(t155);
												} else {
													t151 = icd83627117990083(l, lid0, t150, x4, x14);
												}
												x15 = t151;
												let t158 = splat(25u32);
												let t159 = ceq_r(x15, t158);
												let t160 = t150 & t159;
												if any(&t160) {
													let mut t161 = t160;
													loop {
														let t162 = ix_on(t161, t0);
														let t163 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t162, 296);
														x16 = idf4f345ca17d2e79(l, lid0, t161, x0b, x0i, x1b, x1i, x2, x13, t163, x14, &mut (*x3));
														let t164 = cne_r(x16, t22);
														let t165 = t161 & t164;
														{
															res = bsl_r(t165, x16, res);
															live = live & !t165;
														}
														t161 = t161 & live;
														if any(&t161) {
															let t166 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
															t161 = t161 & t166;
														}
														if !any(&t161) { break; }
													}
												}
												let t167 = t150 & !t159;
												if any(&t167) {
													let t168 = splat(26u32);
													let t169 = ceq_r(x15, t168);
													let t170 = t167 & t169;
													if any(&t170) {
														let t171: R<2>;
														let t172 = bits(&t170);
														if t172.count_ones() <= 2 {
															let t173 = words4(x4);
															let t174 = words2(x14);
															let mut t175 = [0u32; 8];
															let mut t176 = t172;
															while t176 != 0 {
																let j = t176.trailing_zeros() as usize;
																t176 &= t176 - 1;
																let t177 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t173[8 + j] as u64) << 32 | t173[j] as u64) as usize as *const u8, t174[j], 33u32);
																t175[j] = vgetq_lane_u32::<0>(t177[0]);
															}
															t171 = regs2(t175);
														} else {
															t171 = i52a52a764aff6ca5(l, lid0, t170, x4, x14, 33u32);
														}
														x17 = t171;
														let t178 = ceq_r(x17, t22);
														let t179 = t170 & t178;
														if any(&t179) {
															let mut t180 = t179;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t180, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t181 = splat(9u32);
																res = bsl_r(t180, t181, res);
																live = live & !t180;
																t180 = t180 & live;
																if any(&t180) {
																	let t182 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t180 = t180 & t182;
																}
																if !any(&t180) { break; }
															}
														}
														let t183: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t140[r])));
														if any(&t183) {
															let t184: R<2>;
															let t185 = bits(&t183);
															if t185.count_ones() <= 2 {
																let t186 = words4(x4);
																let t187 = words2(x17);
																let mut t188 = [0u32; 8];
																let mut t189 = t185;
																while t189 != 0 {
																	let j = t189.trailing_zeros() as usize;
																	t189 &= t189 - 1;
																	let t190 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t186[8 + j] as u64) << 32 | t186[j] as u64) as usize as *const u8, t187[j]);
																	t188[j] = vgetq_lane_u32::<0>(t190[0]);
																}
																t184 = regs2(t188);
															} else {
																t184 = icd83627117990083(l, lid0, t183, x4, x17);
															}
															let t191 = cne_r(t184, t158);
															let t192 = t183 & t191;
															if any(&t192) {
																let mut t193 = t192;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t193, x17, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t194 = splat(10u32);
																	res = bsl_r(t193, t194, res);
																	live = live & !t193;
																	t193 = t193 & live;
																	if any(&t193) {
																		let t195 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t193 = t193 & t195;
																	}
																	if !any(&t193) { break; }
																}
															}
															let t196: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t183[r], live[r]), t140[r])));
															if any(&t196) {
																let mut t197 = t196;
																loop {
																	let t198 = ix_on(t197, t0);
																	let t199 = ld_u64(x0b.wrapping_add(192u64 as usize) as *const u8, t198, 296);
																	x18 = idf4f345ca17d2e79(l, lid0, t197, x0b, x0i, x1b, x1i, x2, x13, t199, x17, &mut (*x3));
																	let t200 = cne_r(x18, t22);
																	let t201 = t197 & t200;
																	{
																		res = bsl_r(t201, x18, res);
																		live = live & !t201;
																	}
																	t197 = t197 & live;
																	if any(&t197) {
																		let t202 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t197 = t197 & t202;
																	}
																	if !any(&t197) { break; }
																}
															}
														}
													}
													let t203 = t167 & !t169;
													if any(&t203) {
														let t204 = splat(27u32);
														let t205 = ceq_r(x15, t204);
														let t206 = t203 & t205;
														if any(&t206) {
															let t207: R<2>;
															let t208 = bits(&t206);
															if t208.count_ones() <= 2 {
																let t209 = words4(x4);
																let t210 = words2(x14);
																let mut t211 = [0u32; 8];
																let mut t212 = t208;
																while t212 != 0 {
																	let j = t212.trailing_zeros() as usize;
																	t212 &= t212 - 1;
																	let t213 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t209[8 + j] as u64) << 32 | t209[j] as u64) as usize as *const u8, t210[j], 35u32);
																	t211[j] = vgetq_lane_u32::<0>(t213[0]);
																}
																t207 = regs2(t211);
															} else {
																t207 = i52a52a764aff6ca5(l, lid0, t206, x4, x14, 35u32);
															}
															x19 = t207;
															let t214 = ceq_r(x19, t22);
															let t215 = t206 & t214;
															if any(&t215) {
																let mut t216 = t215;
																loop {
																	(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t216, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																	let t217 = splat(11u32);
																	res = bsl_r(t216, t217, res);
																	live = live & !t216;
																	t216 = t216 & live;
																	if any(&t216) {
																		let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																		t216 = t216 & t218;
																	}
																	if !any(&t216) { break; }
																}
															}
															let t219: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t206[r], live[r]), t140[r])));
															if any(&t219) {
																let t220: R<2>;
																let t221 = bits(&t219);
																if t221.count_ones() <= 2 {
																	let t222 = words4(x4);
																	let t223 = words2(x14);
																	let mut t224 = [0u32; 8];
																	let mut t225 = t221;
																	while t225 != 0 {
																		let j = t225.trailing_zeros() as usize;
																		t225 &= t225 - 1;
																		let t226 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t222[8 + j] as u64) << 32 | t222[j] as u64) as usize as *const u8, t223[j], 36u32);
																		t224[j] = vgetq_lane_u32::<0>(t226[0]);
																	}
																	t220 = regs2(t224);
																} else {
																	t220 = i52a52a764aff6ca5(l, lid0, t219, x4, x14, 36u32);
																}
																x20 = t220;
																let t227 = ceq_r(x20, t22);
																let mut t228 = Z2;
																let t229 = t219 & t227;
																let t230 = t219 & !t227;
																{
																	t228 = bsl_r(t229, t23, t228);
																}
																if any(&t230) {
																	let t231: R<2>;
																	let t232 = bits(&t230);
																	if t232.count_ones() <= 2 {
																		let t233 = words4(x4);
																		let t234 = words2(x20);
																		let mut t235 = [0u32; 8];
																		let mut t236 = t232;
																		while t236 != 0 {
																			let j = t236.trailing_zeros() as usize;
																			t236 &= t236 - 1;
																			let t237 = ie30197174507ac87(l, lid0, splat(u32::MAX), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j]);
																			t235[j] = vgetq_lane_u32::<0>(t237[0]);
																		}
																		t231 = regs2(t235);
																	} else {
																		t231 = icd83627117990083(l, lid0, t230, x4, x20);
																	}
																	t228 = bsl_r(t230, t231, t228);
																}
																x21 = t228;
																let t238 = splat(31u32);
																let t239 = ceq_r(x21, t238);
																let t240 = splat(32u32);
																let t241 = ceq_r(x21, t240);
																let t242 = t239 | t241;
																let t243 = t219 & t242;
																let mut t244: R<2> = t242;
																if any(&t243) {
																	let t245: R<4>;
																	let t246 = bits(&t243);
																	if t246.count_ones() <= 2 {
																		let t247 = words2(x19);
																		let mut t248 = [0u32; 16];
																		let mut t249 = t246;
																		while t249 != 0 {
																			let j = t249.trailing_zeros() as usize;
																			t249 &= t249 - 1;
																			let t250 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t247[j]);
																			let t251: u64 = t250 as u64;
																			t248[j] = t251 as u32;
																			t248[8 + j] = (t251 >> 32) as u32;
																		}
																		t245 = regs4(t248);
																	} else {
																		let t252: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																		let t253: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																		let t254 = cat_w(lo(t252), lo(t253));
																		let t255 = splat64(x0b as usize as u64) + t254;
																		let t256 = cat_w(lo(t255), hi(t255));
																		t245 = i1191676f798a88c6(l, lid0, t243, t256, x19);
																	}
																	let t257 = ix_on(t243, t0);
																	let t258 = ld_u64(x0b.wrapping_add(216u64 as usize) as *const u8, t257, 296);
																	let t259 = eq64(t245, t258);
																	t244 = bsl_r(t243, t259, t244);
																}
																let t260 = t219 & t244;
																if any(&t260) {
																	let t261: R<2>;
																	let t262 = bits(&t260);
																	if t262.count_ones() <= 2 {
																		let t263 = words4(x4);
																		let t264 = words2(x14);
																		let mut t265 = [0u32; 8];
																		let mut t266 = t262;
																		while t266 != 0 {
																			let j = t266.trailing_zeros() as usize;
																			t266 &= t266 - 1;
																			let t267 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t263[8 + j] as u64) << 32 | t263[j] as u64) as usize as *const u8, t264[j], 34u32);
																			t265[j] = vgetq_lane_u32::<0>(t267[0]);
																		}
																		t261 = regs2(t265);
																	} else {
																		t261 = i52a52a764aff6ca5(l, lid0, t260, x4, x14, 34u32);
																	}
																	x22 = t261;
																	let t268 = ceq_r(x22, t22);
																	let t269 = t260 & t268;
																	if any(&t269) {
																		let mut t270 = t269;
																		loop {
																			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t270, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																			let t271 = splat(12u32);
																			res = bsl_r(t270, t271, res);
																			live = live & !t270;
																			t270 = t270 & live;
																			if any(&t270) {
																				let t272 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																				t270 = t270 & t272;
																			}
																			if !any(&t270) { break; }
																		}
																	}
																	let t273: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t260[r], live[r]), t140[r])));
																	if any(&t273) {
																		let t274 = ceq_r(x21, t238);
																		let t275 = t273 & t274;
																		if any(&t275) {
																			let t276: R<2>;
																			let t277 = bits(&t275);
																			if t277.count_ones() <= 2 {
																				let t278 = words4(x4);
																				let t279 = words2(x20);
																				let mut t280 = [0u32; 8];
																				let mut t281 = t277;
																				while t281 != 0 {
																					let j = t281.trailing_zeros() as usize;
																					t281 &= t281 - 1;
																					let t282 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t278[8 + j] as u64) << 32 | t278[j] as u64) as usize as *const u8, t279[j], 39u32);
																					t280[j] = vgetq_lane_u32::<0>(t282[0]);
																				}
																				t276 = regs2(t280);
																			} else {
																				t276 = i52a52a764aff6ca5(l, lid0, t275, x4, x20, 39u32);
																			}
																			x23 = t276;
																			let t283 = ceq_r(x23, t22);
																			let t284 = t275 & t283;
																			if any(&t284) {
																				let mut t285 = t284;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t285, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t286 = splat(16u32);
																					res = bsl_r(t285, t286, res);
																					live = live & !t285;
																					t285 = t285 & live;
																					if any(&t285) {
																						let t287 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t285 = t285 & t287;
																					}
																					if !any(&t285) { break; }
																				}
																			}
																			let t288: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t275[r], live[r]), t140[r])));
																			if any(&t288) {
																				let t289 = ix_on(t288, t0);
																				let t290 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t289, 296);
																				let t291 = sx64(x13);
																				let t292 = ix_on(t288, t0);
																				let t293 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t292, 296);
																				let t294: R<4>;
																				let t295 = bits(&t288);
																				if t295.count_ones() <= 2 {
																					let t296 = words2(x23);
																					let mut t297 = [0u32; 16];
																					let mut t298 = t295;
																					while t298 != 0 {
																						let j = t298.trailing_zeros() as usize;
																						t298 &= t298 - 1;
																						let t299 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t296[j]);
																						let t300: u64 = t299 as u64;
																						t297[j] = t300 as u32;
																						t297[8 + j] = (t300 >> 32) as u32;
																					}
																					t294 = regs4(t297);
																				} else {
																					let t301: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																					let t302: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																					let t303 = cat_w(lo(t301), lo(t302));
																					let t304 = splat64(x0b as usize as u64) + t303;
																					let t305 = cat_w(lo(t304), hi(t304));
																					t294 = i1191676f798a88c6(l, lid0, t288, t305, x23);
																				}
																				let t306 = cat_w(lo(x2), Z2);
																				let t307 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t288, x1b, x1i, 1u32, t290, t306, t291, t307, t293, t294);
																				let t308: R<2>;
																				let t309 = bits(&t288);
																				if t309.count_ones() <= 2 {
																					let t310 = words4(x4);
																					let t311 = words2(x20);
																					let mut t312 = [0u32; 8];
																					let mut t313 = t309;
																					while t313 != 0 {
																						let j = t313.trailing_zeros() as usize;
																						t313 &= t313 - 1;
																						let t314 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t310[8 + j] as u64) << 32 | t310[j] as u64) as usize as *const u8, t311[j], 30u32);
																						t312[j] = vgetq_lane_u32::<0>(t314[0]);
																					}
																					t308 = regs2(t312);
																				} else {
																					t308 = i52a52a764aff6ca5(l, lid0, t288, x4, x20, 30u32);
																				}
																				x24 = t308;
																				let t315 = cne_r(x24, t22);
																				let t316 = t288 & t315;
																				if any(&t316) {
																					let mut t317 = t316;
																					loop {
																						x25 = iad0c1212c4c18ed2(l, lid0, t317, x0b, x0i, x1b, x1i, x2, x13, x24, &mut (*x3));
																						let t318 = cne_r(x25, t22);
																						let t319 = t317 & t318;
																						{
																							res = bsl_r(t319, x25, res);
																							live = live & !t319;
																						}
																						t317 = t317 & live;
																						if any(&t317) {
																							let t320 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																							t317 = t317 & t320;
																						}
																						if !any(&t317) { break; }
																					}
																				}
																			}
																		}
																		let t321 = t273 & !t274;
																		if any(&t321) {
																			let t322: R<2>;
																			let t323 = bits(&t321);
																			if t323.count_ones() <= 2 {
																				let t324 = words4(x4);
																				let t325 = words2(x20);
																				let mut t326 = [0u32; 8];
																				let mut t327 = t323;
																				while t327 != 0 {
																					let j = t327.trailing_zeros() as usize;
																					t327 &= t327 - 1;
																					let t328 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t324[8 + j] as u64) << 32 | t324[j] as u64) as usize as *const u8, t325[j], 35u32);
																					t326[j] = vgetq_lane_u32::<0>(t328[0]);
																				}
																				t322 = regs2(t326);
																			} else {
																				t322 = i52a52a764aff6ca5(l, lid0, t321, x4, x20, 35u32);
																			}
																			x26 = t322;
																			let t329 = ceq_r(x26, t22);
																			let t330 = t321 & t329;
																			if any(&t330) {
																				let mut t331 = t330;
																				loop {
																					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t331, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																					let t332 = splat(17u32);
																					res = bsl_r(t331, t332, res);
																					live = live & !t331;
																					t331 = t331 & live;
																					if any(&t331) {
																						let t333 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																						t331 = t331 & t333;
																					}
																					if !any(&t331) { break; }
																				}
																			}
																			let t334: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t321[r], live[r]), t140[r])));
																			if any(&t334) {
																				let t335 = ix_on(t334, t0);
																				let t336 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t335, 296);
																				let t337 = sx64(x13);
																				let t338 = ix_on(t334, t0);
																				let t339 = ld_u64(x0b.wrapping_add(208u64 as usize) as *const u8, t338, 296);
																				let t340: R<4>;
																				let t341 = bits(&t334);
																				if t341.count_ones() <= 2 {
																					let t342 = words2(x26);
																					let mut t343 = [0u32; 16];
																					let mut t344 = t341;
																					while t344 != 0 {
																						let j = t344.trailing_zeros() as usize;
																						t344 &= t344 - 1;
																						let t345 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t342[j]);
																						let t346: u64 = t345 as u64;
																						t343[j] = t346 as u32;
																						t343[8 + j] = (t346 >> 32) as u32;
																					}
																					t340 = regs4(t343);
																				} else {
																					let t347: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																					let t348: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																					let t349 = cat_w(lo(t347), lo(t348));
																					let t350 = splat64(x0b as usize as u64) + t349;
																					let t351 = cat_w(lo(t350), hi(t350));
																					t340 = i1191676f798a88c6(l, lid0, t334, t351, x26);
																				}
																				let t352 = cat_w(lo(x2), Z2);
																				let t353 = splat64(((-1i32) as i64) as u64);
																				i72022d2461ad8206(l, lid0, t334, x1b, x1i, 1u32, t336, t352, t337, t353, t339, t340);
																				x27 = 0u32;
																				let mut t354 = t334;
																				loop {
																					let t355 = splat(if x27 < 2u32 { u32::MAX } else { 0 });
																					t354 = t354 & t355;
																					if !any(&t354) { break; }
																					let t356: u32;
																					if ((x27) == (0u32)) {
																						t356 = 34u32;
																					} else {
																						t356 = 36u32;
																					}
																					let t357: R<2>;
																					let t358 = bits(&t354);
																					if t358.count_ones() <= 2 {
																						let t359 = words4(x4);
																						let t360 = words2(x20);
																						let mut t361 = [0u32; 8];
																						let mut t362 = t358;
																						while t362 != 0 {
																							let j = t362.trailing_zeros() as usize;
																							t362 &= t362 - 1;
																							let t363 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t359[8 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8, t360[j], t356);
																							t361[j] = vgetq_lane_u32::<0>(t363[0]);
																						}
																						t357 = regs2(t361);
																					} else {
																						t357 = i52a52a764aff6ca5(l, lid0, t354, x4, x20, t356);
																					}
																					x28 = t357;
																					let t364 = ceq_r(x28, t22);
																					let t365 = t354 & t364;
																					if any(&t365) {
																						let mut t366 = t365;
																						loop {
																							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t366, x20, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																							let t367 = splat(18u32);
																							res = bsl_r(t366, t367, res);
																							live = live & !t366;
																							t366 = t366 & live;
																							if any(&t366) {
																								let t368 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t366 = t366 & t368;
																							}
																							if !any(&t366) { break; }
																						}
																					}
																					let t369 = t354 & live;
																					if any(&t369) {
																						let t370 = ix_on(t369, t0);
																						let t371 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t370, 296);
																						let t372 = sx64(x13);
																						let t373 = cat_w(lo(x2), Z2);
																						let t374 = splat64(((-1i32) as i64) as u64);
																						let t375 = splat64((x27 as i64) as u64);
																						let t376 = cat_w(lo(x28), Z2);
																						i72022d2461ad8206(l, lid0, t369, x1b, x1i, 2u32, t371, t373, t372, t374, t375, t376);
																						let mut t377 = t369;
																						loop {
																							x29 = i438c6b78c41a7826(l, lid0, t377, x0b, x0i, x1b, x1i, x28, &mut (*x3));
																							let t378 = cne_r(x29, t22);
																							let t379 = t377 & t378;
																							{
																								res = bsl_r(t379, x29, res);
																								live = live & !t379;
																							}
																							t377 = t377 & live;
																							if any(&t377) {
																								let t380 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																								t377 = t377 & t380;
																							}
																							if !any(&t377) { break; }
																						}
																					}
																					let t381 = t354 & live;
																					let t382 = x27;
																					x27 = x27.wrapping_add(1u32);
																					t354 = t354 & live;
																				}
																			}
																		}
																		let t383: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t273[r], live[r]), t140[r])));
																		if any(&t383) {
																			let t384 = ix_on(t383, t0);
																			let t385 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t384, 296);
																			let t386 = sx64(x13);
																			let t387 = cat_w(lo(x2), Z2);
																			let t388 = splat64(((-1i32) as i64) as u64);
																			let t389 = splat64(((-1i32) as i64) as u64);
																			let t390 = cat_w(lo(x22), Z2);
																			i72022d2461ad8206(l, lid0, t383, x1b, x1i, 2u32, t385, t387, t386, t388, t389, t390);
																			let mut t391 = t383;
																			loop {
																				x30 = i438c6b78c41a7826(l, lid0, t391, x0b, x0i, x1b, x1i, x22, &mut (*x3));
																				let t392 = cne_r(x30, t22);
																				let t393 = t391 & t392;
																				{
																					res = bsl_r(t393, x30, res);
																					live = live & !t393;
																				}
																				t391 = t391 & live;
																				if any(&t391) {
																					let t394 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t391 = t391 & t394;
																				}
																				if !any(&t391) { break; }
																			}
																			let t395: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t383[r], live[r]), t140[r])));
																			if any(&t395) {
																				let t396 = x13;
																				x13 = x13 - t395;
																				t140 = t140 | t395;
																			}
																		}
																	}
																}
																let t397: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t219[r], live[r]), t140[r])));
																if any(&t397) {
																	let t398 = ix_on(t397, t0);
																	let t399 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t398, 296);
																	let t400 = sx64(x13);
																	let t401 = ix_on(t397, t0);
																	let t402 = ld_u64(x0b.wrapping_add(200u64 as usize) as *const u8, t401, 296);
																	let t403: R<4>;
																	let t404 = bits(&t397);
																	if t404.count_ones() <= 2 {
																		let t405 = words2(x19);
																		let mut t406 = [0u32; 16];
																		let mut t407 = t404;
																		while t407 != 0 {
																			let j = t407.trailing_zeros() as usize;
																			t407 &= t407 - 1;
																			let t408 = i64bc8b8e42ae5ebb(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(296)), t405[j]);
																			let t409: u64 = t408 as u64;
																			t406[j] = t409 as u32;
																			t406[8 + j] = (t409 >> 32) as u32;
																		}
																		t403 = regs4(t406);
																	} else {
																		let t410: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(296))));
																		let t411: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(296))));
																		let t412 = cat_w(lo(t410), lo(t411));
																		let t413 = splat64(x0b as usize as u64) + t412;
																		let t414 = cat_w(lo(t413), hi(t413));
																		t403 = i1191676f798a88c6(l, lid0, t397, t414, x19);
																	}
																	let t415 = cat_w(lo(x2), Z2);
																	let t416 = splat64(((-1i32) as i64) as u64);
																	i72022d2461ad8206(l, lid0, t397, x1b, x1i, 1u32, t399, t415, t400, t416, t402, t403);
																	x31 = 0u32;
																	let mut t417 = t397;
																	loop {
																		let t418 = splat(if x31 < 2u32 { u32::MAX } else { 0 });
																		t417 = t417 & t418;
																		if !any(&t417) { break; }
																		let t419: u32;
																		if ((x31) == (0u32)) {
																			t419 = 34u32;
																		} else {
																			t419 = 36u32;
																		}
																		let t420: R<2>;
																		let t421 = bits(&t417);
																		if t421.count_ones() <= 2 {
																			let t422 = words4(x4);
																			let t423 = words2(x14);
																			let mut t424 = [0u32; 8];
																			let mut t425 = t421;
																			while t425 != 0 {
																				let j = t425.trailing_zeros() as usize;
																				t425 &= t425 - 1;
																				let t426 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), ((t422[8 + j] as u64) << 32 | t422[j] as u64) as usize as *const u8, t423[j], t419);
																				t424[j] = vgetq_lane_u32::<0>(t426[0]);
																			}
																			t420 = regs2(t424);
																		} else {
																			t420 = i52a52a764aff6ca5(l, lid0, t417, x4, x14, t419);
																		}
																		x32 = t420;
																		let t427 = ceq_r(x32, t22);
																		let t428 = t417 & t427;
																		if any(&t428) {
																			let mut t429 = t428;
																			loop {
																				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t429, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																				let t430 = splat(12u32);
																				res = bsl_r(t429, t430, res);
																				live = live & !t429;
																				t429 = t429 & live;
																				if any(&t429) {
																					let t431 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t429 = t429 & t431;
																				}
																				if !any(&t429) { break; }
																			}
																		}
																		let t432 = t417 & live;
																		if any(&t432) {
																			let t433 = ix_on(t432, t0);
																			let t434 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t433, 296);
																			let t435 = sx64(x13);
																			let t436 = cat_w(lo(x2), Z2);
																			let t437 = splat64(((-1i32) as i64) as u64);
																			let t438 = splat64((x31 as i64) as u64);
																			let t439 = cat_w(lo(x32), Z2);
																			i72022d2461ad8206(l, lid0, t432, x1b, x1i, 2u32, t434, t436, t435, t437, t438, t439);
																			let mut t440 = t432;
																			loop {
																				x33 = i438c6b78c41a7826(l, lid0, t440, x0b, x0i, x1b, x1i, x32, &mut (*x3));
																				let t441 = cne_r(x33, t22);
																				let t442 = t440 & t441;
																				{
																					res = bsl_r(t442, x33, res);
																					live = live & !t442;
																				}
																				t440 = t440 & live;
																				if any(&t440) {
																					let t443 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																					t440 = t440 & t443;
																				}
																				if !any(&t440) { break; }
																			}
																		}
																		let t444 = t417 & live;
																		let t445 = x31;
																		x31 = x31.wrapping_add(1u32);
																		t417 = t417 & live;
																	}
																}
															}
														}
														let t446 = t203 & !t205;
														if any(&t446) {
															let mut t447 = t446;
															loop {
																(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t447, x14, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
																let t448 = splat(13u32);
																res = bsl_r(t447, t448, res);
																live = live & !t447;
																t447 = t447 & live;
																if any(&t447) {
																	let t449 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																	t447 = t447 & t449;
																}
																if !any(&t447) { break; }
															}
														}
													}
												}
												let t450: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t150[r], live[r]), t140[r])));
												if any(&t450) {
													let t451 = x13;
													x13 = x13 - t450;
												}
											}
											let t452 = t138 & live;
											let t453: R<2>;
											let t454 = bits(&t452);
											if t454.count_ones() <= 2 {
												let t455 = words4(x4);
												let t456 = words2(x12);
												let t457 = words2(x14);
												let mut t458 = [0u32; 8];
												let mut t459 = t454;
												while t459 != 0 {
													let j = t459.trailing_zeros() as usize;
													t459 &= t459 - 1;
													let t460 = ibde5ee060acccb09(l, lid0, splat(u32::MAX), ((t455[8 + j] as u64) << 32 | t455[j] as u64) as usize as *const u8, t456[j], t457[j]);
													t458[j] = vgetq_lane_u32::<0>(t460[0]);
												}
												t453 = regs2(t458);
											} else {
												t453 = i2ee9ccd76df894b7(l, lid0, t452, x4, x12, x14);
											}
											x14 = bsl_r(t452, t453, x14);
											t138 = t138 & live;
										}
										if any(&live) {
											res = bsl_r(live, t22, res);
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

/// `consolidate_seal_items_n`.
#[inline]
pub(super) unsafe fn i45687c8a530cd5f2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_alive`.
pub(super) unsafe fn i456c95713523fd2f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t2[r])));
	let t4 = live & t3;
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 200);
		x2 = x1 - t7;
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 200);
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t9);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0a4d444644e35857(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = regs2(t14);
		} else {
			t10 = ic2cfa652d24348c0(l, lid0, live, t9, x2);
		}
		let t17 = live & t10;
		let mut t18: R<2> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 200);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words4(t20);
				let t24 = words2(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifb57c48b9450edad(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = regs2(t25);
			} else {
				t21 = i3cb15ad2945a3dbc(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(t21[r]), vreinterpretq_s32_u32(t28[r]))));
			t18 = bsl_r(t17, t29, t18);
		}
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `po_drawn`.
pub(super) unsafe fn i45a3b1fa6d0b1a77(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u64, x3: R<2>) {
	let mut x5: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let [mut x4, mut x6] = [Z4; 2];
	let mut live = k;
	if !any(&live) { return; }
	ie8d03947708eac90(l, lid0, live, x0, x1);
	let t0: R<2> = lo(x3);
	let t1 = cat_w(t0, Z2) * splat64(11400714819323198485u64);
	x4 = splat64(x2) ^ t1;
	x5 = 63u32;
	loop {
		if !(x5 >= 1u32) { break; }
		x4 = x4 + splat64(11400714819323198485u64);
		x6 = x4;
		let t2 = shr64(x6, 30u64 as u32);
		let t3 = x6 ^ t2;
		x6 = t3 * splat64(13787848793156543929u64);
		let t4 = shr64(x6, 27u64 as u32);
		let t5 = x6 ^ t4;
		x6 = t5 * splat64(10723151780598845931u64);
		let t6 = shr64(x6, 31u64 as u32);
		x6 = x6 ^ t6;
		let t7: u64 = x5.wrapping_add(1u32) as u64;
		let t8 = splat(t7 as u32);
		let t9 = splat((t7 >> 32) as u32);
		let (mut t10xl, mut t10xh, mut t10yl, mut t10yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
		vst1q_u32(t10xl.as_mut_ptr().add(0), x6[0]); vst1q_u32(t10xh.as_mut_ptr().add(0), x6[2]); vst1q_u32(t10yl.as_mut_ptr().add(0), t8[0]); vst1q_u32(t10yh.as_mut_ptr().add(0), t9[0]);
		vst1q_u32(t10xl.as_mut_ptr().add(4), x6[1]); vst1q_u32(t10xh.as_mut_ptr().add(4), x6[3]); vst1q_u32(t10yl.as_mut_ptr().add(4), t8[1]); vst1q_u32(t10yh.as_mut_ptr().add(4), t9[1]);
		for j in 0..8 { let q = (((t10xh[j] as u64) << 32 | t10xl[j] as u64) as u64).checked_rem(((t10yh[j] as u64) << 32 | t10yl[j] as u64) as u64).unwrap_or(0) as u64; t10xl[j] = q as u32; t10xh[j] = (q >> 32) as u32; }
		let t11: R<2> = R([vld1q_u32(t10xl.as_ptr().add(0)), vld1q_u32(t10xl.as_ptr().add(4))]);
		let t12: R<2> = R([vld1q_u32(t10xh.as_ptr().add(0)), vld1q_u32(t10xh.as_ptr().add(4))]);
		let t13 = cat_w(t11, t12);
		x7 = lo(t13);
		let t14 = splat(24u32);
		let t15 = x1 + t14;
		let t16 = splat(x5);
		let t17 = t15 + t16;
		let t18 = ix_on(live, t17);
		x8 = ld_u8(x0 as *const u8, t18, 1);
		let t19 = x1 + t14;
		let t20 = t19 + x7;
		let t21 = ix_on(live, t20);
		let t22 = ld_u8(x0 as *const u8, t21, 1);
		let t23 = x1 + t14;
		let t24 = splat(x5);
		let t25 = t23 + t24;
		let t26 = words2(t25);
		stj_u8(live, t22, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
		let t27 = x1 + t14;
		let t28 = t27 + x7;
		let t29 = words2(t28);
		stj_u8(live, x8, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
		let t30 = x5;
		x5 = x5.wrapping_sub(1u32);
	}
}

/// `ukl_ctz64`.
#[inline]
pub(super) unsafe fn i45d40a537f1db57c(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u64)) {
		t0 = 64u32;
	} else {
		t0 = 63u32.wrapping_sub((((x0 & 0u64.wrapping_sub(x0)) as u64).leading_zeros() as u64) as u32);
	}
	res = t0;
	return res;
}

/// `consolidate_encplan_items_n`.
pub(super) unsafe fn i45e4d7c979133a5b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i7f6576c8cc8f6078(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = 1u32;
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `delta_runs_shape_like`.
pub(super) unsafe fn i45fa684c90fd0cc6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `rr_first`.
#[inline]
pub(super) unsafe fn i4619b8d23e73c712(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 37], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (*x0)[1];
	res = ic90443ee0a076db9(l, lid0, live, t0, &mut (*((*x0)[5..].as_mut_ptr() as *mut [R<4>; 32])), x1);
	return res;
}

/// `plan_order_patterns_inner`.
pub(super) unsafe fn i461f2928d583f439(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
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
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: bool = false;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u64 = 0;
	let mut x34: u32 = 0;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		x15 = (x11.wrapping_add(480usize) as *const u32).read_unaligned();
		x16 = 0u32;
		loop {
			if !(x16 < x15) { break; }
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t11 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		let t12 = i50e3769ee299054c(l, lid0, live, x11, (x11.wrapping_add(448usize) as *const u32).read_unaligned());
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(t12);
		x17 = (x11.wrapping_add(496usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x18 < x19) { break; }
			't14: {
				if (((x12.wrapping_add(((((336u32).wrapping_add((1704u32).wrapping_mul(x18))).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					break 't14;
				}
				x20 = (x11.wrapping_add(((x11.wrapping_add(((x11.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x20) > (x17)) {
					x17 = x20;
				}
			}
			let t15 = x18;
			x18 = x18.wrapping_add(1u32);
		}
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
		x21 = 336u32.wrapping_add(1704u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned())).wrapping_add(4u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned()));
		x22 = 0u32;
		x23 = 0u32;
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		't16: loop {
			if !(x23 < x24) { break; }
			't17: {
				x25 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
				x26 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(3u32))) as u64) as usize) as *const u32).read_unaligned();
				x27 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				let t18: u32;
				if ((x26) != (4294967295u32)) {
					t18 = x26;
				} else {
					t18 = x27;
				}
				x28 = t18;
				let mut t19: bool = x25 == 0u32;
				if !t19 {
					t19 = x28 == 4294967295u32;
				}
				if t19 {
					break 't17;
				}
				x29 = 0i32 != 0;
				x30 = 0u32;
				't20: loop {
					let mut t21: bool = x30 < x15;
					if t21 {
						t21 = !x29;
					}
					if !t21 { break; }
					't22: {
						if (((x11.wrapping_add((((x14).wrapping_add((8u32).wrapping_mul(x30))) as u64) as usize) as *const u32).read_unaligned()) != (x25)) {
							break 't22;
						}
						x31 = (x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x30)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32);
						x32 = 0u32;
						x33 = 0u64;
						x34 = 0u32;
						loop {
							if !(x34 < 16u32) { break; }
							if (((((x31).wrapping_shr((x34) as u32)) & (1u32))) != (0u32)) {
								x33 = x33 | (x34 as u64).wrapping_shl((4u32.wrapping_mul(x32) as u64) as u32);
								let t23 = x32;
								x32 = x32.wrapping_add(1u32);
							}
							let t24 = x34;
							x34 = x34.wrapping_add(1u32);
						}
						let t25 = ie2bdbb0afea8115c(l, lid0, live, arg0, x28, x33, x32);
						x29 = !t25;
					}
					let t26 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				if x29 {
					(x12.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(x25);
					let t27 = x22;
					x22 = x22.wrapping_add(1u32);
				}
			}
			let t28 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x12.wrapping_add(324usize) as *mut u32).write_unaligned(x22);
	}
}

/// `wv_run_key`.
pub(super) unsafe fn i46519e16805ecbb3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	x4 = ife986f66a3317ca9(l, lid0, live, t2, x1);
	x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
	x6 = 0u32;
	let mut t3 = live;
	loop {
		let t4 = ix_on(t3, t0);
		let t5 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t4, 120);
		let t6: R<2>;
		let t7 = bits(&t3);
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
			t6 = icbe997ebadc373c4(l, lid0, t3, t5, x1);
		}
		let t13 = splat(x6);
		let t14 = clt_r(t13, t6);
		let t15 = t14 & x5;
		t3 = t3 & t15;
		if !any(&t3) { break; }
		let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((x6 & 31) as i32)))));
		let t17 = splat(1u32);
		let t18 = t16 & t17;
		let t19 = Z2;
		let t20 = cne_r(t18, t19);
		let t21 = t3 & t20;
		if any(&t21) {
			let t22: R<4>;
			let t23 = bits(&t21);
			if t23.count_ones() <= 2 {
				let t24 = words4(x2);
				let t25 = words2(x3);
				let mut t26 = [0u32; 16];
				let mut t27 = t23;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t24[8 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], x6);
					let t29: u64 = t28 as u64;
					t26[j] = t29 as u32;
					t26[8 + j] = (t29 >> 32) as u32;
				}
				t22 = regs4(t26);
			} else {
				let t30 = splat(x6);
				t22 = i1c5ec8f209decd30(l, lid0, t21, x2, x3, t30);
			}
			let t31: R<2>;
			let t32 = bits(&t21);
			if t32.count_ones() <= 2 {
				let t33 = words2(x1);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i810d499c41928af9(l, lid0, splat(u32::MAX), t33[j], x6);
					t34[j] = t36;
				}
				t31 = regs2(t34);
			} else {
				let t37 = splat(x6);
				t31 = ia1359a0fdae0f49b(l, lid0, t21, x1, t37);
			}
			let t38 = i2b68f9dc0741a3a9(l, lid0, t21, x0b, x0i, t31);
			let t39 = eq64(t22, t38);
			x5 = bsl_r(t21, t39, x5);
		}
		let t40 = t3 & live;
		let t41 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

