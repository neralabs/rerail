//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xvalue`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i556c48a2ceb27479(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z1; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(255u32);
	x2 = R([vandq_u32(x1[0], t0[0])]);
	let t1: R<1> = R([vshlq_u32(x1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	x3 = R([vandq_u32(t1[0], t0[0])]);
	let t2 = iota(x0i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 88);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t5, 88);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t7, 88);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 88);
	let t11 = Z1;
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t8, t10, t11);
	let t13: R<1> = R([t12[0]]);
	let t14 = t6 + cat_w(t13, Z1);
	let t15 = lda_u32(t14, live);
	x4 = i374348aecf310442(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 88);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 88);
	let t20 = i7c06c1558ed043dc(l, lid0, live, t19, x4);
	x5 = id5731f759ce68c43(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 88);
	let t23 = i4e7f85ed6c92bde8(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
	let mut t26 = Z1;
	let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t29, 88);
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t35 = [0u32; 8];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t38 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t33[8 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t35);
		} else {
			t31 = ie2eafda16d6e3230(l, lid0, t27, t30, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		t26 = R([vbslq_u32(t27[0], t31[0], t26[0])]);
	}
	{
		let t39 = splat(4294967295u32);
		t26 = R([vbslq_u32(t28[0], t39[0], t26[0])]);
	}
	x6 = t26;
	let t40 = splat(4294967295u32);
	let t41: R<1> = R([vcneq_u32(x6[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	if any(&t42) {
		let t43 = ix_on(t42, t2);
		let t44 = ld_u64(x0b as *const u8, t43, 88);
		let t45: R<2>;
		let t46 = bits(&t42);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t49 = [0u32; 16];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t52 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t51, t48[j]);
				let t53: u64 = t52 as usize as u64;
				t49[j] = t53 as u32;
				t49[8 + j] = (t53 >> 32) as u32;
			}
			t45 = core::mem::transmute::<[u32; 16], R<2>>(t49);
		} else {
			t45 = i102499986f683236(l, lid0, t42, t44, x0b.wrapping_add(40u64 as usize), x0i, x6);
		}
		let t54 = ix_on(t42, t2);
		let t55 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t54, 88);
		let t56 = ix_on(t42, t2);
		let t57 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t56, 88);
		let t58 = ix_on(t42, t2);
		let t59 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t58, 88);
		let t60 = splat(4u32);
		let t61: R<1> = R([vaddq_u32(t60[0], x2[0])]);
		let t62: R<1>;
		let t63 = bits(&t42);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
			let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
			let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
			let mut t67 = [0u32; 8];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t67);
		} else {
			t62 = i5eb6b67aede8ef98(l, lid0, t42, t57, t59, t61);
		}
		let t70: R<1> = R([t62[0]]);
		let t71 = t55 + cat_w(t70, Z1);
		let t72 = lda_u32(t71, t42);
		let t73: R<2>;
		let t74 = bits(&t42);
		if t74.count_ones() <= 2 {
			let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
			let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
			let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t78 = [0u32; 16];
			let mut t79 = t74;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], t77[j]);
				let t81: u64 = t80 as u64;
				t78[j] = t81 as u32;
				t78[8 + j] = (t81 >> 32) as u32;
			}
			t73 = core::mem::transmute::<[u32; 16], R<2>>(t78);
		} else {
			t73 = ida10d64194e4ab8c(l, lid0, t42, t45, t72, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t42[0], t73[r], res[r])));
		live = R([vbicq_u32(live[0], t42[0])]);
	}
	if any(&live) {
		let t82 = ix_on(live, t2);
		let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 88);
		let t84 = ix_on(live, t2);
		let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 88);
		let t86 = ix_on(live, t2);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 88);
		let t88: R<1>;
		let t89 = bits(&live);
		if t89.count_ones() <= 2 {
			let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
			let t91 = core::mem::transmute::<R<1>, [u32; 8]>(t87);
			let mut t92 = [0u32; 8];
			let mut t93 = t89;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
				t92[j] = t94;
			}
			t88 = core::mem::transmute::<[u32; 8], R<1>>(t92);
		} else {
			t88 = i5eb6b67aede8ef98(l, lid0, live, t85, t87, t24);
		}
		let t95: R<1> = R([t88[0]]);
		let t96 = t83 + cat_w(t95, Z1);
		x7 = lda_u32(t96, live);
		let t97 = ix_on(live, t2);
		let t98 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t97, 88);
		let t99: R<1>;
		let t100 = bits(&live);
		if t100.count_ones() <= 2 {
			let t101 = core::mem::transmute::<R<2>, [u32; 16]>(t98);
			let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t103 = [0u32; 8];
			let mut t104 = t100;
			while t104 != 0 {
				let j = t104.trailing_zeros() as usize;
				t104 &= t104 - 1;
				let t105 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j]);
				t103[j] = t105;
			}
			t99 = core::mem::transmute::<[u32; 8], R<1>>(t103);
		} else {
			t99 = i4e7f85ed6c92bde8(l, lid0, live, t98, x4);
		}
		let t106: R<1> = R([vceqq_u32(t99[0], t24[0])]);
		let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
		let mut t108: R<1> = t106;
		if any(&t107) {
			let t109 = ix_on(t107, t2);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 88);
			let t111: R<1>;
			let t112 = bits(&t107);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 16]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t115 = [0u32; 8];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t113[8 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
			} else {
				t111 = i9b718872bf565273(l, lid0, t107, t110, x4);
			}
			t108 = R([vbslq_u32(t107[0], t111[0], t108[0])]);
		}
		let t118: R<1> = R([vandq_u32(live[0], t108[0])]);
		{
			let t119: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x7[0])))]);
			x7 = R([vbslq_u32(t118[0], t119[0], x7[0])]);
		}
		let t120 = ix_on(live, t2);
		let t121 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t120, 88);
		let t122 = ix_on(live, t2);
		let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 88);
		let t124 = ix_on(live, t2);
		let t125 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t124, 88);
		let t126 = splat(4u32);
		let t127: R<1> = R([vaddq_u32(t126[0], x2[0])]);
		let t128: R<1>;
		let t129 = bits(&live);
		if t129.count_ones() <= 2 {
			let t130 = core::mem::transmute::<R<2>, [u32; 16]>(t123);
			let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t125);
			let t132 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
			let mut t133 = [0u32; 8];
			let mut t134 = t129;
			while t134 != 0 {
				let j = t134.trailing_zeros() as usize;
				t134 &= t134 - 1;
				let t135 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t130[8 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j]);
				t133[j] = t135;
			}
			t128 = core::mem::transmute::<[u32; 8], R<1>>(t133);
		} else {
			t128 = i5eb6b67aede8ef98(l, lid0, live, t123, t125, t127);
		}
		let t136: R<1> = R([t128[0]]);
		let t137 = t121 + cat_w(t136, Z1);
		x8 = lda_u32(t137, live);
		let t138 = ix_on(live, t2);
		let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 88);
		let t140: R<1>;
		let t141 = bits(&live);
		if t141.count_ones() <= 2 {
			let t142 = core::mem::transmute::<R<2>, [u32; 16]>(t139);
			let t143 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t144 = [0u32; 8];
			let mut t145 = t141;
			while t145 != 0 {
				let j = t145.trailing_zeros() as usize;
				t145 &= t145 - 1;
				let t146: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
				let t147 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t142[8 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t146, t143[j]);
				t144[j] = t147;
			}
			t140 = core::mem::transmute::<[u32; 8], R<1>>(t144);
		} else {
			t140 = i43f6c8d4c7fa56ef(l, lid0, live, t139, x0b.wrapping_add(40u64 as usize), x0i, x5);
		}
		x9 = t140;
		let t148 = splat(2147483648u32);
		let t149: R<1> = R([vandq_u32(x8[0], t148[0])]);
		let t150: R<1> = R([vcneq_u32(t149[0], t11[0])]);
		let t151: R<1> = R([vcneq_u32(x9[0], t40[0])]);
		let t152: R<1> = R([vandq_u32(t150[0], t151[0])]);
		let t153: R<1> = R([vandq_u32(live[0], t152[0])]);
		if any(&t153) {
			let t154 = ix_on(t153, t2);
			let t155 = ld_u64(x0b as *const u8, t154, 88);
			let t156: R<2>;
			let t157 = bits(&t153);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
				let t160 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let t161 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t162 = [0u32; 16];
				let mut t163 = t157;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88));
					let t165 = iea292f12d708543b(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t164, t159[j], t160[j], t161[j]);
					let t166: u64 = t165 as u64;
					t162[j] = t166 as u32;
					t162[8 + j] = (t166 >> 32) as u32;
				}
				t156 = core::mem::transmute::<[u32; 16], R<2>>(t162);
			} else {
				t156 = i19506c14fb56cc5f(l, lid0, t153, t155, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t153[0], t156[r], res[r])));
			live = R([vbicq_u32(live[0], t153[0])]);
		}
		if any(&live) {
			let t167 = ix_on(live, t2);
			let t168 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t167, 88);
			let t169: R<1>;
			let t170 = bits(&live);
			if t170.count_ones() <= 2 {
				let t171 = core::mem::transmute::<R<2>, [u32; 16]>(t168);
				let t172 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t173 = [0u32; 8];
				let mut t174 = t170;
				while t174 != 0 {
					let j = t174.trailing_zeros() as usize;
					t174 &= t174 - 1;
					let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t171[8 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8, t172[j]);
					t173[j] = t175;
				}
				t169 = core::mem::transmute::<[u32; 8], R<1>>(t173);
			} else {
				t169 = i4e7f85ed6c92bde8(l, lid0, live, t168, x4);
			}
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t179 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
				let t180 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t181 = [0u32; 8];
				let mut t182 = t177;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t178[j], t179[j], t180[j] as i32);
					t181[j] = t183;
				}
				t176 = core::mem::transmute::<[u32; 8], R<1>>(t181);
			} else {
				t176 = i5b54aea518ae52a9(l, lid0, live, x0b, x0i, x5, t169, x7);
			}
			x10 = t176;
			let t184 = ix_on(live, t2);
			let t185 = ld_u64(x0b as *const u8, t184, 88);
			let t186 = ix_on(live, t2);
			let t187 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t186, 88);
			let t188 = i9d6ac98d11af559a(l, lid0, live, t185, t187, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t188[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `member_kill`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55ebda528f1148a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t4, t0);
		let t8 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t7, 80);
		let t9: R<1>;
		let t10 = bits(&t4);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t9 = i802454d4e888592b(l, lid0, t4, t8);
		}
		let t15: R<1> = R([vaddq_u32(t9[0], x2[0])]);
		let t16: R<2>;
		let t17 = bits(&t4);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t20 = [0u32; 16];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 1u32);
				t20[j] = vgetq_lane_u32::<0>(t22[0]);
				t20[8 + j] = vgetq_lane_u32::<0>(t22[1]);
			}
			t16 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t23 = splat(1u32);
			t16 = i8662c43f4e55a1aa(l, lid0, t4, t6, t15, t23);
		}
		let t24: R<1> = R([t16[0]]);
		res = R([vbslq_u32(t4[0], t24[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t25 = ix_on(live, t0);
		let t26 = ld_u64(x1b as *const u8, t25, 80);
		let t27: R<1>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t31 = [0u32; 8];
			let mut t32 = t28;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j]);
				t31[j] = if t33 { u32::MAX } else { 0 };
			}
			t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
		} else {
			t27 = i2af5ae17bf97d19d(l, lid0, live, t26, x2);
		}
		let t34: R<1> = R([vmvnq_u32(t27[0])]);
		let t35: R<1> = R([vbicq_u32(live[0], t34[0])]);
		let mut t36: R<1> = t34;
		if any(&t35) {
			let t37 = ix_on(t35, t0);
			let t38 = ld_u64(x1b as *const u8, t37, 80);
			let t39: R<1>;
			let t40 = bits(&t35);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t43 = [0u32; 8];
				let mut t44 = t40;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j]);
					t43[j] = t45 as u32;
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t39 = i04388703f7e34912(l, lid0, t35, t38, x2);
			}
			let t46 = splat(0i32 as u32);
			let t47: R<1> = R([vcgeq_s32(vreinterpretq_s32_u32(t39[0]), vreinterpretq_s32_u32(t46[0]))]);
			t36 = R([vbslq_u32(t35[0], t47[0], t36[0])]);
		}
		let t48: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t49 = splat(4294967295u32);
			res = R([vbslq_u32(t48[0], t49[0], res[0])]);
			live = R([vbicq_u32(live[0], t48[0])]);
		}
		if any(&live) {
			let t50 = ix_on(live, t0);
			let t51 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t50, 80);
			let t52 = ix_on(live, t0);
			let t53 = ld_u64(x1b as *const u8, t52, 80);
			let t54 = ix_on(live, t0);
			let t55 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t54, 80);
			let t56 = i8892372932e0ca6b(l, lid0, live, x0, t51, t53, x2, t55);
			x4 = icf3cd075607373f6(l, lid0, live, t56.as_ptr() as *const u8, 0u32);
			let mut t57 = live;
			loop {
				let t58 = splat(4294967295u32);
				let t59: R<1> = R([vcneq_u32(x4[0], t58[0])]);
				t57 = R([vandq_u32(t57[0], t59[0])]);
				if !any(&t57) { break; }
				x5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x6 = 0u32;
				let mut t60 = t57;
				loop {
					let t61 = ix_on(t60, t0);
					let t62 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t61, 80);
					let t63 = splat(x6);
					let t64: R<1> = R([vcltq_u32(t63[0], t62[0])]);
					let t65: R<1> = R([vandq_u32(t64[0], x5[0])]);
					t60 = R([vandq_u32(t60[0], t65[0])]);
					if !any(&t60) { break; }
					let t66 = splat(x6);
					let t67 = i9a821bfbf336214e(l, lid0, t60, (t56.as_ptr() as *const u8).wrapping_add(16u64 as usize), 0u32, x4, t66);
					let t68 = ix_on(t60, t0);
					let t69 = ld_u64(x1b as *const u8, t68, 80);
					let t70: R<2>;
					let t71 = bits(&t60);
					if t71.count_ones() <= 2 {
						let t72 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
						let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t74 = [0u32; 16];
						let mut t75 = t71;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t72[8 + j] as u64) << 32 | t72[j] as u64) as usize as *const u8, t73[j], x6);
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t70 = core::mem::transmute::<[u32; 16], R<2>>(t74);
					} else {
						let t78 = splat(x6);
						t70 = ida10d64194e4ab8c(l, lid0, t60, t69, x2, t78);
					}
					let t79 = eq64(t67, t70);
					x5 = R([vbslq_u32(t60[0], t79[0], x5[0])]);
					let t80: R<1> = R([vandq_u32(t60[0], live[0])]);
					let t81 = x6;
					x6 = x6.wrapping_add(1u32);
				}
				let t82: R<1> = R([vandq_u32(t57[0], x5[0])]);
				{
					res = R([vbslq_u32(t82[0], x4[0], res[0])]);
					live = R([vbicq_u32(live[0], t82[0])]);
				}
				let t83: R<1> = R([vandq_u32(t57[0], live[0])]);
				x4 = icf3cd075607373f6(l, lid0, t83, t56.as_ptr() as *const u8, 0u32);
				t57 = R([vandq_u32(t57[0], live[0])]);
			}
			if any(&live) {
				let t84 = splat(4294967295u32);
				res = R([vbslq_u32(live[0], t84[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wv_claimant`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fa2fd1b32419f6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: u32, x10: u32) -> R<1> {
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = iota(x8);
	let t2 = splat(3u32);
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x6 as *const u8, t4, 1);
	let t6: R<1> = R([vshlq_u32(t5[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ia86fc9e79bc454af(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t11 = i1dfa2587f22159a6(l, lid0, t9, x1, x4, x6, t1, x9);
		}
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(t11[0], t16[0])]);
		t10 = R([vbslq_u32(t9[0], t17[0], t10[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(t18[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], t18[0])]);
	}
	if any(&live) {
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, x8.wrapping_add(j as u32), 0u32);
				t22[j] = t24;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			let t25 = splat64(x6 as usize as u64);
			let t26 = Z1;
			t20 = i5eb6b67aede8ef98(l, lid0, live, t25, t1, t26);
		}
		let t27 = ix_on(live, t20);
		let t28 = ld_u32(x6 as *const u8, t27, 1);
		let t29: R<1>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t28);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t31[j], x9);
				t32[j] = t34;
			}
			t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			let t36 = splat(x9);
			t29 = if5c1a8d9aa4812fb(l, lid0, live, t35, t28, t36);
		}
		x11 = t29;
		let t37: R<1>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let mut t39 = [0u32; 8];
			let mut t40 = t38;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i50321490c9300ff2(l, lid0, splat(u32::MAX), x1, x4, x6, x8.wrapping_add(j as u32), x9, x10);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t37 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			t37 = i3c9670dfa41a49a7(l, lid0, live, x1, x4, x6, t1, x9, x10);
		}
		x12 = iec255466a9c2387b(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, t1, x11, t37, x9, x10);
		let t42 = splat(4294967295u32);
		let t43: R<1> = R([vcneq_u32(x12[0], t42[0])]);
		let t44 = splat(4u32);
		let t45: R<1> = R([vmulq_u32(t44[0], x12[0])]);
		let t46 = Z1;
		let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vmulq_u32(t44[0], t47[0])]);
		let t49 = splat(384u32);
		let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
		let t51 = ix_on(live, t50);
		let t52 = ld_u32(x7 as *const u8, t51, 1);
		let t53 = iota(x8.wrapping_add(1u32));
		let t54: R<1> = R([vceqq_u32(t52[0], t53[0])]);
		let t55: R<1> = R([vandq_u32(t43[0], t54[0])]);
		let mut t56 = Z1;
		let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
		let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
		{
			t56 = R([vbslq_u32(t57[0], x12[0], t56[0])]);
		}
		{
			t56 = R([vbslq_u32(t58[0], t42[0], t56[0])]);
		}
		res = R([vbslq_u32(live[0], t56[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `sk_bucket`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55fab4fe745dd830(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

/// `cache_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5616f881f1d09f69(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = icdebbcf750390b4c(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = i6a300a9cb5326aca(l, lid0, live, x0);
	let t0 = if6c95a7c3fe7bfbf(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = i811c2976aac694ba(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `wv_ours`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i566f639857e32893(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2 as *const u8, t4, 1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		res = R([vbslq_u32(t8[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t9: R<1>;
		let t10 = bits(&live);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
				t11[j] = t13;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x2 as usize as u64);
			t9 = i5eb6b67aede8ef98(l, lid0, live, t14, t1, t2);
		}
		let t15 = ix_on(live, t9);
		let t16 = ld_u32(x2 as *const u8, t15, 1);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = iefafc038501827ae(l, lid0, splat(u32::MAX), x0, t19[j], x4);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x0 as usize as u64);
			let t24 = splat(x4);
			t17 = if5c1a8d9aa4812fb(l, lid0, live, t23, t16, t24);
		}
		x6 = t17;
		let mut t25 = splat(if x5 == 6u32 { u32::MAX } else { 0 });
		if !(((x5) == (6u32))) {
			let t26: R<1>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t29 = [0u32; 8];
				let mut t30 = t27;
				while t30 != 0 {
					let j = t30.trailing_zeros() as usize;
					t30 &= t30 - 1;
					let t31 = i5b939061065d5392(l, lid0, splat(u32::MAX), x0, t28[j]);
					t29[j] = t31;
				}
				t26 = core::mem::transmute::<[u32; 8], R<1>>(t29);
			} else {
				t26 = i31d1c5582f2ce772(l, lid0, live, x0, x6);
			}
			let t32 = splat(x5);
			t25 = R([vcneq_u32(t26[0], t32[0])]);
		}
		let t33: R<1> = R([vbicq_u32(live[0], t25[0])]);
		let mut t34: R<1> = t25;
		if any(&t33) {
			let t35: R<1>;
			let t36 = bits(&t33);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), 0u32);
					t37[j] = t39;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat64(x2 as usize as u64);
				t35 = i5eb6b67aede8ef98(l, lid0, t33, t40, t1, t2);
			}
			let t41 = ix_on(t33, t35);
			let t42 = ld_u32(x2 as *const u8, t41, 1);
			let t43: R<1>;
			let t44 = bits(&t33);
			if t44.count_ones() <= 2 {
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let mut t46 = [0u32; 8];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i797dc91b32de96ef(l, lid0, splat(u32::MAX), x0, x1, t45[j]);
					t46[j] = if t48 { u32::MAX } else { 0 };
				}
				t43 = core::mem::transmute::<[u32; 8], R<1>>(t46);
			} else {
				t43 = i0a1c084d47459951(l, lid0, t33, x0, x1, t42);
			}
			let t49: R<1> = R([vmvnq_u32(t43[0])]);
			t34 = R([vbslq_u32(t33[0], t49[0], t34[0])]);
		}
		let t50: R<1> = R([vandq_u32(live[0], t34[0])]);
		{
			res = R([vbslq_u32(t50[0], t6[0], res[0])]);
			live = R([vbicq_u32(live[0], t50[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], x6[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56788c3e8b5ece8f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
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
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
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
					let t15: R<1>;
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
						let t23 = i187f4dff89ab891d(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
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
								let t41 = i6564c6be76bafd7d(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i6564c6be76bafd7d(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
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

/// `wv_compare`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i567d57b89b0971a2(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = eq64(x1, x2);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = splat(1u32);
		let t5: R<1> = R([vceqq_u32(x0[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			let t7 = ne64(x1, x2);
			res = R([vbslq_u32(t6[0], t7[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t8 = splat(2u32);
			let t9: R<1> = R([vceqq_u32(x0[0], t8[0])]);
			let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
			{
				let t11 = lt64s(x1, x2);
				res = R([vbslq_u32(t10[0], t11[0], res[0])]);
				live = R([vbicq_u32(live[0], t10[0])]);
			}
			if any(&live) {
				let t12 = splat(3u32);
				let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
				let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
				{
					let t15 = ge64s(x2, x1);
					res = R([vbslq_u32(t14[0], t15[0], res[0])]);
					live = R([vbicq_u32(live[0], t14[0])]);
				}
				if any(&live) {
					let t16 = splat(4u32);
					let t17: R<1> = R([vceqq_u32(x0[0], t16[0])]);
					let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
					{
						let t19 = lt64s(x2, x1);
						res = R([vbslq_u32(t18[0], t19[0], res[0])]);
						live = R([vbicq_u32(live[0], t18[0])]);
					}
					if any(&live) {
						let t20 = ge64s(x1, x2);
						res = R([vbslq_u32(live[0], t20[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `stats_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56dd51b4131eaad8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 112] {
	let mut x2 = [0u8; 112];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 112] = [0u8; 112];
	if !any(&live) { return res; }
	x3 = icc6aaa53443cdadb(l, lid0, live, x0);
	let t0 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 72); }
	let t1 = i5d1e6755a9f85b05(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = i5f24ed675e925d7d(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = i089732c819d78a5d(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iae1f517d99912b43(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 112]).read_unaligned();
	return res;
}

/// `ch_arg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56fd48f299ad019e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	let t0 = i0bb36eb2c6e11139(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	x7 = icf3cd075607373f6(l, lid0, live, t0.as_ptr() as *const u8, 0u32);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vcneq_u32(x7[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat64(a1 as usize as u64);
		let t5 = splat(a0);
		let t6 = splat(2u32);
		let t7 = ie66e47c31f67939d(l, lid0, t1, t4, t5, x7, t6);
		let t8 = eq64(t7, x3);
		let t9: R<1> = R([vandq_u32(t1[0], t8[0])]);
		let mut t10: R<1> = t8;
		if any(&t9) {
			let t11 = splat(3u32);
			let t12 = ie66e47c31f67939d(l, lid0, t9, t4, t5, x7, t11);
			let t13 = eq64(t12, x4);
			t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
		}
		let t14: R<1> = R([vandq_u32(t1[0], t10[0])]);
		let mut t15: R<1> = t10;
		if any(&t14) {
			let t16 = splat(4u32);
			let t17 = ie66e47c31f67939d(l, lid0, t14, t4, t5, x7, t16);
			let t18: R<1> = R([x5[0]]);
			let t19 = eq64(t17, cat_w(t18, Z1));
			t15 = R([vbslq_u32(t14[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vandq_u32(t1[0], t15[0])]);
		if any(&t20) {
			let t21 = splat(5u32);
			let t22 = ie66e47c31f67939d(l, lid0, t20, t4, t5, x7, t21);
			let t23: R<1> = R([t22[0]]);
			res = R([vbslq_u32(t20[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t24: R<1> = R([vandq_u32(t1[0], live[0])]);
		x7 = icf3cd075607373f6(l, lid0, t24, t0.as_ptr() as *const u8, 0u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `runs_keys`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57147dbb4485bbdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(616u64);
	let t1 = lda_u64(t0, live);
	res = x0 + t1;
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5718bfe1b5c8a0ec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if08c45f306bdab5c(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `sk_rank_put`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5762d2261d77eb42(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i39a4a961c3a90a2e(l, lid0, live, x1);
	let t0 = i3baf8410a39a5cfd(l, lid0, live, x3);
	let t1 = i1b82f67f19904546(l, lid0, live, x3);
	let t2 = i02c133942fbd0384(l, lid0, live, t0, t1);
	(x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add(51536usize).wrapping_add((t2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x2 as u32));
}

/// `k0_docs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57debe07090db760(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = i23fa898e87babca6(l, lid0, live, arg0, (x1 as *const u64).read_unaligned() as u32);
	return res;
}

/// `wv_present`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i585cc66c17932ddc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<1>, x5: R<1>, x6: R<1>, x7: R<1>) -> R<1> {
	let mut x11: [R<2>; 16] = [Z2; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z1; 4];
	let mut x9 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i5fc9e3d704c246fd(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = R([vsubq_u32(t0[0], t1[0])]);
	x9 = i9d6ac98d11af559a(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t4, 88);
	let t6: R<1> = R([t5[0]]);
	let t7 = lt64s(cat_w(t6, Z1), x9);
	let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t9[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11: R<1>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iaa91abd5026983eb(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t11 = i100cc1eab74b242c(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t16, 88);
		let t18: R<1> = R([t17[0]]);
		let t19 = eq64(x9, cat_w(t18, Z1));
		x10 = R([vandq_u32(t11[0], t19[0])]);
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22: R<1> = R([vcltq_u32(t21[0], x8[0])]);
			t20 = R([vandq_u32(t20[0], t22[0])]);
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = i9d6ac98d11af559a(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = R(core::array::from_fn(|r| vbslq_u32(t20[0], t24[r], x11[t25][r])));
			let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = ibc725f20ee8f56b6(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z1;
		let t29: R<1> = R([vceqq_u32(x13[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t30[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33: R<1> = R([vandq_u32(x13[0], t32[0])]);
			let t34: R<1> = R([vcneq_u32(t33[0], t28[0])]);
			let t35: R<1> = R([vandq_u32(live[0], t34[0])]);
			{
				let t36: R<1> = R([vmvnq_u32(x10[0])]);
				res = R([vbslq_u32(t35[0], t36[0], res[0])]);
				live = R([vbicq_u32(live[0], t35[0])]);
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38: R<1> = R([vandq_u32(x13[0], t37[0])]);
				x14 = R([vsubq_u32(t38[0], t1[0])]);
				let t39: R<1> = R([vandq_u32(live[0], x7[0])]);
				let mut t40: R<1> = x7;
				if any(&t39) {
					let t41: R<1>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t44 = [0u32; 8];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i652e6620f433241a(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t43[j]);
							t44[j] = t46;
						}
						t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
					} else {
						t41 = i9f7bdbe58f46332b(l, lid0, t39, x2b, x2i, x4);
					}
					let t47: R<1> = R([vcgeq_u32(x14[0], t41[0])]);
					t40 = R([vbslq_u32(t39[0], t47[0], t40[0])]);
				}
				let t48: R<1> = R([vandq_u32(live[0], t40[0])]);
				let mut t49: R<1> = t40;
				if any(&t48) {
					let t50: R<1>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t53 = [0u32; 8];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i3e0b48153e3edc2e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t52[j]);
							t53[j] = t55;
						}
						t50 = core::mem::transmute::<[u32; 8], R<1>>(t53);
					} else {
						t50 = i96b5d874534095ab(l, lid0, t48, x2b, x2i, x4);
					}
					let t56: R<1> = R([vcltq_u32(x14[0], t50[0])]);
					t49 = R([vbslq_u32(t48[0], t56[0], t49[0])]);
				}
				let t57: R<1> = R([vandq_u32(live[0], t49[0])]);
				let mut t58: R<1> = t49;
				if any(&t57) {
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 8];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7f5df7cfa7757c6e(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = core::mem::transmute::<[u32; 8], R<1>>(t61);
					} else {
						t59 = iadb7f030fcd238ef(l, lid0, t57, x2b, x2i);
					}
					let t64: R<1> = R([vbicq_u32(t57[0], t59[0])]);
					let mut t65: R<1> = t59;
					if any(&t64) {
						let t66: R<2>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
							let t69 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let mut t70 = [0u32; 16];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(88)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[8 + j] = (t73 >> 32) as u32;
							}
							t66 = core::mem::transmute::<[u32; 16], R<2>>(t70);
						} else {
							t66 = i102499986f683236(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<1>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t66);
							let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
						} else {
							t74 = i1c16358baa90b734(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t74[0]), vreinterpretq_s32_u32(t81[0]))]);
						t65 = R([vbslq_u32(t64[0], t82[0], t65[0])]);
					}
					t58 = R([vbslq_u32(t57[0], t65[0], t58[0])]);
				}
				res = R([vbslq_u32(live[0], t58[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `probe_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58659f4fab526a22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let mut t2 = Z1;
		let mut t3 = t0;
		loop {
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = R([vandq_u32(t3[0], t5[0])]);
			if !any(&t3) { break; }
			let mut t6 = Z1;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = R([vaddq_u32(t7[0], x1[0])]);
			let t8 = splat(4u32);
			let t9: R<1> = R([vmulq_u32(t8[0], x1[0])]);
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = idfc4a587615c9eb8(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(t3[0], t17[0])]);
			if any(&t18) {
				t6 = R([vorrq_u32(t6[0], t18[0])]);
			}
			let t19: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
			if any(&t19) {
				let t20 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t21 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t22 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t23 = i38c2d08b0ae806f5(l, lid0, t19, t20, t21, t22, x0.wrapping_add(16usize), x2);
				let t24: R<1> = R([vandq_u32(t19[0], t23[0])]);
				if any(&t24) {
					let t25: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					id89a55d56a59255f(l, lid0, t24, t25, 1u32);
					res = R([vbslq_u32(t24[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t24[0])]);
				}
				let t26: R<1> = R([vbicq_u32(vandq_u32(t19[0], live[0]), t6[0])]);
				if any(&t26) {
					let t27: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i79a4f6a8f7e73c5f(l, lid0, t26, t27, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t28: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t28) {
			let mut t29 = t28;
			loop {
				let t30 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let mut t31 = Z1;
				let t32: R<1>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
					} else {
						let t38 = i865fa900732b7e2f(l, lid0, t29, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t33 = splat(t38);
					}
					t32 = t33;
				} else {
					let t39: R<1>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t40: R<1>;
						let t41 = bits(&t29);
						if t41.count_ones() <= 2 {
							let mut t42 = [0u32; 8];
							let mut t43 = t41;
							while t43 != 0 {
								let j = t43.trailing_zeros() as usize;
								t43 &= t43 - 1;
								let t44 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t42[j] = t44;
							}
							t40 = core::mem::transmute::<[u32; 8], R<1>>(t42);
						} else {
							let t45 = i46bbd718f10b34e1(l, lid0, t29, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t40 = splat(t45);
						}
						t39 = t40;
					} else {
						let t46: R<1>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t47: R<2>;
							let t48 = bits(&t29);
							if t48.count_ones() <= 2 {
								let mut t49 = [0u32; 16];
								let mut t50 = t48;
								while t50 != 0 {
									let j = t50.trailing_zeros() as usize;
									t50 &= t50 - 1;
									let t51: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t52 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), t51, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t53: u64 = t52 as u64;
									t49[j] = t53 as u32;
									t49[8 + j] = (t53 >> 32) as u32;
								}
								t47 = core::mem::transmute::<[u32; 16], R<2>>(t49);
							} else {
								let t54: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t55 = i69b7e33750a67faf(l, lid0, t29, t54, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t47 = splat64(t55 as u64);
							}
							let t56: R<1> = R([t47[0]]);
							let t57 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t46 = R([vaddq_u32(t57[0], t56[0])]);
						} else {
							t46 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t39 = t46;
					}
					t32 = t39;
				}
				x3 = t32;
				let t58 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t29) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t59 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t60: R<1> = R([vcltq_u32(x3[0], t59[0])]);
				let t61 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t62: R<1> = R([vcgeq_u32(x3[0], t61[0])]);
				let t63: R<1> = R([vorrq_u32(t60[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(t29[0], t63[0])]);
				if any(&t64) {
					t31 = R([vorrq_u32(t31[0], t64[0])]);
				}
				let t65: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
				if any(&t65) {
					let mut t66 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t67 = splat64(x0 as usize as u64);
						let t68 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t69 = idfc4a587615c9eb8(l, lid0, t65, t67, x0.wrapping_add(16usize), x3, t68);
						let t70 = splat(0i32 as u32);
						t66 = R([vcneq_u32(t69[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t65[0], t66[0])]);
					if any(&t71) {
						if any(&t71) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t31 = R([vorrq_u32(t31[0], t71[0])]);
					}
					let t72: R<1> = R([vbicq_u32(vandq_u32(t65[0], live[0]), t31[0])]);
					if any(&t72) {
						let t73 = splat64(x0 as usize as u64);
						let t74 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t75 = idfc4a587615c9eb8(l, lid0, t72, t73, x0.wrapping_add(16usize), x3, t74);
						let t76 = splat(0i32 as u32);
						let t77: R<1> = R([vcneq_u32(t75[0], t76[0])]);
						let t78: R<1> = R([vandq_u32(t72[0], t77[0])]);
						if any(&t78) {
							let t79: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							id89a55d56a59255f(l, lid0, t78, t79, 1u32);
							t31 = R([vorrq_u32(t31[0], t78[0])]);
						}
						let t80: R<1> = R([vbicq_u32(vandq_u32(t72[0], live[0]), t31[0])]);
						if any(&t80) {
							let t81 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t82 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t83 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t84 = i38c2d08b0ae806f5(l, lid0, t80, t81, t82, t83, x0.wrapping_add(16usize), x3);
							let t85: R<1> = R([vandq_u32(t80[0], t84[0])]);
							if any(&t85) {
								let t86: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								id89a55d56a59255f(l, lid0, t85, t86, 1u32);
								res = R([vbslq_u32(t85[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t85[0])]);
							}
							let t87: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t31[0])]);
							if any(&t87) {
								let t88: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i79a4f6a8f7e73c5f(l, lid0, t87, t88, 1u32);
							}
						}
					}
				}
				t29 = R([vandq_u32(t29[0], live[0])]);
			}
			let t89: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t2[0])]);
			if any(&t89) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t90 = splat(4294967295u32);
					res = R([vbslq_u32(t89[0], t90[0], res[0])]);
					live = R([vbicq_u32(live[0], t89[0])]);
				}
				let t91: R<1> = R([vbicq_u32(vandq_u32(t89[0], live[0]), t2[0])]);
				if any(&t91) {
					i8ca92eecdd98b43a(l, lid0, t91, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t92: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `consolidate_xpasses_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5895cd07f1db5f4e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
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
						let t7: R<1>;
						let t8 = bits(&live);
						let mut t9 = [0u32; 8];
						let mut t10 = t8;
						while t10 != 0 {
							let j = t10.trailing_zeros() as usize;
							t10 &= t10 - 1;
							let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
							t9[j] = if t11 { u32::MAX } else { 0 };
						}
						t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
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
					let t15: R<1>;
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
						let t23 = ia8dc7c4b583ee7d8(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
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
								let t41 = ib3c0f76c4a5458d5(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = ib3c0f76c4a5458d5(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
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

/// `clif_f16_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i590e6daa4d10d7b8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = id5fca817e27ac488(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x2[0], t2[0])]);
	let t4 = id54357cdfcf8d192(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = R([t4[0]]);
	x4 = ibec2856a1e328437(l, lid0, live, x0, x1, 76u32);
	let t5: R<1> = R([vcltq_u32(x3[0], x4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x3[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7: R<2>;
		let t8 = bits(&live);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
		let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
		let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
		let mut t12 = [0u32; 16];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = ibda2be0d5585d43e(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[8 + j] = (t15 >> 32) as u32;
		}
		t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		x5 = R([t7[0]]);
		let t16: R<1> = R([vsubq_u32(x3[0], x4[0])]);
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t20 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 80u32);
				t21[j] = t23;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			t17 = ibec2856a1e328437(l, lid0, live, x0, x1, 80u32);
		}
		let t24: R<1> = R([vmulq_u32(t16[0], t17[0])]);
		let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x5[0])]);
		res = R([vbslq_u32(live[0], t26[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_clz64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5923df5ac12442c6(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = ((x0 as u64).leading_zeros() as u64) as u32;
	return res;
}

/// `ch_negates_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5964bd03f8a12d12(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((1200u32.wrapping_add(16u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x6 = x5.wrapping_add(48u32);
	x7 = 0u32;
	x8 = (x0.wrapping_add((x5.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x7 < x8) { break; }
		x9 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t1: bool = (x10.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
		if t1 {
			t1 = (x10 & 255u32) == 255u32;
		}
		let mut t2: bool = t1;
		if t2 {
			let mut t3: bool = x9 == x4;
			if !t3 {
				t3 = i64636761eb6ea6c8(l, lid0, live, x0, x1, x2, x9, x4);
			}
			t2 = t3;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		x6 = x6.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x6.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t4 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `cand_id`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i598a345f698ad719(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 8];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = ie947304c4660281b(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_add_at`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59b920adabc577b8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i134b55065fae8a2a(l, lid0, live, x0, x1b, x1i);
	let t1 = splat(x2);
	res = i71bb1b75f391f696(l, lid0, live, t0, t1);
	return res;
}

/// `enc_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c15114f03ac938(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0u32;
		return res;
	}
	x3 = 0i32 != 0;
	x4 = 0u32;
	loop {
		let t0: u32;
		if ((x1) < (8u32)) {
			t0 = x1;
		} else {
			t0 = 8u32;
		}
		if !(x4 < t0) { break; }
		let mut t1: bool = x3;
		if !t1 {
			t1 = ((x0.wrapping_add((48u32.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32) == x2;
		}
		x3 = t1;
		let t2 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t3: u32;
	if !(x3) {
		t3 = 2u32;
	} else {
		let t4: u32;
		if (((((x0.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (0u32)) {
			t4 = 1u32;
		} else {
			t4 = 0u32;
		}
		t3 = t4;
	}
	res = t3;
	return res;
}

/// `wv_terms_from`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cd80ad08d379e9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `clif_rel_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59cdcb0c9f4abee9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x2 = 0u32;
	x2 = x1;
	x3 = x2.wrapping_add(40u32);
	x4 = i3475f7f6d2f9e02d(l, lid0, live, x0, x3);
	res = x4;
	return res;
}

/// `sha_block`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dc9adfdeb03ac8(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5 = [0u8; 256];
	let mut x6: [R<1>; 64] = [Z1; 64];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x24: u32 = 0;
	let [mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29] = [Z1; 15];
	let mut live = splat(u32::MAX);
	if true { core::ptr::write_bytes((x5.as_mut_ptr() as *const u8) as *mut u8, 0, 256); }
	((x5.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(1116352408u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(1899447441u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(3049323471u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(3921009573u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u32).write_unaligned(961987163u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u32).write_unaligned(1508970993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u32).write_unaligned(2453635748u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u32).write_unaligned(2870763221u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u32).write_unaligned(3624381080u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(36) as *mut u32).write_unaligned(310598401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(40) as *mut u32).write_unaligned(607225278u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(44) as *mut u32).write_unaligned(1426881987u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(48) as *mut u32).write_unaligned(1925078388u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(52) as *mut u32).write_unaligned(2162078206u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(56) as *mut u32).write_unaligned(2614888103u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(60) as *mut u32).write_unaligned(3248222580u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u32).write_unaligned(3835390401u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(68) as *mut u32).write_unaligned(4022224774u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(72) as *mut u32).write_unaligned(264347078u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(76) as *mut u32).write_unaligned(604807628u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(80) as *mut u32).write_unaligned(770255983u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(84) as *mut u32).write_unaligned(1249150122u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(88) as *mut u32).write_unaligned(1555081692u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(92) as *mut u32).write_unaligned(1996064986u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(96) as *mut u32).write_unaligned(2554220882u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(100) as *mut u32).write_unaligned(2821834349u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(104) as *mut u32).write_unaligned(2952996808u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(108) as *mut u32).write_unaligned(3210313671u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(112) as *mut u32).write_unaligned(3336571891u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(116) as *mut u32).write_unaligned(3584528711u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(120) as *mut u32).write_unaligned(113926993u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(124) as *mut u32).write_unaligned(338241895u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u32).write_unaligned(666307205u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u32).write_unaligned(773529912u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(136) as *mut u32).write_unaligned(1294757372u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(140) as *mut u32).write_unaligned(1396182291u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(144) as *mut u32).write_unaligned(1695183700u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(148) as *mut u32).write_unaligned(1986661051u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(152) as *mut u32).write_unaligned(2177026350u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(156) as *mut u32).write_unaligned(2456956037u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(160) as *mut u32).write_unaligned(2730485921u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(164) as *mut u32).write_unaligned(2820302411u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(168) as *mut u32).write_unaligned(3259730800u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(172) as *mut u32).write_unaligned(3345764771u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(176) as *mut u32).write_unaligned(3516065817u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(180) as *mut u32).write_unaligned(3600352804u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(184) as *mut u32).write_unaligned(4094571909u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(188) as *mut u32).write_unaligned(275423344u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(192) as *mut u32).write_unaligned(430227734u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(196) as *mut u32).write_unaligned(506948616u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(200) as *mut u32).write_unaligned(659060556u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(204) as *mut u32).write_unaligned(883997877u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(208) as *mut u32).write_unaligned(958139571u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(212) as *mut u32).write_unaligned(1322822218u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(216) as *mut u32).write_unaligned(1537002063u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(220) as *mut u32).write_unaligned(1747873779u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(224) as *mut u32).write_unaligned(1955562222u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(228) as *mut u32).write_unaligned(2024104815u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(232) as *mut u32).write_unaligned(2227730452u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(236) as *mut u32).write_unaligned(2361852424u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(240) as *mut u32).write_unaligned(2428436474u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(244) as *mut u32).write_unaligned(2756734187u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(248) as *mut u32).write_unaligned(3204031479u32);
	((x5.as_mut_ptr() as *const u8).wrapping_add(252) as *mut u32).write_unaligned(3329325298u32);
	x7 = 0u32;
	loop {
		if !(x7 < 16u32) { break; }
		x8 = 0u32;
		x9 = 0u32;
		loop {
			if !(x9 < 4u32) { break; }
			x10 = 64u32.wrapping_mul(x4).wrapping_add(4u32.wrapping_mul(x7)).wrapping_add(x9);
			if ((x10) < (x3)) {
				x11 = (x1.wrapping_add((x2.wrapping_add(x10) as u64) as usize) as *const u8).read_unaligned() as u32;
			} else {
				if ((x10) == (x3)) {
					x11 = 128u32;
				} else {
					x11 = 0u32;
				}
			}
			x8 = x8.wrapping_shl(8u32 as u32) | x11;
			let t0 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t1 = (x7 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(x8);
		x6[t1] = t2;
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x12 = x3.wrapping_add(9u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
	if (((x4).wrapping_add(1u32)) == (x12)) {
		let t4 = 14u64.wrapping_mul(4u64) as usize / 4;
		let t5 = splat(x3.wrapping_shr(29u32 as u32));
		x6[t4] = t5;
		let t6 = 15u64.wrapping_mul(4u64) as usize / 4;
		let t7 = splat(x3.wrapping_shl(3u32 as u32));
		x6[t6] = t7;
	}
	x13 = 16u32;
	loop {
		if !(x13 < 64u32) { break; }
		let t8 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t9 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t8], 7u32);
		let t10 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t11 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t10], 18u32);
		let t12: R<1> = R([veorq_u32(t9[0], t11[0])]);
		let t13 = (x13.wrapping_sub(15u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t14: R<1> = R([vshlq_u32(x6[t13][0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
		x14 = R([veorq_u32(t12[0], t14[0])]);
		let t15 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t15], 17u32);
		let t17 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t18 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x6[t17], 19u32);
		let t19: R<1> = R([veorq_u32(t16[0], t18[0])]);
		let t20 = (x13.wrapping_sub(2u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t21: R<1> = R([vshlq_u32(x6[t20][0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
		x15 = R([veorq_u32(t19[0], t21[0])]);
		let t22 = (x13.wrapping_sub(16u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t23: R<1> = R([vaddq_u32(x6[t22][0], x14[0])]);
		let t24 = (x13.wrapping_sub(7u32) as u64).wrapping_mul(4u64) as usize / 4;
		let t25: R<1> = R([vaddq_u32(t23[0], x6[t24][0])]);
		let t26: R<1> = R([vaddq_u32(t25[0], x15[0])]);
		let t27 = (x13 as u64).wrapping_mul(4u64) as usize / 4;
		x6[t27] = t26;
		let t28 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	x16 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x21 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x22 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x23 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x24 = 0u32;
	loop {
		if !(x24 < 64u32) { break; }
		let t29 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 6u32);
		let t30 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 11u32);
		let t31: R<1> = R([veorq_u32(t29[0], t30[0])]);
		let t32 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x20, 25u32);
		x25 = R([veorq_u32(t31[0], t32[0])]);
		let t33: R<1> = R([vandq_u32(x20[0], x21[0])]);
		let t34: R<1> = R([vmvnq_u32(x20[0])]);
		let t35: R<1> = R([vandq_u32(t34[0], x22[0])]);
		x26 = R([veorq_u32(t33[0], t35[0])]);
		let t36: R<1> = R([vaddq_u32(x23[0], x25[0])]);
		let t37: R<1> = R([vaddq_u32(t36[0], x26[0])]);
		let t38 = splat(((x5.as_mut_ptr() as *const u8).wrapping_add((x24 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t39: R<1> = R([vaddq_u32(t37[0], t38[0])]);
		let t40 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x27 = R([vaddq_u32(t39[0], x6[t40][0])]);
		let t41 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 2u32);
		let t42 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 13u32);
		let t43: R<1> = R([veorq_u32(t41[0], t42[0])]);
		let t44 = i3e781e8730a8d263(l, lid0, splat(u32::MAX), x16, 22u32);
		x28 = R([veorq_u32(t43[0], t44[0])]);
		let t45: R<1> = R([vandq_u32(x16[0], x17[0])]);
		let t46: R<1> = R([vandq_u32(x16[0], x18[0])]);
		let t47: R<1> = R([veorq_u32(t45[0], t46[0])]);
		let t48: R<1> = R([vandq_u32(x17[0], x18[0])]);
		x29 = R([veorq_u32(t47[0], t48[0])]);
		x23 = x22;
		x22 = x21;
		x21 = x20;
		x20 = R([vaddq_u32(x19[0], x27[0])]);
		x19 = x18;
		x18 = x17;
		x17 = x16;
		let t49: R<1> = R([vaddq_u32(x27[0], x28[0])]);
		x16 = R([vaddq_u32(t49[0], x29[0])]);
		let t50 = x24;
		x24 = x24.wrapping_add(1u32);
	}
	let t51 = splat((x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t52: R<1> = R([vaddq_u32(t51[0], x16[0])]);
	(x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t52[0]));
	let t53 = splat((x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t54: R<1> = R([vaddq_u32(t53[0], x17[0])]);
	(x0.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t54[0]));
	let t55 = splat((x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t56: R<1> = R([vaddq_u32(t55[0], x18[0])]);
	(x0.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t56[0]));
	let t57 = splat((x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t58: R<1> = R([vaddq_u32(t57[0], x19[0])]);
	(x0.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t58[0]));
	let t59 = splat((x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t60: R<1> = R([vaddq_u32(t59[0], x20[0])]);
	(x0.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t60[0]));
	let t61 = splat((x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t62: R<1> = R([vaddq_u32(t61[0], x21[0])]);
	(x0.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t62[0]));
	let t63 = splat((x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t64: R<1> = R([vaddq_u32(t63[0], x22[0])]);
	(x0.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t64[0]));
	let t65 = splat((x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t66: R<1> = R([vaddq_u32(t65[0], x23[0])]);
	(x0.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<7>(t66[0]));
}

/// `sk_page_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59dd0bb06de017a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: i64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = x1.wrapping_sub((x0.wrapping_add(24usize) as *const i64).read_unaligned());
	let mut t0: bool = x1 >= (x0.wrapping_add(24usize) as *const i64).read_unaligned();
	if t0 {
		t0 = x2 >= 0i64;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = x2 < 4096i64;
	}
	let t2: u32;
	if t1 {
		t2 = x2 as u32;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `wv_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59f27088b8cc8d38(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = if5c1a8d9aa4812fb(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = ie3f59bb709e17b41(l, lid0, live, t6, x7);
	let t8 = i432ee795c44c84ee(l, lid0, live, t7);
	let t9: R<1> = R([vmvnq_u32(t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = ie3f59bb709e17b41(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
			} else {
				t24 = ie87b9e27d1fb4d24(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i8b008846a4031683(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40: R<1> = R([vaddq_u32(t32[0], t39[0])]);
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = R([vbslq_u32(t31[0], t42[0], x8[0])]);
			}
			let t43: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id5731f759ce68c43(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = i5fc9e3d704c246fd(l, lid0, t59, t67, x9, 4u32);
					}
					let t68: R<1> = R([vceqq_u32(t61[0], t23[0])]);
					t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
				}
				let t69: R<1> = R([vandq_u32(t43[0], t60[0])]);
				{
					let t70 = splat(4294967293u32);
					res = R([vbslq_u32(t69[0], t70[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t43[0], live[0])]);
				if any(&t71) {
					let t72: R<1>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = i5fc9e3d704c246fd(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = R([vbslq_u32(t71[0], t72[0], x8[0])]);
				}
			}
			if any(&live) {
				let t79: R<1> = R([vceqq_u32(x8[0], t23[0])]);
				let t80: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
				let t81 = splat(x5);
				let t82: R<1> = R([vcneq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vorrq_u32(t79[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				{
					res = R([vbslq_u32(t84[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t85: R<1> = R([vcneq_u32(x9[0], t23[0])]);
					let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
					let mut t87: R<1> = t85;
					if any(&t86) {
						let t88: R<1>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 8], R<1>>(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ie8d2e14df6c802c5(l, lid0, t86, t94, x7);
						}
						t87 = R([vbslq_u32(t86[0], t88[0], t87[0])]);
					}
					let t95: R<1> = R([vandq_u32(live[0], t87[0])]);
					if any(&t95) {
						let t96: R<1>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 8], R<1>>(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = i5fc9e3d704c246fd(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103: R<1> = R([vceqq_u32(x10[0], t23[0])]);
						let mut t104 = Z1;
						let t105: R<1> = R([vandq_u32(t95[0], t103[0])]);
						let t106: R<1> = R([vbicq_u32(t95[0], t103[0])]);
						{
							t104 = R([vbslq_u32(t105[0], t23[0], t104[0])]);
						}
						if any(&t106) {
							let t107: R<1>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = i5fc9e3d704c246fd(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = R([vbslq_u32(t106[0], t107[0], t104[0])]);
						}
						x11 = t104;
						let t114: R<1> = R([vceqq_u32(x11[0], t23[0])]);
						let t115: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
						let t116 = splat(x5);
						let t117: R<1> = R([vcneq_u32(t115[0], t116[0])]);
						let t118: R<1> = R([vorrq_u32(t114[0], t117[0])]);
						let t119: R<1> = R([vandq_u32(t95[0], t118[0])]);
						{
							let t120 = splat(4294967292u32);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
					if any(&live) {
						let t121: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
						res = R([vbslq_u32(live[0], t121[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a57ff17ddeab67d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = lt64s(x0, x2);
	let t1 = eq64(x0, x2);
	let t2 = lt64s(x1, x3);
	let t3: R<1> = R([vandq_u32(t1[0], t2[0])]);
	res = R([vorrq_u32(t0[0], t3[0])]);
	return res;
}

/// `ukl_min`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a8e63d4f8652547(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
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

/// `merge_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a94bb9660a7809d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `sk_reg`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aa00a19c3fbfef0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = shr64(x0, 56u64 as u32);
	res = R([t0[0]]);
	return res;
}

/// `anti_rows_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ab82918471c4d7d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg2.wrapping_add(0usize) as *const u64).read_unaligned() as u32);
			i8173ce7b6f0c2fdd(l, lid0, live, t11, t12);
			let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t14 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t13, (t14.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `wv_hole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac83b123c673d8f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) {
	let mut x4: u32 = 0;
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = k;
	if !any(&live) { return; }
	x2 = if5adf496533b22be(l, lid0, live, x0);
	let t0 = Z1;
	x3 = i5eb6b67aede8ef98(l, lid0, live, x0, x1, t0);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3: R<1> = R([vcltq_u32(t2[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = 4294967295u32;
		} else {
			t4 = 0u32;
		}
		let t5 = splat(4u32.wrapping_mul(x4));
		let t6: R<1> = R([vaddq_u32(x3[0], t5[0])]);
		let t7: R<1> = R([t6[0]]);
		let t8 = x0 + cat_w(t7, Z1);
		let t9 = splat(t4);
		sta_u32(t8, t1, t9);
		let t10: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
	}
}

/// `sk_varint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ad7abb50c6bcaf2(l: &Launch, lid0: u32, x0: *const u8) -> u64 {
	let mut x1: u64 = 0;
	let mut x2: u32 = 0;
	let mut x3: u8 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x1 = 0u64;
	x2 = 0u32;
	't0: loop {
		if !(x2 < 64u32) { break; }
		x3 = i0f21845251b93e01(l, lid0, x0);
		x1 = x1 | (((x3 as u32) & 127u32) as u64).wrapping_shl((x2 as u64) as u32);
		if ((((((x3) as u32)) & (128u32))) == (0u32)) {
			res = x1;
			return res;
		}
		x2 = x2.wrapping_add(7u32);
	}
	(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
	res = 0u64;
	return res;
}

/// `enc_for_reads`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5adaee2aacec7037(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z1; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let t1: R<1> = R([x1[0]]);
	let t2 = ge64(splat64(x3), cat_w(t1, Z1));
	let t3: R<1> = R([vandq_u32(vdupq_n_u32(if x3 >= 2u64 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let t5 = if701eb9e5f1a40d5(l, lid0, live, t0.as_ptr(), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
		let t8 = ix_on(live, t6);
		x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
		let t9 = ix_on(live, t6);
		x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
		let t10 = ix_on(live, t6);
		x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
		let t11 = ix_on(live, t6);
		x4_16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
		let t12 = ix_on(live, t6);
		x4_20 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t12, 64);
		let t13 = ix_on(live, t6);
		x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
		let t14 = ix_on(live, t6);
		x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
		let t15 = ix_on(live, t6);
		x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
		let t16 = ix_on(live, t6);
		x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
		let t17 = ix_on(live, t6);
		x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
		let t18 = ix_on(live, t6);
		x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
		let t19 = ix_on(live, t6);
		x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
		let t20 = ix_on(live, t6);
		x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
		let t21 = ix_on(live, t6);
		x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
		let t22 = ix_on(live, t6);
		x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
		let t23 = splat(5u32);
		let t24: R<1> = R([vceqq_u32(x4_0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t24[0], live[0])]);
		if any(&t25) {
			let mut t26 = [[0u8; 64]; 8];
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
			let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
			let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
			let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x4_28);
			let t35 = core::mem::transmute::<R<1>, [u32; 8]>(x4_32);
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4_36);
			let t37 = core::mem::transmute::<R<1>, [u32; 8]>(x4_40);
			let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x4_44);
			let t39 = core::mem::transmute::<R<1>, [u32; 8]>(x4_48);
			let t40 = core::mem::transmute::<R<1>, [u32; 8]>(x4_52);
			let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x4_56);
			let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x4_60);
			for j in 0..8 { (t26[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t27[j]); (t26[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t28[j]); (t26[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t29[j]); (t26[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t30[j]); (t26[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t31[j]); (t26[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t32[j]); (t26[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t33[j]); (t26[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t34[j]); (t26[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t35[j]); (t26[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t36[j]); (t26[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t37[j]); (t26[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t38[j]); (t26[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t39[j]); (t26[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t40[j]); (t26[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t41[j]); (t26[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t42[j]); }
			for j in 0..8 { { res[j] = (((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			return res;
		}
	}
	let t43 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	for j in 0..8 { { res[j] = (t43.as_ptr() as *const [u8; 64]).read_unaligned(); } }
	return res;
}

