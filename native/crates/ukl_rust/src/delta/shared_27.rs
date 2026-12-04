//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xbound`.
pub(super) unsafe fn ia03c1cf6f4a31e2c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x10: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z2; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 88);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 88);
	x3 = i781c451ddbdf025e(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x2, t8);
	let t10 = live & t9;
	{
		let t11 = Z2;
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13 = ceq_r(x3, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 88);
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(t16);
				let t20 = words2(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t24 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = regs2(t21);
			} else {
				t17 = iefb6063232ccadc4(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25 = cne_r(x4, t8);
			let t26 = t14 & t25;
			if any(&t26) {
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t33 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = regs2(t30);
				} else {
					t27 = id2bda353cec2ecde(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<2>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = words2(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t40 = i630fa43a8988e92a(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = regs2(t37);
				} else {
					t34 = id2acff592ca82b37(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41 = clt_r(x5, x6);
				let mut t42 = Z2;
				let t43 = t26 & t41;
				let t44 = t26 & !t41;
				{
					let t45 = x6 - x5;
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = Z2;
					t42 = bsl_r(t44, t46, t42);
				}
				res = bsl_r(t26, t42, res);
				live = live & !t26;
			}
			let t47 = t14 & live;
			if any(&t47) {
				let t48: R<2>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
						let t53 = i42e73497ad22bcfd(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = regs2(t50);
				} else {
					t48 = i794d36bde36f8a6e(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54 = !t48;
				let t55 = t47 & t54;
				{
					let t56 = Z2;
					res = bsl_r(t55, t56, res);
					live = live & !t55;
				}
			}
		}
		let t57 = live & !t13;
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 88);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 88);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 88);
			let t64: R<2>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = words4(t61);
				let t67 = words2(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = regs2(t68);
			} else {
				t64 = i3440cf059c1b5924(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<2> = lo(t64);
			let t72 = t59 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t57);
			let t74: R<2>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = words2(x2);
				let t77 = words2(x3);
				let t78 = words2(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i3603d14c3a3e6d86(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = regs2(t79);
			} else {
				t74 = i8e04424586032415(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 88);
			let t84: R<2>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = words4(t83);
				let t87 = words2(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t91 = i2a5caffcd67de917(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = regs2(t88);
			} else {
				t84 = ie2683c70c839e9cc(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92 = cne_r(x8, t8);
			let mut t93 = Z2;
			let t94 = t57 & t92;
			let t95 = t57 & !t92;
			if any(&t94) {
				let t96 = ieb270f7b3abe231a(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = bsl_r(t94, t96, t93);
			}
			{
				let t97 = Z2;
				t93 = bsl_r(t95, t97, t93);
			}
			x9 = t93;
			let t98 = ceq_r(x7, t8);
			let t99 = t57 & t98;
			{
				res = bsl_r(t99, x9, res);
				live = live & !t99;
			}
			let t100 = t57 & live;
			if any(&t100) {
				let t101 = splat(4u32);
				let t102 = ceq_r(x3, t101);
				let t103 = t100 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 88);
					let t107: R<2>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = regs2(t111);
					} else {
						t107 = iac98e9ce7091c25a(l, lid0, t103, t106, x2, 2u32);
					}
					let t114 = ceq_r(t107, t8);
					t104 = bsl_r(t103, t114, t104);
				}
				let t115 = t100 & t104;
				{
					let t116 = Z2;
					res = bsl_r(t115, t116, res);
					live = live & !t115;
				}
				let t117 = t100 & live;
				if any(&t117) {
					let t118 = i8d94b864fbcaa5d7(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = bits(&t117);
					if t119.count_ones() <= 2 {
						let t120 = words2(x2);
						let t121 = words2(x8);
						let mut t122 = t119;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123: *const u8 = ((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							i7bd63c3f12c00107(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t123, t120[j], t121[j]);
						}
					} else {
						let t124 = iota(0u32);
						let t125: R<2> = R(core::array::from_fn(|r| vmulq_u32(t124[r], vdupq_n_u32(200))));
						let t126: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t124[r], vdupq_n_u32(200))));
						let t127 = cat_w(lo(t125), lo(t126));
						let t128 = splat64((t118.as_ptr() as *const u8) as usize as u64) + t127;
						let t129 = cat_w(lo(t128), hi(t128));
						i6b5c6028d9e8cefb(l, lid0, t117, x0b, x0i, t129, x2, x8);
					}
					let t130 = i6fdd70734ccc6380(l, lid0, t117, t118.as_ptr() as *const u8, 0u32);
					let t131 = t130 + x9;
					res = bsl_r(t117, t131, res);
					live = live & !t117;
				}
			}
		}
		if any(&live) {
			let t132 = ix_on(live, t0);
			let t133 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t132, 88);
			let t134: R<2>;
			let t135 = bits(&live);
			if t135.count_ones() <= 2 {
				let t136 = words4(t133);
				let t137 = words2(x2);
				let mut t138 = [0u32; 8];
				let mut t139 = t135;
				while t139 != 0 {
					let j = t139.trailing_zeros() as usize;
					t139 &= t139 - 1;
					let t140 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t136[8 + j] as u64) << 32 | t136[j] as u64) as usize as *const u8, t137[j], 2u32);
					t138[j] = t140;
				}
				t134 = regs2(t138);
			} else {
				t134 = iac98e9ce7091c25a(l, lid0, live, t133, x2, 2u32);
			}
			x11 = t134;
			let t141 = ix_on(live, t0);
			let t142 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t141, 88);
			let t143: R<2>;
			let t144 = bits(&live);
			if t144.count_ones() <= 2 {
				let t145 = words4(t142);
				let t146 = words2(x2);
				let mut t147 = [0u32; 8];
				let mut t148 = t144;
				while t148 != 0 {
					let j = t148.trailing_zeros() as usize;
					t148 &= t148 - 1;
					let t149 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], 3u32);
					t147[j] = t149;
				}
				t143 = regs2(t147);
			} else {
				t143 = iac98e9ce7091c25a(l, lid0, live, t142, x2, 3u32);
			}
			x12 = t143;
			let t150 = ix_on(live, t0);
			let t151 = ld_u64(x0b as *const u8, t150, 88);
			let t152: R<2>;
			let t153 = bits(&live);
			if t153.count_ones() <= 2 {
				let t154 = words4(t151);
				let t155 = words2(x11);
				let mut t156 = [0u32; 8];
				let mut t157 = t153;
				while t157 != 0 {
					let j = t157.trailing_zeros() as usize;
					t157 &= t157 - 1;
					let t158 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t154[8 + j] as u64) << 32 | t154[j] as u64) as usize as *const u8, t155[j]);
					t156[j] = vgetq_lane_u32::<0>(t158[0]);
				}
				t152 = regs2(t156);
			} else {
				t152 = icc4964c5f18c2c5d(l, lid0, live, t151, x11);
			}
			x13 = t152;
			let t159 = ix_on(live, t0);
			let t160 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t159, 88);
			let t161: R<2>;
			let t162 = bits(&live);
			if t162.count_ones() <= 2 {
				let t163 = words4(t160);
				let t164 = words2(x1);
				let mut t165 = [0u32; 8];
				let mut t166 = t162;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as usize as *const u8, t164[j]);
					t165[j] = if t167 { u32::MAX } else { 0 };
				}
				t161 = regs2(t165);
			} else {
				t161 = i263e13c2604cb973(l, lid0, live, t160, x1);
			}
			let mut t168 = Z2;
			let t169 = live & t161;
			let t170 = live & !t161;
			{
				let t171 = splat((-1i32) as u32);
				t168 = bsl_r(t169, t171, t168);
			}
			{
				let t172 = splat(1i32 as u32);
				t168 = bsl_r(t170, t172, t168);
			}
			x14 = t168;
			let t173: R<2>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let mut t175 = [0u32; 8];
				let mut t176 = t174;
				while t176 != 0 {
					let j = t176.trailing_zeros() as usize;
					t176 &= t176 - 1;
					let t177 = ife18e799b38e75b0(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
					t175[j] = vgetq_lane_u32::<0>(t177[0]);
				}
				t173 = regs2(t175);
			} else {
				t173 = i48b4841372ac79e4(l, lid0, live, x0b, x0i);
			}
			x15 = t173;
			let t178: R<2>;
			let t179 = bits(&live);
			if t179.count_ones() <= 2 {
				let t180 = words2(x14);
				let t181 = words2(x15);
				let mut t182 = [0u32; 8];
				let mut t183 = t179;
				while t183 != 0 {
					let j = t183.trailing_zeros() as usize;
					t183 &= t183 - 1;
					let t184: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t185 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t184, t180[j] as i32, t181[j] != 0);
					t182[j] = if t185 { u32::MAX } else { 0 };
				}
				t178 = regs2(t182);
			} else {
				t178 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t178;
			let t186: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[r])))));
			let t187: R<2>;
			let t188 = bits(&live);
			if t188.count_ones() <= 2 {
				let t189 = words2(t186);
				let t190 = words2(x15);
				let mut t191 = [0u32; 8];
				let mut t192 = t188;
				while t192 != 0 {
					let j = t192.trailing_zeros() as usize;
					t192 &= t192 - 1;
					let t193: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t194 = i3bf1a4d00f9b7fff(l, lid0, splat(u32::MAX), t193, t189[j] as i32, t190[j] != 0);
					t191[j] = if t194 { u32::MAX } else { 0 };
				}
				t187 = regs2(t191);
			} else {
				t187 = icf08129370bd50b9(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t186, x15);
			}
			x17 = t187;
			let t195 = ceq_r(x12, t8);
			let t196 = live & t195;
			if any(&t196) {
				let t197 = ceq_r(x11, t8);
				let t198 = !x17;
				let t199 = t197 | t198;
				let t200 = t196 & t199;
				{
					let t201 = Z2;
					res = bsl_r(t200, t201, res);
					live = live & !t200;
				}
				let t202 = t196 & live;
				if any(&t202) {
					let t203 = ix_on(t202, t0);
					let t204 = ld_u64(x0b as *const u8, t203, 88);
					let t205 = i861fa077bfc2d100(l, lid0, t202, t204, x11);
					let t206 = i6fdd70734ccc6380(l, lid0, t202, t205.as_ptr() as *const u8, 0u32);
					res = bsl_r(t202, t206, res);
					live = live & !t202;
				}
			}
			if any(&live) {
				let mut t207 = Z2;
				let t208 = live & x16;
				let t209 = live & !x16;
				if any(&t208) {
					let t210 = ix_on(t208, t0);
					let t211 = ld_u64(x0b as *const u8, t210, 88);
					let t212: R<2>;
					let t213 = bits(&t208);
					if t213.count_ones() <= 2 {
						let t214 = words4(t211);
						let t215 = words2(x12);
						let mut t216 = [0u32; 8];
						let mut t217 = t213;
						while t217 != 0 {
							let j = t217.trailing_zeros() as usize;
							t217 &= t217 - 1;
							let t218 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t214[8 + j] as u64) << 32 | t214[j] as u64) as usize as *const u8, t215[j]);
							t216[j] = vgetq_lane_u32::<0>(t218[0]);
						}
						t212 = regs2(t216);
					} else {
						t212 = icc4964c5f18c2c5d(l, lid0, t208, t211, x12);
					}
					let t219 = t212 - x13;
					t207 = bsl_r(t208, t219, t207);
				}
				{
					let t220 = Z2;
					t207 = bsl_r(t209, t220, t207);
				}
				x19 = t207;
				let t221 = ceq_r(x11, t8);
				let t222 = !x17;
				let t223 = t221 | t222;
				let t224 = live & t223;
				{
					res = bsl_r(t224, x19, res);
					live = live & !t224;
				}
				if any(&live) {
					x20 = x12;
					let mut t225 = live;
					loop {
						let t226 = cne_r(x20, t8);
						let t227 = cne_r(x20, x11);
						let t228 = t226 & t227;
						t225 = t225 & t228;
						if !any(&t225) { break; }
						let t229 = ix_on(t225, t0);
						let t230 = ld_u64(x0b as *const u8, t229, 88);
						let t231 = ief9a5e5d927dcf60(l, lid0, t225, t230, x20);
						let t232 = iota(0u32);
						let t233 = ix_on(t225, t232);
						let t234 = ld_u32((t231.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t233, 80);
						x20 = bsl_r(t225, t234, x20);
					}
					let t235 = cne_r(x20, x11);
					let t236 = live & t235;
					{
						let t237 = x19 + x13;
						res = bsl_r(t236, t237, res);
						live = live & !t236;
					}
					if any(&live) {
						x20 = x12;
						let mut t238 = live;
						loop {
							let t239 = cne_r(x20, x11);
							t238 = t238 & t239;
							if !any(&t238) { break; }
							let t240 = ix_on(t238, t0);
							let t241 = ld_u64(x0b as *const u8, t240, 88);
							let t242 = ief9a5e5d927dcf60(l, lid0, t238, t241, x20);
							let t243: R<2>;
							let t244 = bits(&t238);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 8];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247: *const u8 = ((t242.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t248 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t247);
									t245[j] = t248;
								}
								t243 = regs2(t245);
							} else {
								t243 = i3236d08c000a06c2(l, lid0, t238, t242.as_ptr() as *const u8, 0u32);
							}
							let t249 = x19 + t243;
							x19 = bsl_r(t238, t249, x19);
							let t250 = iota(0u32);
							let t251 = ix_on(t238, t250);
							x20 = ld_u32((t242.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t251, 80);
							let t252 = t238 & live;
						}
						res = bsl_r(live, x19, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `own_of`.
pub(super) unsafe fn ia03c8e1ff5d46667(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 80]; 8] {
	let mut x2 = [[0u8; 80]; 8];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 80));
	let t3 = id485d043f084d5f2(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words2(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 80));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words2(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 80));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 48);
	let t11 = ia57580007c500a69(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words2(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 80));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 48);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z2;
	let t20 = cne_r(t18, t19);
	let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t20[r])));
	let t22 = words2(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 80));
	let t23 = words2(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 48); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ia03d76c79544e6d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i491086509b327e99(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[8 + j] = vgetq_lane_u32::<0>(t21[2]);
			}
			t15 = regs4(t19);
		} else {
			let t22 = splat(5u32);
			t15 = iafb2cfadabd7f763(l, lid0, live, t14, x3, t22);
		}
		let t23: R<2> = lo(t15);
		x4 = t7 + t23;
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words4(t25);
			let t29 = words2(x3);
			let mut t30 = [0u32; 16];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[8 + j] = vgetq_lane_u32::<0>(t32[2]);
			}
			t26 = regs4(t30);
		} else {
			let t33 = splat(3u32);
			t26 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t33);
		}
		x5 = lo(t26);
		x6 = x4;
		x7 = x4 + x5;
		let mut t34 = live;
		loop {
			let t35 = clt_r(x6, x7);
			t34 = t34 & t35;
			if !any(&t34) { break; }
			let t36 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vdupq_n_s32(-1))));
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			ieed7a9f8320a919b(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<4>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = words4(t40);
				let t44 = words2(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[8 + j] = vgetq_lane_u32::<0>(t47[2]);
				}
				t41 = regs4(t45);
			} else {
				let t48 = splat(1u32);
				t41 = iafb2cfadabd7f763(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<2> = lo(t41);
			let t50 = clt_r(t49, x2);
			let t51 = t34 & t50;
			{
				let t52 = splat(1u32);
				let t53 = x8 + t52;
				x6 = bsl_r(t51, t53, x6);
			}
			let t54 = t34 & !t50;
			{
				x7 = bsl_r(t54, x8, x7);
			}
		}
		let t55 = x4 + x5;
		let t56 = clt_r(x6, t55);
		let t57 = live & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<4>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = words4(t60);
				let t64 = words2(x6);
				let mut t65 = [0u32; 16];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[8 + j] = vgetq_lane_u32::<0>(t67[2]);
				}
				t61 = regs4(t65);
			} else {
				let t68 = splat(1u32);
				t61 = iafb2cfadabd7f763(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<2> = lo(t61);
			let t70 = ceq_r(t69, x2);
			t58 = bsl_r(t57, t70, t58);
		}
		res = bsl_r(live, t58, res);
		live = live & !live;
	}
	res
}

/// `clif_f16_number`.
pub(super) unsafe fn ia0457a273a0244b2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0 = iaeda6d3dce6dac8f(l, lid0, live, x0, x1, 0u32, x2.wrapping_shr(10u32 as u32));
	let t1 = id24ad362ddeee67f(l, lid0, live, x0, x1, t0, x2 & 1023u32, 1u32);
	x3 = t1 as u32;
	x4 = ie952ef4b7529861b(l, lid0, live, x0, x1, 76u32);
	if ((x3) < (x4)) {
		res = splat(x3);
		return res;
	}
	let t2: R<4>;
	let t3 = bits(&live);
	let mut t4 = [0u32; 16];
	let mut t5 = t3;
	while t5 != 0 {
		let j = t5.trailing_zeros() as usize;
		t5 &= t5 - 1;
		let t6 = i9ffe2023ea0d1fe7(l, lid0, x0, x1, 0u32, x2);
		let t7: u64 = t6;
		t4[j] = t7 as u32;
		t4[8 + j] = (t7 >> 32) as u32;
	}
	t2 = regs4(t4);
	x5 = lo(t2);
	let t8 = ie952ef4b7529861b(l, lid0, live, x0, x1, 80u32);
	let t9 = splat(x4.wrapping_add(x3.wrapping_sub(x4).wrapping_mul(t8)));
	res = t9 + x5;
	return res;
}

/// `sk_rank_put`.
pub(super) unsafe fn ia05117e733b86a7c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) {
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ia759442367c80db3(l, lid0, live, x1);
	let t0 = id3920262b53e903a(l, lid0, live, x3);
	let t1 = i43d0fbee369d1fce(l, lid0, live, x3);
	let t2 = ib0878767ac240d2f(l, lid0, live, t0, t1);
	let t3 = ix_on(live, t2);
	let t4 = x0.wrapping_add(51536usize) as *const u32;
	let mut t5 = Z2;
	let t6 = words2(t3);
	t5 = ldj_u32(|j| t4.add(t6[j] as usize) as *const u8);
	let t7 = splat(x2 as u32);
	let t8 = t5 + t7;
	let t9 = words2(t2);
	stj_u32(live, t8, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t9[j] as usize) as *mut u8);
}

/// `clif_f16_size`.
pub(super) unsafe fn ia061ef9dd1b68524(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	x3 = i6a4a96988d5c3e82(l, lid0, live, x0, &mut (*x1), x2);
	let t0 = splat(1u32);
	let t1 = lo(x3) & t0;
	let t2 = ne64(cat_w(t1, Z2), splat64(0u64));
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		t3 = bsl_r(t4, t0, t3);
	}
	if any(&t5) {
		let t6 = shr64(x3, 1u64 as u32);
		let t7: R<2> = lo(t6);
		let t8: R<2>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = words2(t7);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i510e486e7e244b00(l, lid0, splat(u32::MAX), t10[j], 1u32);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			t8 = i5e81ecd502428075(l, lid0, t5, t7, t0);
		}
		t3 = bsl_r(t5, t8, t3);
	}
	res = t3;
	return res;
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

/// `consolidate_rowsout_items_inner`.
pub(super) unsafe fn ia07c4a799665ad9e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i41020981979d7b81(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i41020981979d7b81(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `member_kills`.
pub(super) unsafe fn ia0c79a085aa7fe20(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<4>, x3: R<2>) -> R<2> {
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
		let t7 = i52ed38ac1854ad4a(l, lid0, t5, x0b, x0i, x1, x3);
		let t8 = splat(0i32 as u32);
		let t9: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t7[r]), vreinterpretq_s32_u32(t8[r]))));
		let t10: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ia03d76c79544e6d7(l, lid0, t6, x0b, x0i, x2, x3);
		let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
		t4 = bsl_r(t6, t12, t4);
	}
	res = tst_r(t4, t4);
	return res;
}

/// `row_blob`.
pub(super) unsafe fn ia0eabec5816a4a46(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: *const u8, x3: R<2>, x4: u32, x5: &mut [R<2>; 3]) -> R<2> {
	let mut x6: [R<4>; 4] = [Z4; 4];
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t0 = splat64(x2 as usize as u64);
		let t1 = splat(x4.wrapping_add(x7));
		let t2 = i1c5ec8f209decd30(l, lid0, live, t0, x3, t1);
		let t3 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
		x6[t3] = bsl_w(live, t2, x6[t3]);
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t5 = splat64(arg0 as usize as u64);
	let t6 = splat(x1);
	res = i73a60a5a8a73ab81(l, lid0, live, t5, t6, &mut x6, &mut (*x5));
	return res;
}

/// `consolidate_place_inner`.
pub(super) unsafe fn ia1103349def0d069(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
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
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i12d517358c70e972(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `cache_commit_commit_inner`.
pub(super) unsafe fn ia1328bdb65c31fe6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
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
		(x11.wrapping_add(328usize) as *mut u64).write_unaligned((arg2 as *const u64).read_unaligned());
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(0u64);
	}
}

/// `st_col`.
#[inline]
pub(super) unsafe fn ia1359a0fdae0f49b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(8u32);
	let t3 = t2 + t1;
	let t4 = t0 * t3;
	res = x0 + t4;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia179677e1ebaf64a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = id5a932b1465afc85(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5: R<2>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = words4(x0);
			let t8 = words4(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i05d8562f3c727123(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = regs2(t9);
		} else {
			t5 = ibf12e0dfc47d0513(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13 = ceq_r(t5, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t16: R<2>;
			let t17 = bits(&t14);
			if t17.count_ones() <= 2 {
				let t18 = words4(x0);
				let t19 = words4(x1);
				let t20 = words2(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = iaeda6d3dce6dac8f(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = regs2(t21);
			} else {
				t16 = i8c4b0bf47ab15e17(l, lid0, t14, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25 = x5 & t24;
			let t26: R<4>;
			let t27 = bits(&t14);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words4(x1);
				let t30 = words2(t16);
				let t31 = words2(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = id24ad362ddeee67f(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = regs4(t32);
			} else {
				t26 = ic65a01c882b55ec6(l, lid0, t14, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37 = t36 - x6;
			let t38 = t37 * t0;
			let t39: R<2> = lo(t38);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47 = t14 & t46;
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = bsl_w(t47, t51, x7);
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = bsl_w(t47, t55, x7);
				let t56 = splat(4294967295u32);
				let t57 = lo(x7) & t56;
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z2) + t58;
				x7 = bsl_w(t47, t59, x7);
				let t60 = x4 + x7;
				let t61: R<2> = lo(t60);
				res = bsl_r(t47, t61, res);
				live = live & !t47;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t12;
			let mut t62 = live;
			loop {
				let t63 = cle_r(x12, x2);
				t62 = t62 & t63;
				if !any(&t62) { break; }
				let t64: R<4>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = words4(x0);
					let t67 = words4(x1);
					let t68 = words2(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = i7403ab9df5a606ff(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t69);
				} else {
					t64 = ib08d0af99551e023(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = bsl_w(t62, t72, x11);
				let t73 = t62 & live;
				let t74 = x12 + t12;
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<2> = lo(x11);
			res = bsl_r(live, t76, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_below`.
pub(super) unsafe fn ia1d39e564367d042(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ia1f97d2d16374ae5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [u8; 80] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 80];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	let t0 = i73e42819266dde6d(l, lid0, live, a0, a1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	x5 = 0u32;
	't1: loop {
		if !true { break; }
		x6 = ((x4.as_mut_ptr() as *const u8).wrapping_add(48usize) as *const u32).read_unaligned().wrapping_sub(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		x7 = i90ec3571dd8c45c9(l, lid0, live, x4.as_mut_ptr() as *const u8);
		let t2 = splat(x6.wrapping_add(x7));
		let t3 = clt_r(x1, t2);
		let t4 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t5 = t3 | t4;
		let t6 = t5 & live;
		if any(&t6) {
			let t7 = splat(x6);
			let t8 = cge_r(x1, t7);
			(*x3) = t8;
			let mut t9 = Z2;
			let t10 = live & (*x3);
			let t11 = live & !(*x3);
			if any(&t10) {
				let t12: R<2>;
				let t13 = bits(&t10);
				if t13.count_ones() <= 2 {
					let mut t14 = [0u32; 8];
					let mut t15 = t13;
					while t15 != 0 {
						let j = t15.trailing_zeros() as usize;
						t15 &= t15 - 1;
						let t16: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t17 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), t16);
						t14[j] = t17;
					}
					t12 = regs2(t14);
				} else {
					let t18: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t19 = i155e2e3d3c310fd2(l, lid0, t10, t18);
					t12 = splat(t19);
				}
				let t20 = t12 + x1;
				let t21 = splat(x6);
				let t22 = t20 - t21;
				let t23: R<4>;
				let t24 = bits(&t10);
				if t24.count_ones() <= 2 {
					let t25 = words2(t22);
					let mut t26 = [0u32; 16];
					let mut t27 = t24;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
						let t29 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), t28, t25[j], 1u32);
						t26[j] = vgetq_lane_u32::<0>(t29[0]);
						t26[8 + j] = vgetq_lane_u32::<0>(t29[2]);
					}
					t23 = regs4(t26);
				} else {
					let t30: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const *const u8).read_unaligned();
					let t31 = splat64(t30 as usize as u64);
					let t32 = splat(1u32);
					t23 = iafb2cfadabd7f763(l, lid0, t10, t31, t22, t32);
				}
				let t33: R<2> = lo(t23);
				t9 = bsl_r(t10, t33, t9);
			}
			{
				let t34 = splat(((x4.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
				let t35 = t34 + x1;
				t9 = bsl_r(t11, t35, t9);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t9, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
			return res;
		}
		let t36 = splat(x6.wrapping_add(x7));
		x1 = x1 - t36;
		let t37 = i73e42819266dde6d(l, lid0, live, a0, ((x4.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		if any(&live) { core::ptr::copy(t37.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
		let t38 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res
}

/// `po_close`.
pub(super) unsafe fn ia2334821b2c44f10(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: &mut R<4>, x3: &mut R<4>, x4: &mut R<4>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x5, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		x5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x6 = 0u32;
		let mut t3 = t0;
		loop {
			let t4 = iota(x1i);
			let t5 = ix_on(t3, t4);
			let t6 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t5, 56);
			let t7 = splat(x6);
			let t8 = clt_r(t7, t6);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = shr64((*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0], (x6 as u64) as u32);
			let t11 = splat(1u32);
			let t12 = lo(t10) & t11;
			let t13 = ne64(cat_w(t12, Z2), splat64(0u64));
			let t14 = t3 & t13;
			if any(&t14) {
				t9 = t9 | t14;
			}
			let t15: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t15) {
				let t16 = splat(x6);
				let t17 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0];
				let t18 = i1f159347d21fb71c(l, lid0, t15, x0, x1b, x1i, t16, t17, &mut x7);
				let t19 = Z2;
				let t20 = ceq_r(x7, t19);
				let t21 = t15 & t20;
				if any(&t21) {
					t9 = t9 | t21;
				}
				let t22: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t15[r], live[r]), t9[r])));
				if any(&t22) {
					let t23 = splat(x6);
					let t24 = i384283cb34d53c4d(l, lid0, t22, x0, x1b, x1i, t23, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
					let t25 = iota(0u32);
					let t26 = ix_on(t22, t25);
					let t27 = ld_u32((t24.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t26, 40);
					let t28 = ceq_r(t27, t19);
					let t29 = t22 & t28;
					{
						let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t29, t30, res);
						live = live & !t29;
					}
					let t31: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t22[r], live[r]), t9[r])));
					if any(&t31) {
						let t32: R<4>;
						let t33 = bits(&t31);
						if t33.count_ones() <= 2 {
							let t34 = words4((*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
							let t35 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let mut t36 = [0u32; 16];
							let mut t37 = t33;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = ((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
								let t39 = i42c3ac24f4c346d6(l, lid0, splat(u32::MAX), t38, (t34[8 + j] as u64) << 32 | t34[j] as u64, (t35[8 + j] as u64) << 32 | t35[j] as u64);
								let t40: u64 = t39;
								t36[j] = t40 as u32;
								t36[8 + j] = (t40 >> 32) as u32;
							}
							t32 = regs4(t36);
						} else {
							t32 = ie2c832c858e9e525(l, lid0, t31, t24.as_ptr() as *const u8, 0u32, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						}
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0] = bsl_w(t31, t32, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<4>; 1]))[0]);
						let t41 = ix_on(t31, t25);
						let t42 = ld_u64((t24.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 40);
						let t43: R<4>;
						let t44 = bits(&t31);
						if t44.count_ones() <= 2 {
							let t45 = words4((*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
							let t46 = words4(t42);
							let mut t47 = [0u32; 16];
							let mut t48 = t44;
							while t48 != 0 {
								let j = t48.trailing_zeros() as usize;
								t48 &= t48 - 1;
								let t49 = i99c9379ce0cd9f77(l, lid0, splat(u32::MAX), (t45[8 + j] as u64) << 32 | t45[j] as u64, (t46[8 + j] as u64) << 32 | t46[j] as u64);
								let t50: u64 = t49;
								t47[j] = t50 as u32;
								t47[8 + j] = (t50 >> 32) as u32;
							}
							t43 = regs4(t47);
						} else {
							t43 = i616d0a8b86b7a04e(l, lid0, t31, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0], t42);
						}
						(*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0] = bsl_w(t31, t43, (*(core::ptr::addr_of_mut!(*x4) as *mut [R<4>; 1]))[0]);
						let t51 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] | splat64(1u64.wrapping_shl((x6 as u64) as u32));
						(*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0] = bsl_w(t31, t51, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<4>; 1]))[0]);
						let t52 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x5 = bsl_r(t31, t52, x5);
					}
				}
			}
			let t53 = t3 & live;
			let t54 = x6;
			x6 = x6.wrapping_add(1u32);
			t3 = t3 & live;
		}
		let t55: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t55) {
			let t56 = !x5;
			let t57 = t55 & t56;
			{
				let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t57, t58, res);
				live = live & !t57;
			}
		}
		let t59 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `ch_loc_src`.
#[inline]
pub(super) unsafe fn ia25fcd562dabfb73(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `own_len`.
pub(super) unsafe fn ia2646bef3643259a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 312);
	let t3 = tst_r(t2, t2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 312);
		let t9 = t8 + splat64(4u64);
		let t10 = lda_u32(t9, t5);
		t4 = bsl_r(t5, t10, t4);
	}
	if any(&t6) {
		let t11 = ix_on(t6, t0);
		let t12 = ld_u64(x0b as *const u8, t11, 312);
		let t13 = ix_on(t6, t0);
		let t14 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 312);
		let t15: R<2>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words4(t12);
			let t18 = words2(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iab27b13fd62717fc(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = if7097fcf22841b78(l, lid0, t6, t12, t14);
		}
		t4 = bsl_r(t6, t15, t4);
	}
	res = t4;
	return res;
}

/// `packed_get`.
pub(super) unsafe fn ia385fc427766afcc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut x6 = Z2;
	let [mut x3, mut x4, mut x5, mut x7] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i22ce7e368ed25e52(l, lid0, live, x0, x2);
	let t0 = addrs_w(x3, live);
	let t1 = x3 + splat64(4u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(4u64 as u64 as usize));
	let t3 = ldj_u32(|j| (t2[j] as *const u8) as *const u8);
	let t4 = Z2;
	let t5 = ceq_r(t3, t4);
	let t6 = t5 & live;
	if any(&t6) {
		res = i8c6329187d1b822f(l, lid0, live, x3, x1);
		return res;
	}
	let t7 = i22ce7e368ed25e52(l, lid0, live, x0, t4);
	x4 = i8c6329187d1b822f(l, lid0, live, t7, x1);
	let t8 = x3 + splat64(8u64);
	let t9: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x5 = ib2eedb7de6deb8a6(l, lid0, live, t8, x1);
	let t10 = x3 + splat64(0u64);
	let t11: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(0u64 as u64 as usize));
	x6 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
	let t12 = ceq_r(x6, t4);
	let t13 = t12 & live;
	if any(&t13) {
		res = x5 + x4;
		return res;
	}
	let t14 = x3 + splat64(72u64);
	let t15: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(72u64 as u64 as usize));
	let t16 = ib2eedb7de6deb8a6(l, lid0, live, t14, x1);
	let t17: R<2> = lo(x6);
	let t18 = shlv64(splat64(1i64 as u64), t17);
	let t19 = t18 - splat64(1i64 as u64);
	let t20 = x4 & t19;
	x7 = t16 + t20;
	let t21: R<2> = lo(x6);
	let t22 = sarv64(x4, t21);
	let t23 = x5 + t22;
	let t24: R<2> = lo(x6);
	let t25 = shlv64(t23, t24);
	res = t25 | x7;
	return res;
}

/// `blob_find`.
pub(super) unsafe fn ia3dc214a11c1333e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i83a36e73de56c0f6(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i840139ea1bf638e4(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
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
			let t9 = ia4c7ba2e38eb0621(l, lid0, t6, x0, x1, x5, t8);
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
			let t18 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = ia4c7ba2e38eb0621(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i840139ea1bf638e4(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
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

/// `layer_entry`.
pub(super) unsafe fn ia40b53429d39a233(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 80);
	let t5 = splat(112u32);
	let t6 = i1c43e472eaa43ec5(l, lid0, live, t4, t5, 8u32);
	let t7: R<2> = lo(t6);
	let t8 = t2 + cat_w(t7, Z2);
	res = t8 + splat64(x1.wrapping_mul(120u32) as u64);
	return res;
}

/// `cache_slots_at`.
#[inline]
pub(super) unsafe fn ia472937c579aa773(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(360usize) as *const u64).read_unaligned() as u32).wrapping_add(32u32);
	return res;
}

/// `ch_loc_fcol`.
#[inline]
pub(super) unsafe fn ia483ae27748a776f(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(255u32);
	res = x0 & t0;
	return res;
}

/// `k0_places`.
#[inline]
pub(super) unsafe fn ia4ac07dfdbc72a06(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 400u32.wrapping_add(4u32.wrapping_mul(x0.wrapping_add(1u32)));
	return res;
}

/// `sk_group_steps`.
pub(super) unsafe fn ia4c3a1814736d2f9(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: *const u8, x3: u32, mut x4: R<2>, x5: u32, x6: u32, arg8: *const u8) -> R<2> {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x12_0, mut x14_0, mut x12_4, mut x14_4] = [Z2; 7];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = Z2;
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		x10 = x5.wrapping_add(x9);
		let t1 = iota(x10);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		let mut t4 = Z2;
		let t5 = !t3;
		if any(&t3) {
			let mut t6: R<2>;
			if all(&t3) {
				let t7 = (x0 as *const u32).add(x10 as usize);
				t6 = R([vld1q_u32(t7.add(0)), vld1q_u32(t7.add(4))]);
			} else {
				let t8 = ix_on(t3, t1);
				let t9 = x0 as *const u32;
				let mut t10 = Z2;
				let t11 = words2(t8);
				t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
				t6 = t10;
			}
			t4 = bsl_r(t3, t6, t4);
		}
		{
			t4 = bsl_r(t5, t0, t4);
		}
		x11 = t4;
		let t12 = cne_r(x11, t0);
		let mut t13 = Z2;
		let t14 = !t12;
		{
			let t15 = iota(x10.wrapping_add(1u32));
			t13 = bsl_r(t12, t15, t13);
		}
		{
			t13 = bsl_r(t14, t0, t13);
		}
		let t16 = i0b37bc2e7fa0b135(l, lid0, t13, x5, x6, arg8);
		let t17 = iota(0u32);
		x12_0 = ld_u32((t16.as_ptr() as *const u8) as *const u8, t17, 8);
		x12_4 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t18 = cne_r(x12_0, t0);
		let mut t19 = Z2;
		let t20 = !t18;
		{
			let t21 = splat(1u32);
			let t22 = x12_0 - t21;
			t19 = bsl_r(t18, t22, t19);
		}
		{
			t19 = bsl_r(t20, x8, t19);
		}
		x13 = t19;
		let t23 = cne_r(x11, t0);
		let mut t24 = Z2;
		let t25 = !t23;
		if any(&t23) {
			let t26 = t1 - x13;
			let t27: R<2>;
			let t28 = bits(&t23);
			if t28.count_ones() <= 2 {
				let t29 = words2(t26);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t29[j] as usize).wrapping_mul(1) as u64);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				let t33 = cat_w(lo(t26), Z2);
				t27 = iccde66a80b979156(l, lid0, t23, t33);
			}
			let t34: R<2>;
			let t35 = bits(&t23);
			if t35.count_ones() <= 2 {
				let t36 = words2(x11);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t36[j] as usize).wrapping_mul(1) as u64);
					t37[j] = t39;
				}
				t34 = regs2(t37);
			} else {
				let t40 = cat_w(lo(x11), Z2);
				t34 = iccde66a80b979156(l, lid0, t23, t40);
			}
			let t41 = t27 + t34;
			t24 = bsl_r(t23, t41, t24);
		}
		{
			t24 = bsl_r(t25, t0, t24);
		}
		let t42 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t24, x5, x6, arg8);
		x14_0 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t17, 8);
		x14_4 = ld_u32((t42.as_ptr() as *const u8).wrapping_add(4) as *const u8, t17, 8);
		let t43 = cne_r(x11, t0);
		let t44: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x2 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t43[r])));
		{
			let t45 = splat(x3);
			let t46 = t45 + x4;
			let t47 = t46 + x14_0;
			let t48 = t1 - x13;
			let t49: R<2>;
			let t50 = bits(&t44);
			if t50.count_ones() <= 2 {
				let t51 = words2(t47);
				let t52 = words2(t48);
				let mut t53 = [0u32; 8];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ic5de1b2bef998174(l, lid0, x2, t51[j], (t52[j] as usize).wrapping_mul(1) as u64);
					t53[j] = t55;
				}
				t49 = regs2(t53);
			} else {
				let t56 = cat_w(lo(t48), Z2);
				t49 = i6bfa34284e90deaa(l, lid0, t44, x2, t47, t56);
			}
			let t57: R<2>;
			let t58 = bits(&t44);
			if t58.count_ones() <= 2 {
				let t59 = words2(t49);
				let t60 = words2(x11);
				let mut t61 = [0u32; 8];
				let mut t62 = t58;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ic5de1b2bef998174(l, lid0, x2, t59[j], (t60[j] as usize).wrapping_mul(1) as u64);
					t61[j] = t63;
				}
				t57 = regs2(t61);
			} else {
				let t64 = cat_w(lo(x11), Z2);
				t57 = i6bfa34284e90deaa(l, lid0, t44, x2, t49, t64);
			}
		}
		x4 = x4 + x14_4;
		let t65 = cne_r(x12_4, t0);
		if any(&t65) {
			let t66 = splat(1u32);
			x8 = x12_4 - t66;
		}
		x9 = x9.wrapping_add(x6);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn ia4c7ba2e38eb0621(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = i28cd41d04e698da9(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `clif_f16_side`.
pub(super) unsafe fn ia506212ae8d56a3e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32, x3: R<2>) -> R<4> {
	let mut x16: u64 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x18, mut x19, mut x23, mut x24, mut x25, mut x26] = [Z2; 18];
	let [mut x17, mut x20, mut x21, mut x22] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	let t0 = 44u32.wrapping_add(4u32.wrapping_mul(x2));
	x4 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	let t1 = 60u32.wrapping_add(4u32.wrapping_mul(x2));
	x5 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t1);
	x6 = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t2 = splat(4u32);
	let t3 = x6 * t2;
	let t4 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t3, 4u32);
	x7 = lo(t4);
	let t5 = x6 * t2;
	let t6 = t5 + t2;
	let t7 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x5, t6, 4u32);
	x8 = lo(t7);
	let t8 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 4u32);
	let t9 = splat(255u32);
	let t10 = t8 + t9;
	x9 = R(core::array::from_fn(|r| vshlq_u32(t10[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t11 = x6 * t2;
	let t12 = x9 - t11;
	x10 = if09668606600aa7b(l, lid0, live, t2, t12);
	let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	let t14 = splat(3u32);
	x11 = t13 & t14;
	let t15 = Z2;
	let t16 = ceq_r(x11, t15);
	let mut t17 = Z2;
	let t18 = live & t16;
	let t19 = live & !t16;
	{
		t17 = bsl_r(t18, t15, t17);
	}
	if any(&t19) {
		let t20 = splat(1u32);
		let t21 = x11 - t20;
		let t22 = splat(2u32);
		let t23 = t22 * t21;
		let t24 = x7 + t23;
		let t25: R<2>;
		let t26 = bits(&t19);
		if t26.count_ones() <= 2 {
			let t27 = words2(t24);
			let t28 = words2(x8);
			let mut t29 = [0u32; 8];
			let mut t30 = t26;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t27[j], t28[j]);
				t29[j] = t31;
			}
			t25 = regs2(t29);
		} else {
			t25 = if09668606600aa7b(l, lid0, t19, t24, x8);
		}
		let t32 = i7156d73922a7b8ca(l, lid0, t19, x0, &mut (*x1), x4, t25, 2u32);
		let t33: R<2> = lo(t32);
		t17 = bsl_r(t19, t33, t17);
	}
	x12 = t17;
	let t34 = splat(2u32);
	let t35 = t34 * x11;
	let t36 = x7 + t35;
	let t37 = if09668606600aa7b(l, lid0, live, t36, x8);
	let t38 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t37, 2u32);
	x13 = lo(t38);
	let t39 = t34 * x10;
	x14 = x7 + t39;
	x15 = x3 & t9;
	x16 = 9259542123273814144u64;
	let t40: R<2> = lo(x15);
	x17 = cat_w(t40, Z2) * splat64(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	let mut t41 = live;
	loop {
		let t42 = clt_r(x19, x13);
		t41 = t41 & t42;
		if !any(&t41) { break; }
		let t43 = x14 + x19;
		let t44: R<2>;
		let t45 = bits(&t41);
		if t45.count_ones() <= 2 {
			let t46 = words2(t43);
			let t47 = words2(x8);
			let mut t48 = [0u32; 8];
			let mut t49 = t45;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i27dadecff22edf84(l, lid0, splat(u32::MAX), t46[j], t47[j]);
				t48[j] = t50;
			}
			t44 = regs2(t48);
		} else {
			t44 = if09668606600aa7b(l, lid0, t41, t43, x8);
		}
		x20 = i7156d73922a7b8ca(l, lid0, t41, x0, &mut (*x1), x4, t44, 8u32);
		let t51 = x20 | splat64(x16);
		let t52 = x17 & splat64(!x16);
		x21 = t51 - t52;
		let t53: R<4> = R(core::array::from_fn(|r| vmvnq_u32(x20[r])));
		let t54 = t53 & x17;
		let t55 = x20 ^ x17;
		let t56 = !t55;
		let t57 = !x21;
		let t58 = t56 & t57;
		let t59 = t54 | t58;
		x22 = splat64(x16) & t59;
		x23 = x13 - x19;
		let t60 = splat(8u32);
		let t61 = cge_r(x23, t60);
		let mut t62 = Z4;
		let t63 = t41 & t61;
		let t64 = t41 & !t61;
		{
			t62 = bsl_w(t63, x22, t62);
		}
		{
			let t65 = t60 * x23;
			let t66: R<2> = lo(t65);
			let t67 = shlv64(splat64(1u64), t66);
			let t68 = t67 - splat64(1u64);
			let t69 = x22 & t68;
			t62 = bsl_w(t64, t69, t62);
		}
		let t70: R<2>;
		let t71 = bits(&t41);
		if t71.count_ones() <= 2 {
			let t72 = words4(t62);
			let mut t73 = [0u32; 8];
			let mut t74 = t71;
			while t74 != 0 {
				let j = t74.trailing_zeros() as usize;
				t74 &= t74 - 1;
				let t75 = i91cfb0dcbc0b2d23(l, lid0, splat(u32::MAX), (t72[8 + j] as u64) << 32 | t72[j] as u64);
				t73[j] = t75;
			}
			t70 = regs2(t73);
		} else {
			t70 = i4b09f1674e15d1ae(l, lid0, t41, t62);
		}
		let t76 = x18 + t70;
		x18 = bsl_r(t41, t76, x18);
		let t77 = t41 & live;
		x19 = x19 + t60;
	}
	x12 = x18;
	let t78 = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), 16u32);
	let t79: R<2> = R(core::array::from_fn(|r| vshlq_u32(t78[r], vnegq_s32(vdupq_n_s32(((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) & 31) as i32)))));
	let t80 = splat(15u32);
	x24 = t79 & t80;
	let t81 = splat(1u32);
	let t82 = x10 - t81;
	let t83 = t34 * t82;
	let t84 = x7 + t83;
	let t85 = if09668606600aa7b(l, lid0, live, t84, x8);
	let t86 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, t85, 2u32);
	x25 = lo(t86);
	let t87 = x14 + x25;
	let t88 = x12 * x24;
	let t89 = t87 + t88;
	x26 = if09668606600aa7b(l, lid0, live, t89, x8);
	let t90 = i7156d73922a7b8ca(l, lid0, live, x0, &mut (*x1), x4, x26, 8u32);
	let t91 = icaf6156530ff21ea(l, lid0, live, x24);
	res = t90 & t91;
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn ia509dae4e5390207(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9fa008b4f0859a74(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = if09668606600aa7b(l, lid0, live, t0, t2);
	return res;
}

/// `wv_same`.
pub(super) unsafe fn ia50ac5de61692620(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x15: u32 = 0;
	let [mut x13, mut x14] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x10, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = splat(x11);
	x13 = i72803df6c5acb82f(l, lid0, live, t5, t4, t6);
	let t7 = i7c63572b443c778e(l, lid0, live, x1, x4, x6, x10, x11, x12);
	let t8 = ceq_r(t7, x9);
	let t9 = live & t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x13);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x1 as usize as u64);
			t11 = icbe997ebadc373c4(l, lid0, t9, t17, x13);
		}
		let t18: R<2>;
		let t19 = bits(&t9);
		if t19.count_ones() <= 2 {
			let t20 = words2(x8);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t20[j]);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			t18 = icbe997ebadc373c4(l, lid0, t9, t24, x8);
		}
		let t25 = ceq_r(t11, t18);
		t10 = bsl_r(t9, t25, t10);
	}
	x14 = t10;
	x15 = 0u32;
	let mut t26 = live;
	loop {
		let t27: R<2>;
		let t28 = bits(&t26);
		if t28.count_ones() <= 2 {
			let t29 = words2(x8);
			let mut t30 = [0u32; 8];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x1, t29[j]);
				t30[j] = t32;
			}
			t27 = regs2(t30);
		} else {
			let t33 = splat64(x1 as usize as u64);
			t27 = icbe997ebadc373c4(l, lid0, t26, t33, x8);
		}
		let t34 = splat(x15);
		let t35 = clt_r(t34, t27);
		let t36 = t35 & x14;
		t26 = t26 & t36;
		if !any(&t26) { break; }
		let t37 = i9d66d8b18bf48ee3(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x15);
		let t38 = i9d66d8b18bf48ee3(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x10, x13, x15);
		let t39 = eq64(t37, t38);
		x14 = bsl_r(t26, t39, x14);
		let t40 = t26 & live;
		let t41 = x15;
		x15 = x15.wrapping_add(1u32);
	}
	res = x14;
	return res;
}

/// `rl_col`.
pub(super) unsafe fn ia512dc333bf3c837(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i4e5e03d51a50f3d7(l, lid0, live, x0, x1, 5u32);
	if ((t0) != (1u32)) {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) == (0u32)) {
		t1 = 0u32;
	} else {
		let t2: u32;
		if ((x2) == (1u32)) {
			t2 = 1u32;
		} else {
			t2 = 4294967295u32;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `wv_value`.
pub(super) unsafe fn ia519125b93980335(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: *const u8, x4: R<2>, x5: R<2>) -> R<4> {
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x6 = x5 & t0;
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
	x7 = t1 & t0;
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	x8 = t2 & t0;
	let t3 = ceq_r(x7, t0);
	let t4 = live & t3;
	{
		res = bsl_w(t4, x2, res);
		live = live & !t4;
	}
	if any(&live) {
		let t5 = splat(6u32);
		let t6 = ceq_r(x7, t5);
		let t7 = ceq_r(x6, t0);
		let t8 = t6 | t7;
		let mut t9 = Z2;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			let t12 = Z2;
			t9 = bsl_r(t10, t12, t9);
		}
		if any(&t11) {
			let t13 = splat(4u32);
			let t14 = t13 + x6;
			let t15: R<2>;
			let t16 = bits(&t11);
			if t16.count_ones() <= 2 {
				let t17 = words2(x4);
				let t18 = words2(t14);
				let mut t19 = [0u32; 8];
				let mut t20 = t16;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x3, t17[j], t18[j]);
					t19[j] = t21;
				}
				t15 = regs2(t19);
			} else {
				let t22 = splat64(x3 as usize as u64);
				t15 = i3440cf059c1b5924(l, lid0, t11, t22, x4, t14);
			}
			let t23 = ix_on(t11, t15);
			let t24 = ld_u32(x3 as *const u8, t23, 1);
			t9 = bsl_r(t11, t24, t9);
		}
		x9 = t9;
		let t25: R<4>;
		let t26 = bits(&live);
		if t26.count_ones() <= 2 {
			let t27 = words4(x1);
			let t28 = words4(x2);
			let t29 = words2(x7);
			let t30 = words2(x9);
			let t31 = words2(x8);
			let mut t32 = [0u32; 16];
			let mut t33 = t26;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = ib4fd1cc397b0ff6f(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, ((t28[8 + j] as u64) << 32 | t28[j] as u64) as i64, t29[j], t30[j], t31[j]);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
			}
			t25 = regs4(t32);
		} else {
			t25 = i1ac3ad522856c133(l, lid0, live, x0, x1, x2, x7, x9, x8);
		}
		res = bsl_w(live, t25, res);
		live = live & !live;
	}
	res
}

/// `rel_create`.
pub(super) unsafe fn ia5437d59422c5b55(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, arg5: *const u8, x2: u32, x3: &mut [R<2>; 16], x4: u32, x5: u32, x6: u32) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = 256u32.wrapping_add(x4.wrapping_add(1u32).wrapping_mul(776u32));
	x8 = i8eac44cf4742a1ab(l, lid0, live, arg5, x2, x7, 64u32);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x8, t0);
	let t2 = live & t1;
	{
		res = bsl_r(t2, t0, res);
		live = live & !t2;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			if !(x9 < x7) { break; }
			let t3 = splat(x9);
			let t4 = x8 + t3;
			let t5 = splat64(0u64);
			let t6 = words2(t4);
			stj_u64(live, t5, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
			x9 = x9.wrapping_add(8u32);
		}
		let t7 = Z2;
		let t8 = x8 + t7;
		let t9 = splat(x4);
		let t10 = words2(t8);
		stj_u32(live, t9, |j| (x0 as *mut u8).add(t10[j] as usize * 1));
		let t11 = splat(208u32);
		let t12 = x8 + t11;
		let t13 = words2(t12);
		stj_u32(live, t0, |j| (x0 as *mut u8).add(t13[j] as usize * 1));
		let t14: u32;
		if ((x5) == (4294967295u32)) {
			t14 = 0u32;
		} else {
			t14 = x5;
		}
		let t15 = splat((t14 as u16) as u32);
		let t16 = words2(x8);
		stj_u16(live, t15, |j| (x0.wrapping_add(16u64 as usize) as *mut u8).add(t16[j] as usize * 1));
		let t17: u32;
		if ((x5) == (4294967295u32)) {
			t17 = 0u32;
		} else {
			t17 = 1u32;
		}
		let t18 = splat(32u32);
		let t19 = x8 + t18;
		let t20 = splat(t17);
		let t21 = words2(t19);
		stj_u32(live, t20, |j| (x0 as *mut u8).add(t21[j] as usize * 1));
		let t22 = splat(40u32);
		let t23 = x8 + t22;
		let t24 = splat(256u32);
		let t25 = x8 + t24;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 8];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i423a09ceaa830246(l, lid0, splat(u32::MAX), x6);
				t28[j] = t30;
			}
			t26 = regs2(t28);
		} else {
			let t31 = i423a09ceaa830246(l, lid0, live, x6);
			t26 = splat(t31);
		}
		i24194648bf26ce5b(l, lid0, live, x0, t23, t25, &mut (*x3), x4, t26);
		x10 = t7;
		x10 = splat(4u32);
		let t32 = splat(72u32);
		let t33 = x8 + t32;
		let t34 = x8 + t24;
		let t35 = splat(x4.wrapping_mul(776u32));
		let t36 = t34 + t35;
		let t37 = splat(6u32);
		i65137e85482f52db(l, lid0, live, x0, t33, t36, &mut x10, 1u32, t37);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `text_unicode`.
pub(super) unsafe fn ia54a9013a1cc19ff(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 32);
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
						let mut t19: bool = x4_j < ((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as u64).wrapping_add(12u64) as *const u32).read_unaligned();
						if t19 {
							t19 = (((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(32)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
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
			let t23 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t22, 32);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 32);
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
		let t36 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t35, 32);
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
		let t44 = ld_u64(x0b as *const u8, t43, 32);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t45, 32);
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
				let t54 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j], 4u32);
				t52[j] = t54;
			}
			t47 = regs2(t52);
		} else {
			t47 = ia06205cb649db67e(l, lid0, t42, t44, x2, t46, 4u32);
		}
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t55 = splat(4294967295u32);
		let t56 = ceq_r(x4, t55);
		let t57 = t42 & t56;
		{
			res = bsl_r(t57, t55, res);
			live = live & !t57;
		}
	}
	if any(&live) {
		let t58 = ix_on(live, t0);
		let t59 = ld_u64(x0b as *const u8, t58, 32);
		let t60: R<2>;
		let t61 = bits(&live);
		if t61.count_ones() <= 2 {
			let t62 = words4(t59);
			let t63 = words2(x3);
			let t64 = words2(x4);
			let mut t65 = [0u32; 8];
			let mut t66 = t61;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
				t65[j] = t67;
			}
			t60 = regs2(t65);
		} else {
			t60 = i3e28a35b8784092f(l, lid0, live, t59, x3, x4);
		}
		x6 = t60;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t68 = splat(4294967295u32);
		let t69 = ceq_r(x6, t68);
		let t70 = live & t69;
		{
			res = bsl_r(t70, t68, res);
			live = live & !t70;
		}
		if any(&live) {
			let t71 = splat(55296u32);
			let t72 = cge_r(x6, t71);
			let t73 = splat(56320u32);
			let t74 = clt_r(x6, t73);
			let t75 = t72 & t74;
			let t76 = splat(1u32);
			let t77 = x5 + t76;
			let t78 = ix_on(live, t0);
			let t79 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t78, 32);
			let t80 = clt_r(t77, t79);
			let t81 = t75 & t80;
			let t82 = ix_on(live, t0);
			let t83 = ld_u64(x0b as *const u8, t82, 32);
			let t84: R<2> = lo(x5);
			let t85 = t83 + cat_w(t84, Z2);
			let t86 = lda_u8(t85, live);
			let t87 = splat(92i32 as u32);
			let t88 = ceq_r(t86, t87);
			let t89 = t81 & t88;
			let t90 = ix_on(live, t0);
			let t91 = ld_u64(x0b as *const u8, t90, 32);
			let t92 = x5 + t76;
			let t93: R<2> = lo(t92);
			let t94 = t91 + cat_w(t93, Z2);
			let t95 = lda_u8(t94, live);
			let t96 = splat(117i32 as u32);
			let t97 = ceq_r(t95, t96);
			let t98 = t89 & t97;
			let t99 = live & t98;
			if any(&t99) {
				let t100 = ix_on(t99, t0);
				let t101 = ld_u64(x0b as *const u8, t100, 32);
				let t102 = splat(2u32);
				let t103 = x5 + t102;
				let t104 = ix_on(t99, t0);
				let t105 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t104, 32);
				let t106: R<2>;
				let t107 = bits(&t99);
				if t107.count_ones() <= 2 {
					let t108 = words4(t101);
					let t109 = words2(t103);
					let t110 = words2(t105);
					let mut t111 = [0u32; 8];
					let mut t112 = t107;
					while t112 != 0 {
						let j = t112.trailing_zeros() as usize;
						t112 &= t112 - 1;
						let t113 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), ((t108[8 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8, t109[j], t110[j], 4u32);
						t111[j] = t113;
					}
					t106 = regs2(t111);
				} else {
					t106 = ia06205cb649db67e(l, lid0, t99, t101, t103, t105, 4u32);
				}
				x7 = t106;
				let t114 = ceq_r(x7, t68);
				let mut t115 = Z2;
				let t116 = t99 & t114;
				let t117 = t99 & !t114;
				{
					t115 = bsl_r(t116, t68, t115);
				}
				if any(&t117) {
					let t118 = ix_on(t117, t0);
					let t119 = ld_u64(x0b as *const u8, t118, 32);
					let t120 = x5 + t102;
					let t121: R<2>;
					let t122 = bits(&t117);
					if t122.count_ones() <= 2 {
						let t123 = words4(t119);
						let t124 = words2(t120);
						let t125 = words2(x7);
						let mut t126 = [0u32; 8];
						let mut t127 = t122;
						while t127 != 0 {
							let j = t127.trailing_zeros() as usize;
							t127 &= t127 - 1;
							let t128 = i9a2495a57453add1(l, lid0, splat(u32::MAX), ((t123[8 + j] as u64) << 32 | t123[j] as u64) as usize as *const u8, t124[j], t125[j]);
							t126[j] = t128;
						}
						t121 = regs2(t126);
					} else {
						t121 = i3e28a35b8784092f(l, lid0, t117, t119, t120, x7);
					}
					t115 = bsl_r(t117, t121, t115);
				}
				x8 = t115;
				let t129 = cge_r(x8, t73);
				let t130 = splat(57344u32);
				let t131 = clt_r(x8, t130);
				let t132 = t129 & t131;
				let t133 = t99 & t132;
				if any(&t133) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t133, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t134 = x6 - t71;
					let t135: R<2> = R(core::array::from_fn(|r| vshlq_u32(t134[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t136 = splat(65536u32);
					let t137 = t136 + t135;
					let t138 = x8 - t73;
					let t139 = t137 + t138;
					res = bsl_r(t133, t139, res);
					live = live & !t133;
				}
			}
			if any(&live) {
				let t140: R<2>;
				let t141 = bits(&live);
				if t141.count_ones() <= 2 {
					let t142 = words2(x6);
					let mut t143 = [0u32; 8];
					let mut t144 = t141;
					while t144 != 0 {
						let j = t144.trailing_zeros() as usize;
						t144 &= t144 - 1;
						let t145 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t142[j]);
						t143[j] = if t145 { u32::MAX } else { 0 };
					}
					t140 = regs2(t143);
				} else {
					t140 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t146 = Z2;
				let t147 = live & t140;
				let t148 = live & !t140;
				{
					t146 = bsl_r(t147, x6, t146);
				}
				{
					t146 = bsl_r(t148, t68, t146);
				}
				res = bsl_r(live, t146, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn ia55bd3c1762dd6cb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ic227eeac31c379bc(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i27659de0b5698625(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i7156d73922a7b8ca(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = ia743c294800091de(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_f16_end_stated`.
#[inline]
pub(super) unsafe fn ia56642b7aee7f135(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ia179677e1ebaf64a(l, lid0, live, x0, x1, x2);
	let t1 = i3450803694a4acbb(l, lid0, live, x0, x1, x2);
	res = t0 + t1;
	return res;
}

/// `chains_count_inner`.
pub(super) unsafe fn ia56f7d77d43a51ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 10u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = iad38485758c57298(l, lid0, live, arg0, arg2);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia5f570dbbd360e15(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `work_of`.
pub(super) unsafe fn ia57580007c500a69(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let [mut x3, mut x2_8, mut x2_12, mut x2_16, mut x2_20, mut x2_24, mut x2_28, mut x2_32, mut x2_36, mut x2_40, mut x2_44, mut x2_48, mut x2_52, mut x2_56, mut x2_60] = [Z2; 15];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	let t1 = splat(64u32);
	let t2 = x1 + t1;
	let t3 = splat(1u32);
	let t4 = t2 - t3;
	x2_12 = R(core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-6))));
	x3 = t1;
	x2_16 = x3;
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = x3 + t6;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t7);
	x2_20 = x3;
	let t8 = t5 * x1;
	let t9 = x3 + t8;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t9);
	x2_24 = x3;
	let t10 = t5 * x1;
	let t11 = x3 + t10;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t11);
	x2_28 = x3;
	let t12 = x2_12 + t3;
	let t13 = t5 * t12;
	let t14 = x3 + t13;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t14);
	x2_32 = x3;
	let t15 = x2_12 + t3;
	let t16 = t5 * t15;
	let t17 = x3 + t16;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t17);
	x2_36 = x3;
	let t18 = t5 * x1;
	let t19 = x3 + t18;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t19);
	x2_40 = x3;
	let t20 = t5 * x1;
	let t21 = x3 + t20;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t21);
	x2_44 = x3;
	let t22 = t5 * x1;
	let t23 = x3 + t22;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t23);
	x2_48 = x3;
	let t24 = x1 + t3;
	let t25 = t5 * t24;
	let t26 = x3 + t25;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t26);
	x2_52 = x3;
	let t27 = t5 * x1;
	let t28 = x3 + t27;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t28);
	x2_56 = x3;
	let t29 = x1 + t3;
	let t30 = t5 * t29;
	let t31 = x3 + t30;
	x3 = ibcacd1d7ecc3da61(l, lid0, live, t31);
	x2_60 = x3;
	let mut t32 = [[0u8; 64]; 8];
	let t33 = words2(x2_8);
	let t34 = words2(x2_12);
	let t35 = words2(x2_16);
	let t36 = words2(x2_20);
	let t37 = words2(x2_24);
	let t38 = words2(x2_28);
	let t39 = words2(x2_32);
	let t40 = words2(x2_36);
	let t41 = words2(x2_40);
	let t42 = words2(x2_44);
	let t43 = words2(x2_48);
	let t44 = words2(x2_52);
	let t45 = words2(x2_56);
	let t46 = words2(x2_60);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t32[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t34[j]); (t32[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t35[j]); (t32[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t36[j]); (t32[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t37[j]); (t32[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t38[j]); (t32[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t39[j]); (t32[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t40[j]); (t32[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t41[j]); (t32[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t42[j]); (t32[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t43[j]); (t32[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t44[j]); (t32[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t45[j]); (t32[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t46[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `src_item`.
pub(super) unsafe fn ia5b7d4da21a51c67(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 192);
	let t5 = ief9a5e5d927dcf60(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 192);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25 = ceq_r(t24, t23);
		let t26 = t21 | t25;
		let t27 = t7 & t26;
		if any(&t27) {
			let t28 = cge_r(x1, x6);
			(*x3) = bsl_r(t27, t28, *x3);
			let mut t29 = Z2;
			let t30 = t27 & (*x3);
			let t31 = t27 & !(*x3);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<2>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = words4(t35);
					let mut t39 = [0u32; 8];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = regs2(t39);
				} else {
					t36 = ied1a1717c6a5b3c8(l, lid0, t30, t35);
				}
				let t42 = t36 + x1;
				let t43 = t42 - x6;
				let t44: R<4>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = words4(t33);
					let t47 = words2(t43);
					let mut t48 = [0u32; 16];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[8 + j] = vgetq_lane_u32::<0>(t50[2]);
					}
					t44 = regs4(t48);
				} else {
					let t51 = splat(1u32);
					t44 = iafb2cfadabd7f763(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<2> = lo(t44);
				t29 = bsl_r(t30, t52, t29);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55 = t54 + x1;
				t29 = bsl_r(t31, t55, t29);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t27, t29, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t56 = words2(t27);
			for j in 0..8 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t27;
		}
		let t57 = t7 & live;
		if any(&t57) {
			let t58 = x6 + x7;
			x1 = x1 - t58;
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 192);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = ief9a5e5d927dcf60(l, lid0, t57, t60, t62);
			let t64 = words2(t57);
			for j in 0..8 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65 = t7 & live;
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `ch_pattern_insert`.
pub(super) unsafe fn ia5b9de273040220f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) -> bool {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i5ed37f2b5d2ace2c(l, lid0, live, x3, x4);
	x5 = t0 & x2.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x6 = x1.wrapping_add(8u32.wrapping_mul(x5));
		x7 = (x0.wrapping_add((x6 as u64) as usize) as *const u32).read_unaligned();
		x8 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			(x0.wrapping_add((x6 as u64) as usize) as *mut u32).write_unaligned(x3);
			(x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x4);
			res = 1i32 != 0;
			return res;
		}
		let mut t2: bool = x7 == x3;
		if t2 {
			t2 = x8 == x4;
		}
		if t2 {
			res = 0i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(1u32) & x2.wrapping_sub(1u32);
	}
	res
}

/// `st_neg`.
#[inline]
pub(super) unsafe fn ia5d73a627542e81d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `ch_measure`.
pub(super) unsafe fn ia5f570dbbd360e15(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x7: bool = false;
	let [mut x3, mut x6, mut x8, mut x9, mut x10, mut x11, mut x12, mut x15, mut x16, mut x17, mut x18, mut x19] = [Z2; 12];
	let [mut x4, mut x5, mut x13, mut x14] = [Z4; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(16u32).wrapping_add(1200u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
	let t0 = Z2;
	let t1 = words2(x3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t1[j] as usize * 1));
	let t2 = splat(4u32);
	let t3 = x3 + t2;
	let t4 = words2(t3);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t4[j] as usize * 1));
	let t5 = splat(8u32);
	let t6 = x3 + t5;
	let t7 = words2(t6);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(12u32);
	let t9 = x3 + t8;
	let t10 = words2(t9);
	stj_u32(live, t0, |j| (x1 as *mut u8).add(t10[j] as usize * 1));
	let t11 = iota(x2);
	let t12 = iec62c99b447070c7(l, lid0, live, x0, t11);
	let t13 = splat(4294967295u32);
	let t14 = ceq_r(t12, t13);
	let t15 = live & t14;
	{
		live = live & !t15;
	}
	if any(&live) {
		let t16 = splat64(a0 as usize as u64);
		let t17 = splat(a1);
		x4 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t0);
		let t18 = splat(1u32);
		x5 = ib22974c45b223b2c(l, lid0, live, t16, t17, t11, t18);
		x6 = i5ca8f7f1b616a4a1(l, lid0, live, x0, x1, x4, x5);
		x7 = 1i32 != 0;
		x8 = t0;
		x9 = t0;
		x10 = t0;
		x11 = t0;
		x12 = t0;
		let t19 = splat64(0i64 as u64);
		x13 = t19;
		x14 = t19;
		x15 = ic5e006752864de91(l, lid0, live, x0, x4, x5, 1i32 != 0, t19, t19);
		let mut t20 = live;
		loop {
			let t21 = cne_r(x15, t13);
			t20 = t20 & t21;
			if !any(&t20) { break; }
			let mut t22 = Z2;
			x13 = i13051206617fb895(l, lid0, t20, x0, x15);
			x14 = i01879d3765351561(l, lid0, t20, x0, x15);
			x7 = 0i32 != 0;
			x16 = i0c81ca542bd82f83(l, lid0, t20, x0, x4, x5, x13, x14);
			let t23 = x8;
			x8 = x8 - t20;
			let t24 = x9 + x16;
			x9 = bsl_r(t20, t24, x9);
			let t25 = splat(16u32);
			let t26 = cgt_r(x16, t25);
			let t27 = ceq_r(x11, t0);
			let t28 = t26 & t27;
			let t29 = t20 & t28;
			{
				let t30 = splat(2u32);
				x11 = bsl_r(t29, t30, x11);
			}
			let t31 = splat(a2);
			let t32 = ib22974c45b223b2c(l, lid0, t20, t16, t31, x15, t2);
			let t33: R<4>;
			let t34 = bits(&t20);
			if t34.count_ones() <= 2 {
				let mut t35 = [0u32; 16];
				let mut t36 = t34;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 23u32);
					let t38: u64 = t37 as u64;
					t35[j] = t38 as u32;
					t35[8 + j] = (t38 >> 32) as u32;
				}
				t33 = regs4(t35);
			} else {
				let t39 = i2d811dd0d40d6ed8(l, lid0, t20, x1, 23u32);
				t33 = splat64(t39 as u64);
			}
			let t40 = eq64(t32, t33);
			let t41 = t20 & t40;
			if any(&t41) {
				t22 = t22 | t41;
			}
			let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t20[r], live[r]), t22[r])));
			if any(&t42) {
				let t43 = x12;
				x12 = x12 - t42;
				let t44 = splat(5u32);
				let t45 = ib22974c45b223b2c(l, lid0, t42, t16, t31, x15, t44);
				let t46: R<2>;
				let t47 = bits(&t42);
				if t47.count_ones() <= 2 {
					let t48 = words4(t45);
					let t49 = words2(x16);
					let mut t50 = [0u32; 8];
					let mut t51 = t47;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, t49[j]);
						t50[j] = t52;
					}
					t46 = regs2(t50);
				} else {
					let t53 = splat64(x1 as usize as u64);
					t46 = iec951196566f6949(l, lid0, t42, t53, t45, x16);
				}
				x17 = t46;
				let t54 = ceq_r(x17, t13);
				let t55 = t42 & t54;
				{
					let t56 = x10;
					x10 = x10 - t55;
				}
				let t57 = t42 & !t54;
				{
					let t58 = !x6;
					let t59 = splat(6u32);
					let t60 = cne_r(x17, t59);
					let t61 = t58 & t60;
					let t62 = ceq_r(x11, t0);
					let t63 = t61 & t62;
					let t64 = t57 & t63;
					{
						let t65 = splat(3u32);
						x11 = bsl_r(t64, t65, x11);
					}
				}
			}
			let t66 = t20 & live;
			let t67 = ic5e006752864de91(l, lid0, t66, x0, x4, x5, x7, x13, x14);
			x15 = bsl_r(t66, t67, x15);
		}
		let t68 = splat64(((-1i32) as i64) as u64);
		let t69 = splat64(((-1i32) as i64) as u64);
		x18 = i0c81ca542bd82f83(l, lid0, live, x0, x4, x5, t68, t69);
		let t70 = splat(64u32);
		let t71 = cgt_r(x8, t70);
		let t72 = live & t71;
		{
			x11 = bsl_r(t72, t18, x11);
		}
		let t73 = live & !t71;
		{
			let t74 = splat(16u32);
			let t75 = cgt_r(x18, t74);
			let t76 = ceq_r(x11, t0);
			let t77 = t75 & t76;
			let t78 = t73 & t77;
			{
				let t79 = splat(2u32);
				x11 = bsl_r(t78, t79, x11);
			}
		}
		let t80 = cne_r(x11, t0);
		let t81 = live & t80;
		if any(&t81) {
			let t82 = x3 + t8;
			let t83 = words2(t82);
			stj_u32(t81, x11, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			live = live & !t81;
		}
		if any(&live) {
			let mut t84 = Z2;
			let t85 = live & x6;
			let t86 = live & !x6;
			{
				t84 = bsl_r(t85, t0, t84);
			}
			{
				t84 = bsl_r(t86, t18, t84);
			}
			x19 = t84;
			let t87 = x8 + x19;
			let t88 = t87 + t18;
			let t89 = t5 * t88;
			let t90 = t8 + t89;
			let t91 = x9 + x18;
			let t92 = t2 * t91;
			let t93 = t90 + t92;
			let t94 = words2(x3);
			stj_u32(live, t93, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
			let mut t95 = Z2;
			let t96 = live & x6;
			let t97 = live & !x6;
			{
				t95 = bsl_r(t96, t18, t95);
			}
			{
				let t98 = splat(2u32);
				let t99 = t98 + x12;
				t95 = bsl_r(t97, t99, t95);
			}
			let t100 = x3 + t2;
			let t101 = words2(t100);
			stj_u32(live, t95, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = x8 + x19;
			let t103: R<2> = R(core::array::from_fn(|r| vshlq_u32(x10[r], vdupq_n_s32((16u32 & 31) as i32))));
			let t104 = t102 | t103;
			let t105 = x3 + t5;
			let t106 = words2(t105);
			stj_u32(live, t104, |j| (x1 as *mut u8).add(t106[j] as usize * 1));
		}
	}
}

/// `plan_order_order_items_n`.
pub(super) unsafe fn ia624ded2ce07d113(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(72usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_stopped`.
#[inline]
pub(super) unsafe fn ia64281cdbdba3f28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `state_owner`.
pub(super) unsafe fn ia684d7ad60807054(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z2; 4];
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
		let t3 = i65a42414a609f36e(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8 = cge_r(x2, x4_44);
		let t9 = t0 & t8;
		{
			let t10 = clt_r(x2, x4_48);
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
			x3 = x4_52;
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

