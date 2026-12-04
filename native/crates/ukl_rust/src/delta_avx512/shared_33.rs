//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_xvalue`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac67e24ee3302269(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<2> {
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
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 112);
	let t5 = ix_on(live, t2);
	let t6 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t5, 112);
	let t7 = ix_on(live, t2);
	let t8 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t7, 112);
	let t9 = ix_on(live, t2);
	let t10 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t9, 112);
	let t11 = Z1;
	let t12 = i5eb6b67aede8ef98(l, lid0, live, t8, t10, t11);
	let t13: R<1> = R([t12[0]]);
	let t14 = t6 + cat_w(t13, Z1);
	let t15 = lda_u32(t14, live);
	x4 = i21bfdb6cd051c4a6(l, lid0, live, t4, t15, x2);
	let t16 = ix_on(live, t2);
	let t17 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t16, 112);
	let t18 = ix_on(live, t2);
	let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 112);
	let t20 = i7c06c1558ed043dc(l, lid0, live, t19, x4);
	x5 = id498eff907f92423(l, lid0, live, t17, t20);
	let t21 = ix_on(live, t2);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 112);
	let t23 = i4e7f85ed6c92bde8(l, lid0, live, t22, x4);
	let t24 = splat(2u32);
	let t25: R<1> = R([vceqq_u32(t23[0], t24[0])]);
	let mut t26 = Z1;
	let t27: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t28: R<1> = R([vbicq_u32(live[0], t25[0])]);
	if any(&t27) {
		let t29 = ix_on(t27, t2);
		let t30 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t29, 112);
		let t31: R<1>;
		let t32 = bits(&t27);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t30);
			let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t35 = [0u32; 16];
			let mut t36 = t32;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t38 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), ((t33[16 + j] as u64) << 32 | t33[j] as u64) as usize as *const u8, t37, t34[j]);
				t35[j] = t38;
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t35);
		} else {
			t31 = i293d7a00d2d7d386(l, lid0, t27, t30, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
		let t44 = ld_u64(x0b as *const u8, t43, 112);
		let t45: R<2>;
		let t46 = bits(&t42);
		if t46.count_ones() <= 2 {
			let t47 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
			let t48 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t49 = [0u32; 32];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t52 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), ((t47[16 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t51, t48[j]);
				let t53: u64 = t52 as usize as u64;
				t49[j] = t53 as u32;
				t49[16 + j] = (t53 >> 32) as u32;
			}
			t45 = core::mem::transmute::<[u32; 32], R<2>>(t49);
		} else {
			t45 = i5b4c7d73de043efb(l, lid0, t42, t44, x0b.wrapping_add(40u64 as usize), x0i, x6);
		}
		let t54 = ix_on(t42, t2);
		let t55 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t54, 112);
		let t56 = ix_on(t42, t2);
		let t57 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t56, 112);
		let t58 = ix_on(t42, t2);
		let t59 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t58, 112);
		let t60 = splat(4u32);
		let t61: R<1> = R([vaddq_u32(t60[0], x2[0])]);
		let t62: R<1>;
		let t63 = bits(&t42);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<2>, [u32; 32]>(t57);
			let t65 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
			let t66 = core::mem::transmute::<R<1>, [u32; 16]>(t61);
			let mut t67 = [0u32; 16];
			let mut t68 = t63;
			while t68 != 0 {
				let j = t68.trailing_zeros() as usize;
				t68 &= t68 - 1;
				let t69 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t64[16 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j], t66[j]);
				t67[j] = t69;
			}
			t62 = core::mem::transmute::<[u32; 16], R<1>>(t67);
		} else {
			t62 = i5eb6b67aede8ef98(l, lid0, t42, t57, t59, t61);
		}
		let t70: R<1> = R([t62[0]]);
		let t71 = t55 + cat_w(t70, Z1);
		let t72 = lda_u32(t71, t42);
		let t73: R<2>;
		let t74 = bits(&t42);
		if t74.count_ones() <= 2 {
			let t75 = core::mem::transmute::<R<2>, [u32; 32]>(t45);
			let t76 = core::mem::transmute::<R<1>, [u32; 16]>(t72);
			let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t78 = [0u32; 32];
			let mut t79 = t74;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t75[16 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], t77[j]);
				let t81: u64 = t80 as u64;
				t78[j] = t81 as u32;
				t78[16 + j] = (t81 >> 32) as u32;
			}
			t73 = core::mem::transmute::<[u32; 32], R<2>>(t78);
		} else {
			t73 = ida10d64194e4ab8c(l, lid0, t42, t45, t72, x3);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t42[0], t73[r], res[r])));
		live = R([vbicq_u32(live[0], t42[0])]);
	}
	if any(&live) {
		let t82 = ix_on(live, t2);
		let t83 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t82, 112);
		let t84 = ix_on(live, t2);
		let t85 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t84, 112);
		let t86 = ix_on(live, t2);
		let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 112);
		let t88: R<1>;
		let t89 = bits(&live);
		if t89.count_ones() <= 2 {
			let t90 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
			let t91 = core::mem::transmute::<R<1>, [u32; 16]>(t87);
			let mut t92 = [0u32; 16];
			let mut t93 = t89;
			while t93 != 0 {
				let j = t93.trailing_zeros() as usize;
				t93 &= t93 - 1;
				let t94 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t90[16 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, t91[j], 2u32);
				t92[j] = t94;
			}
			t88 = core::mem::transmute::<[u32; 16], R<1>>(t92);
		} else {
			t88 = i5eb6b67aede8ef98(l, lid0, live, t85, t87, t24);
		}
		let t95: R<1> = R([t88[0]]);
		let t96 = t83 + cat_w(t95, Z1);
		x7 = lda_u32(t96, live);
		let t97 = ix_on(live, t2);
		let t98 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t97, 112);
		let t99: R<1>;
		let t100 = bits(&live);
		if t100.count_ones() <= 2 {
			let t101 = core::mem::transmute::<R<2>, [u32; 32]>(t98);
			let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t103 = [0u32; 16];
			let mut t104 = t100;
			while t104 != 0 {
				let j = t104.trailing_zeros() as usize;
				t104 &= t104 - 1;
				let t105 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t101[16 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j]);
				t103[j] = t105;
			}
			t99 = core::mem::transmute::<[u32; 16], R<1>>(t103);
		} else {
			t99 = i4e7f85ed6c92bde8(l, lid0, live, t98, x4);
		}
		let t106: R<1> = R([vceqq_u32(t99[0], t24[0])]);
		let t107: R<1> = R([vandq_u32(live[0], t106[0])]);
		let mut t108: R<1> = t106;
		if any(&t107) {
			let t109 = ix_on(t107, t2);
			let t110 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t109, 112);
			let t111: R<1>;
			let t112 = bits(&t107);
			if t112.count_ones() <= 2 {
				let t113 = core::mem::transmute::<R<2>, [u32; 32]>(t110);
				let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t115 = [0u32; 16];
				let mut t116 = t112;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t113[16 + j] as u64) << 32 | t113[j] as u64) as usize as *const u8, t114[j]);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t111 = core::mem::transmute::<[u32; 16], R<1>>(t115);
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
		let t121 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t120, 112);
		let t122 = ix_on(live, t2);
		let t123 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t122, 112);
		let t124 = ix_on(live, t2);
		let t125 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t124, 112);
		let t126 = splat(4u32);
		let t127: R<1> = R([vaddq_u32(t126[0], x2[0])]);
		let t128: R<1>;
		let t129 = bits(&live);
		if t129.count_ones() <= 2 {
			let t130 = core::mem::transmute::<R<2>, [u32; 32]>(t123);
			let t131 = core::mem::transmute::<R<1>, [u32; 16]>(t125);
			let t132 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
			let mut t133 = [0u32; 16];
			let mut t134 = t129;
			while t134 != 0 {
				let j = t134.trailing_zeros() as usize;
				t134 &= t134 - 1;
				let t135 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t130[16 + j] as u64) << 32 | t130[j] as u64) as usize as *const u8, t131[j], t132[j]);
				t133[j] = t135;
			}
			t128 = core::mem::transmute::<[u32; 16], R<1>>(t133);
		} else {
			t128 = i5eb6b67aede8ef98(l, lid0, live, t123, t125, t127);
		}
		let t136: R<1> = R([t128[0]]);
		let t137 = t121 + cat_w(t136, Z1);
		x8 = lda_u32(t137, live);
		let t138 = ix_on(live, t2);
		let t139 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t138, 112);
		let t140: R<1>;
		let t141 = bits(&live);
		if t141.count_ones() <= 2 {
			let t142 = core::mem::transmute::<R<2>, [u32; 32]>(t139);
			let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t144 = [0u32; 16];
			let mut t145 = t141;
			while t145 != 0 {
				let j = t145.trailing_zeros() as usize;
				t145 &= t145 - 1;
				let t146: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
				let t147 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), ((t142[16 + j] as u64) << 32 | t142[j] as u64) as usize as *const u8, t146, t143[j]);
				t144[j] = t147;
			}
			t140 = core::mem::transmute::<[u32; 16], R<1>>(t144);
		} else {
			t140 = i192e163e66e030c3(l, lid0, live, t139, x0b.wrapping_add(40u64 as usize), x0i, x5);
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
			let t155 = ld_u64(x0b as *const u8, t154, 112);
			let t156: R<2>;
			let t157 = bits(&t153);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 32]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let t160 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t162 = [0u32; 32];
				let mut t163 = t157;
				while t163 != 0 {
					let j = t163.trailing_zeros() as usize;
					t163 &= t163 - 1;
					let t164: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t165 = iea292f12d708543b(l, lid0, splat(u32::MAX), ((t158[16 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t164, t159[j], t160[j], t161[j]);
					let t166: u64 = t165 as u64;
					t162[j] = t166 as u32;
					t162[16 + j] = (t166 >> 32) as u32;
				}
				t156 = core::mem::transmute::<[u32; 32], R<2>>(t162);
			} else {
				t156 = ie0016aef7cb113d9(l, lid0, t153, t155, x0b.wrapping_add(40u64 as usize), x0i, x9, x8, x3);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t153[0], t156[r], res[r])));
			live = R([vbicq_u32(live[0], t153[0])]);
		}
		if any(&live) {
			let t167 = ix_on(live, t2);
			let t168 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t167, 112);
			let t169: R<1>;
			let t170 = bits(&live);
			if t170.count_ones() <= 2 {
				let t171 = core::mem::transmute::<R<2>, [u32; 32]>(t168);
				let t172 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
				let mut t173 = [0u32; 16];
				let mut t174 = t170;
				while t174 != 0 {
					let j = t174.trailing_zeros() as usize;
					t174 &= t174 - 1;
					let t175 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t171[16 + j] as u64) << 32 | t171[j] as u64) as usize as *const u8, t172[j]);
					t173[j] = t175;
				}
				t169 = core::mem::transmute::<[u32; 16], R<1>>(t173);
			} else {
				t169 = i4e7f85ed6c92bde8(l, lid0, live, t168, x4);
			}
			let t176: R<1>;
			let t177 = bits(&live);
			if t177.count_ones() <= 2 {
				let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
				let t179 = core::mem::transmute::<R<1>, [u32; 16]>(t169);
				let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t181 = [0u32; 16];
				let mut t182 = t177;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183 = ic539ad46c1a64814(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112)), t178[j], t179[j], t180[j] as i32);
					t181[j] = t183;
				}
				t176 = core::mem::transmute::<[u32; 16], R<1>>(t181);
			} else {
				t176 = i5152a721f343c588(l, lid0, live, x0b, x0i, x5, t169, x7);
			}
			x10 = t176;
			let t184 = ix_on(live, t2);
			let t185 = ld_u64(x0b as *const u8, t184, 112);
			let t186 = ix_on(live, t2);
			let t187 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t186, 112);
			let t188 = ic6e3d9144be532e0(l, lid0, live, t185, t187, x5, x10, x8, x3);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t188[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_xval`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacace2fc89c4f443(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i3ee50498ebd794f8(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t15 = [0u32; 32];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[16 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacc2235152d60125(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacfba33cefde65c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i0231337b459376f0(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `docs_module`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad27f547e8f12d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `po_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad54dc7a964dc53c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: *const u8, x6: bool, x7: &mut R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x8, mut x12, mut x15, mut x17, mut x19, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x20_40, mut x20_44] = [Z1; 13];
	let [mut x9, mut x10, mut x11, mut x13, mut x20_0, mut x20_8, mut x20_16, mut x20_24, mut x20_32] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x8 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 56);
	let t2 = splat64(0u64);
	x9 = t2;
	x10 = splat64(65536u64);
	x11 = t2;
	let t3 = Z1;
	x12 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t4, 56);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t12, 56);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x13 = t8;
	if x6 {
		x14 = 0u32;
		loop {
			if !(x14 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x8[0], t17[0])]);
			let t19 = splat(x14);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x5 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x8[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x14));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x5 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x14;
			x14 = x14.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x13);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x15 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x16 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t33, 56);
			let t35 = splat(x16);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x16 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x16);
				let t45 = ibdc0dab4d3fd6271(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x17);
				let t46: R<1> = R([vceqq_u32(x17[0], t3[0])]);
				let t47: R<1> = R([vandq_u32(t43[0], t46[0])]);
				if any(&t47) {
					t37 = R([vorrq_u32(t37[0], t47[0])]);
				}
				let t48: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t48) {
					let t49 = splat(x16);
					let t50 = i677112b71773c9ac(l, lid0, t48, x0, x1b, x1i, t49, x2);
					let t51 = iota(0u32);
					let t52 = ix_on(t48, t51);
					let t53 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 48);
					let t54: R<1> = R([vceqq_u32(t53[0], t3[0])]);
					let t55: R<1> = R([vandq_u32(t48[0], t54[0])]);
					{
						let t56 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t55[0], t56[0], res[0])]);
						live = R([vbicq_u32(live[0], t55[0])]);
					}
					let t57: R<1> = R([vbicq_u32(vandq_u32(t48[0], live[0]), t37[0])]);
					if any(&t57) {
						let t58: R<2>;
						let t59 = bits(&t57);
						if t59.count_ones() <= 2 {
							let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x9);
							let t61 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let mut t62 = [0u32; 32];
							let mut t63 = t59;
							while t63 != 0 {
								let j = t63.trailing_zeros() as usize;
								t63 &= t63 - 1;
								let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t65 = id2a885d1c1f1c9e6(l, lid0, splat(u32::MAX), t64, (t60[16 + j] as u64) << 32 | t60[j] as u64, (t61[16 + j] as u64) << 32 | t61[j] as u64);
								let t66: u64 = t65;
								t62[j] = t66 as u32;
								t62[16 + j] = (t66 >> 32) as u32;
							}
							t58 = core::mem::transmute::<[u32; 32], R<2>>(t62);
						} else {
							t58 = ib7f15f973c2a905a(l, lid0, t57, t50.as_ptr() as *const u8, 0u32, x9, x10);
						}
						x9 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t58[r], x9[r])));
						let t67 = ix_on(t57, t51);
						let t68 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t67, 48);
						let t69: R<2>;
						let t70 = bits(&t57);
						if t70.count_ones() <= 2 {
							let t71 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t72 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
							let mut t73 = [0u32; 32];
							let mut t74 = t70;
							while t74 != 0 {
								let j = t74.trailing_zeros() as usize;
								t74 &= t74 - 1;
								let t75 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t71[16 + j] as u64) << 32 | t71[j] as u64, (t72[16 + j] as u64) << 32 | t72[j] as u64);
								let t76: u64 = t75;
								t73[j] = t76 as u32;
								t73[16 + j] = (t76 >> 32) as u32;
							}
							t69 = core::mem::transmute::<[u32; 32], R<2>>(t73);
						} else {
							t69 = if91d4f97435c2076(l, lid0, t57, x10, t68);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t69[r], x10[r])));
						if x6 {
							let t77 = ix_on(t57, t51);
							let t78 = ld_u32((t50.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t77, 48);
							let t79: R<1> = R([vandq_u32(t78[0], vdupq_n_u32(255))]);
							let t80 = splat(88u32);
							let t81: R<1> = R([vaddq_u32(x8[0], t80[0])]);
							let t82 = splat(x16);
							let t83: R<1> = R([vaddq_u32(t81[0], t82[0])]);
							let t84 = words1(t83);
							stj_u8(t57, t79, |j| (x5 as *mut u8).add(t84[j] as usize * 1));
							let t85 = ix_on(t57, t51);
							let t86 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t85, 48);
							let t87 = lt64(splat64(4294967295u64), t86);
							let mut t88 = Z1;
							let t89: R<1> = R([vandq_u32(t57[0], t87[0])]);
							let t90: R<1> = R([vbicq_u32(t57[0], t87[0])]);
							{
								let t91 = splat(4294967295u32);
								t88 = R([vbslq_u32(t89[0], t91[0], t88[0])]);
							}
							if any(&t90) {
								let t92 = ix_on(t90, t51);
								let t93 = ld_u64((t50.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t92, 48);
								let t94: R<1> = R([t93[0]]);
								t88 = R([vbslq_u32(t90[0], t94[0], t88[0])]);
							}
							let t95 = splat(152u32);
							let t96: R<1> = R([vaddq_u32(x8[0], t95[0])]);
							let t97 = splat(4u32.wrapping_mul(x16));
							let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
							let t99 = words1(t98);
							stj_u32(t57, t88, |j| (x5 as *mut u8).add(t99[j] as usize * 1));
						}
						let t100 = x2 | splat64(1u64.wrapping_shl((x16 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t100[r], x2[r])));
						let t101 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x15 = R([vbslq_u32(t57[0], t101[0], x15[0])]);
					}
				}
			}
			let t102: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t103 = x16;
			x16 = x16.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t104: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t104) {
			let t105: R<1> = R([vandq_u32(t104[0], x15[0])]);
			if any(&t105) {
				t31 = R([vorrq_u32(t31[0], t105[0])]);
			}
			let t106: R<1> = R([vbicq_u32(vandq_u32(t104[0], live[0]), t31[0])]);
			if any(&t106) {
				let t107 = splat(4294967295u32);
				x19 = t107;
				x20_0 = t2;
				x20_8 = t2;
				x20_16 = t2;
				x20_24 = t2;
				x20_32 = t2;
				x20_40 = t3;
				x20_44 = t3;
				x21 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x22 = 0u32;
				let mut t108 = t106;
				loop {
					let t109 = splat(if x22 < 64u32 { u32::MAX } else { 0 });
					t108 = R([vandq_u32(t108[0], t109[0])]);
					if !any(&t108) { break; }
					let mut t110 = Z1;
					let t111 = splat(2u32);
					let t112: R<1> = R([vceqq_u32(x3[0], t111[0])]);
					let mut t113 = Z1;
					let t114: R<1> = R([vandq_u32(t108[0], t112[0])]);
					let t115: R<1> = R([vbicq_u32(t108[0], t112[0])]);
					if any(&t114) {
						let t116 = ix_on(t114, t0);
						let t117 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t116, 56);
						let t118 = splat(24u32);
						let t119: R<1> = R([vaddq_u32(x8[0], t118[0])]);
						let t120 = splat(x22);
						let t121: R<1> = R([vaddq_u32(t119[0], t120[0])]);
						let t122: R<1> = R([t121[0]]);
						let t123 = t117 + cat_w(t122, Z1);
						let t124 = lda_u8(t123, t114);
						t113 = R([vbslq_u32(t114[0], t124[0], t113[0])]);
					}
					{
						let t125 = splat(x22);
						t113 = R([vbslq_u32(t115[0], t125[0], t113[0])]);
					}
					x23 = t113;
					let t126 = ix_on(t108, t0);
					let t127 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t126, 56);
					let t128: R<1> = R([vcgeq_u32(x23[0], t127[0])]);
					let t129: R<1> = R([x23[0]]);
					let t130 = shrv64(x2, t129);
					let t131 = splat(1u32);
					let t132: R<1> = R([vandq_u32(t130[0], t131[0])]);
					let t133 = ne64(cat_w(t132, Z1), splat64(0u64));
					let t134: R<1> = R([vorrq_u32(t128[0], t133[0])]);
					let t135: R<1> = R([vbicq_u32(t108[0], t134[0])]);
					let mut t136: R<1> = t134;
					if any(&t135) {
						let t137 = i00cbb2374a67f273(l, lid0, t135, x0, x1b, x1i, x23);
						let t138: R<1> = R([vmvnq_u32(t137[0])]);
						t136 = R([vbslq_u32(t135[0], t138[0], t136[0])]);
					}
					let t139: R<1> = R([vandq_u32(t108[0], t136[0])]);
					if any(&t139) {
						t110 = R([vorrq_u32(t110[0], t139[0])]);
					}
					let t140: R<1> = R([vbicq_u32(vandq_u32(t108[0], live[0]), t110[0])]);
					if any(&t140) {
						let t141 = i677112b71773c9ac(l, lid0, t140, x0, x1b, x1i, x23, x2);
						let t142 = iota(0u32);
						let t143 = ix_on(t140, t142);
						let t144 = ld_u32((t141.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t143, 48);
						let t145: R<1> = R([vceqq_u32(t144[0], t3[0])]);
						let t146: R<1> = R([vandq_u32(t140[0], t145[0])]);
						{
							let t147 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = R([vbslq_u32(t146[0], t147[0], res[0])]);
							live = R([vbicq_u32(live[0], t146[0])]);
						}
						let t148: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t110[0])]);
						if any(&t148) {
							let t149 = ibdc0dab4d3fd6271(l, lid0, t148, x0, x1b, x1i, x23, x2, &mut x25);
							x26 = R([vcneq_u32(t149[0], t3[0])]);
							let t150: R<1> = R([vceqq_u32(x19[0], t107[0])]);
							let mut t151 = Z1;
							let t152: R<1> = R([vandq_u32(t148[0], t150[0])]);
							let t153: R<1> = R([vbicq_u32(t148[0], t150[0])]);
							{
								let t154 = splat(1i32 as u32);
								t151 = R([vbslq_u32(t152[0], t154[0], t151[0])]);
							}
							if any(&t153) {
								let t155: R<1> = R([vcneq_u32(x3[0], t131[0])]);
								let mut t156 = Z1;
								let t157: R<1> = R([vandq_u32(t153[0], t155[0])]);
								let t158: R<1> = R([vbicq_u32(t153[0], t155[0])]);
								{
									let t159 = splat(0i32 as u32);
									t156 = R([vbslq_u32(t157[0], t159[0], t156[0])]);
								}
								if any(&t158) {
									let t160: R<1> = R([vmvnq_u32(x21[0])]);
									let t161: R<1> = R([vandq_u32(x26[0], t160[0])]);
									let t162: R<1> = R([vbicq_u32(t158[0], t161[0])]);
									let mut t163: R<1> = t161;
									if any(&t162) {
										let t164: R<1> = R([vshrq_n_u32::<31>(x26[0])]);
										let t165: R<1> = R([vshrq_n_u32::<31>(x21[0])]);
										let t166: R<1> = R([vceqq_u32(t164[0], t165[0])]);
										let t167: R<1> = R([vandq_u32(t162[0], t166[0])]);
										let mut t168: R<1> = t166;
										if any(&t167) {
											let t169: R<2>;
											let t170 = bits(&t167);
											if t170.count_ones() <= 2 {
												let mut t171 = [0u32; 32];
												let mut t172 = t170;
												while t172 != 0 {
													let j = t172.trailing_zeros() as usize;
													t172 &= t172 - 1;
													let t173: *const u8 = ((t141.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t174 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t173);
													let t175: u64 = t174;
													t171[j] = t175 as u32;
													t171[16 + j] = (t175 >> 32) as u32;
												}
												t169 = core::mem::transmute::<[u32; 32], R<2>>(t171);
											} else {
												t169 = ib50b159dc8210e8a(l, lid0, t167, t141.as_ptr() as *const u8, 0u32);
											}
											let mut t176 = [[0u8; 48]; 16];
											let t177 = core::mem::transmute::<R<2>, [u32; 32]>(x20_0);
											let t178 = core::mem::transmute::<R<2>, [u32; 32]>(x20_8);
											let t179 = core::mem::transmute::<R<2>, [u32; 32]>(x20_16);
											let t180 = core::mem::transmute::<R<2>, [u32; 32]>(x20_24);
											let t181 = core::mem::transmute::<R<2>, [u32; 32]>(x20_32);
											let t182 = core::mem::transmute::<R<1>, [u32; 16]>(x20_40);
											let t183 = core::mem::transmute::<R<1>, [u32; 16]>(x20_44);
											for j in 0..16 { (t176[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t177[16 + j] as u64) << 32 | t177[j] as u64); (t176[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t178[16 + j] as u64) << 32 | t178[j] as u64); (t176[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t179[16 + j] as u64) << 32 | t179[j] as u64); (t176[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t180[16 + j] as u64) << 32 | t180[j] as u64); (t176[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t181[16 + j] as u64) << 32 | t181[j] as u64); (t176[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t182[j]); (t176[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t183[j]); }
											let t184: R<2>;
											let t185 = bits(&t167);
											if t185.count_ones() <= 2 {
												let mut t186 = [0u32; 32];
												let mut t187 = t185;
												while t187 != 0 {
													let j = t187.trailing_zeros() as usize;
													t187 &= t187 - 1;
													let t188: *const u8 = ((t176.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t189 = ie35f1c841d0b9f65(l, lid0, splat(u32::MAX), t188);
													let t190: u64 = t189;
													t186[j] = t190 as u32;
													t186[16 + j] = (t190 >> 32) as u32;
												}
												t184 = core::mem::transmute::<[u32; 32], R<2>>(t186);
											} else {
												t184 = ib50b159dc8210e8a(l, lid0, t167, t176.as_ptr() as *const u8, 0u32);
											}
											let t191 = lt64(t169, t184);
											t168 = R([vbslq_u32(t167[0], t191[0], t168[0])]);
										}
										t163 = R([vbslq_u32(t162[0], t168[0], t163[0])]);
									}
									let t192: R<1> = R([vshrq_n_u32::<31>(t163[0])]);
									t156 = R([vbslq_u32(t158[0], t192[0], t156[0])]);
								}
								t151 = R([vbslq_u32(t153[0], t156[0], t151[0])]);
							}
							x27 = R([vtstq_u32(t151[0], t151[0])]);
							let t193: R<1> = R([vandq_u32(t148[0], x27[0])]);
							if any(&t193) {
								x19 = R([vbslq_u32(t193[0], x23[0], x19[0])]);
								let t194 = ix_on(t193, t142);
								let t195 = ld_u64((t141.as_ptr() as *const u8) as *const u8, t194, 48);
								x20_0 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t195[r], x20_0[r])));
								let t196 = ix_on(t193, t142);
								let t197 = ld_u64((t141.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t196, 48);
								x20_8 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t197[r], x20_8[r])));
								let t198 = ix_on(t193, t142);
								let t199 = ld_u64((t141.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t198, 48);
								x20_16 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t199[r], x20_16[r])));
								let t200 = ix_on(t193, t142);
								let t201 = ld_u64((t141.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t200, 48);
								x20_24 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t201[r], x20_24[r])));
								let t202 = ix_on(t193, t142);
								let t203 = ld_u64((t141.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t202, 48);
								x20_32 = R(core::array::from_fn(|r| vbslq_u32(t193[0], t203[r], x20_32[r])));
								let t204 = ix_on(t193, t142);
								let t205 = ld_u32((t141.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t204, 48);
								x20_40 = R([vbslq_u32(t193[0], t205[0], x20_40[0])]);
								let t206 = ix_on(t193, t142);
								let t207 = ld_u32((t141.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t206, 48);
								x20_44 = R([vbslq_u32(t193[0], t207[0], x20_44[0])]);
								x21 = R([vbslq_u32(t193[0], x26[0], x21[0])]);
							}
						}
					}
					let t208: R<1> = R([vandq_u32(t108[0], live[0])]);
					let t209 = x22;
					x22 = x22.wrapping_add(1u32);
					t108 = R([vandq_u32(t108[0], live[0])]);
				}
				let t210: R<1> = R([vbicq_u32(vandq_u32(t106[0], live[0]), t31[0])]);
				if any(&t210) {
					let t211: R<1> = R([vceqq_u32(x19[0], t107[0])]);
					let t212: R<1> = R([vandq_u32(t210[0], t211[0])]);
					{
						let t213 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t212[0], t213[0], res[0])]);
						live = R([vbicq_u32(live[0], t212[0])]);
					}
					let t214: R<1> = R([vbicq_u32(vandq_u32(t210[0], live[0]), t31[0])]);
					if any(&t214) {
						let mut t215 = [[0u8; 48]; 16];
						let t216 = core::mem::transmute::<R<2>, [u32; 32]>(x20_0);
						let t217 = core::mem::transmute::<R<2>, [u32; 32]>(x20_8);
						let t218 = core::mem::transmute::<R<2>, [u32; 32]>(x20_16);
						let t219 = core::mem::transmute::<R<2>, [u32; 32]>(x20_24);
						let t220 = core::mem::transmute::<R<2>, [u32; 32]>(x20_32);
						let t221 = core::mem::transmute::<R<1>, [u32; 16]>(x20_40);
						let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x20_44);
						for j in 0..16 { (t215[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t216[16 + j] as u64) << 32 | t216[j] as u64); (t215[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t217[16 + j] as u64) << 32 | t217[j] as u64); (t215[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t218[16 + j] as u64) << 32 | t218[j] as u64); (t215[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t219[16 + j] as u64) << 32 | t219[j] as u64); (t215[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t220[16 + j] as u64) << 32 | t220[j] as u64); (t215[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t221[j]); (t215[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t222[j]); }
						let t223: R<2>;
						let t224 = bits(&t214);
						if t224.count_ones() <= 2 {
							let t225 = core::mem::transmute::<R<2>, [u32; 32]>(x9);
							let t226 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let mut t227 = [0u32; 32];
							let mut t228 = t224;
							while t228 != 0 {
								let j = t228.trailing_zeros() as usize;
								t228 &= t228 - 1;
								let t229: *const u8 = ((t215.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t230 = id2a885d1c1f1c9e6(l, lid0, splat(u32::MAX), t229, (t225[16 + j] as u64) << 32 | t225[j] as u64, (t226[16 + j] as u64) << 32 | t226[j] as u64);
								let t231: u64 = t230;
								t227[j] = t231 as u32;
								t227[16 + j] = (t231 >> 32) as u32;
							}
							t223 = core::mem::transmute::<[u32; 32], R<2>>(t227);
						} else {
							t223 = ib7f15f973c2a905a(l, lid0, t214, t215.as_ptr() as *const u8, 0u32, x9, x10);
						}
						x9 = R(core::array::from_fn(|r| vbslq_u32(t214[0], t223[r], x9[r])));
						let t232: R<2>;
						let t233 = bits(&t214);
						if t233.count_ones() <= 2 {
							let t234 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t235 = core::mem::transmute::<R<2>, [u32; 32]>(x20_8);
							let mut t236 = [0u32; 32];
							let mut t237 = t233;
							while t237 != 0 {
								let j = t237.trailing_zeros() as usize;
								t237 &= t237 - 1;
								let t238 = i1f49ad4760a86899(l, lid0, splat(u32::MAX), (t234[16 + j] as u64) << 32 | t234[j] as u64, (t235[16 + j] as u64) << 32 | t235[j] as u64);
								let t239: u64 = t238;
								t236[j] = t239 as u32;
								t236[16 + j] = (t239 >> 32) as u32;
							}
							t232 = core::mem::transmute::<[u32; 32], R<2>>(t236);
						} else {
							t232 = if91d4f97435c2076(l, lid0, t214, x10, x20_8);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t214[0], t232[r], x10[r])));
						if x6 {
							let t240: R<1> = R([vandq_u32(x20_40[0], vdupq_n_u32(255))]);
							let t241 = splat(88u32);
							let t242: R<1> = R([vaddq_u32(x8[0], t241[0])]);
							let t243: R<1> = R([vaddq_u32(t242[0], x19[0])]);
							let t244 = words1(t243);
							stj_u8(t214, t240, |j| (x5 as *mut u8).add(t244[j] as usize * 1));
							let t245 = lt64(splat64(4294967295u64), x20_24);
							let mut t246 = Z1;
							let t247: R<1> = R([vandq_u32(t214[0], t245[0])]);
							let t248: R<1> = R([vbicq_u32(t214[0], t245[0])]);
							{
								t246 = R([vbslq_u32(t247[0], t107[0], t246[0])]);
							}
							{
								let t249: R<1> = R([x20_24[0]]);
								t246 = R([vbslq_u32(t248[0], t249[0], t246[0])]);
							}
							let t250 = splat(152u32);
							let t251: R<1> = R([vaddq_u32(x8[0], t250[0])]);
							let t252 = splat(4u32);
							let t253: R<1> = R([vmulq_u32(t252[0], x19[0])]);
							let t254: R<1> = R([vaddq_u32(t251[0], t253[0])]);
							let t255 = words1(t254);
							stj_u32(t214, t246, |j| (x5 as *mut u8).add(t255[j] as usize * 1));
							let t256: R<1> = R([vandq_u32(x19[0], vdupq_n_u32(255))]);
							let t257 = splat(24u32);
							let t258: R<1> = R([vaddq_u32(x8[0], t257[0])]);
							let t259: R<1> = R([vaddq_u32(t258[0], x12[0])]);
							let t260 = words1(t259);
							stj_u8(t214, t256, |j| (x5 as *mut u8).add(t260[j] as usize * 1));
						}
						let t261: R<1> = R([x19[0]]);
						let t262 = shlv64(splat64(1u64), t261);
						let t263 = x11 | t262;
						x11 = R(core::array::from_fn(|r| vbslq_u32(t214[0], t263[r], x11[r])));
						let t264: R<1> = R([x19[0]]);
						let t265 = shlv64(splat64(1u64), t264);
						let t266 = x2 | t265;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t214[0], t266[r], x2[r])));
						let t267 = x12;
						x12 = R([vsubq_u32(x12[0], t214[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x6 {
			x28 = R([vbslq_u32(live[0], x12[0], x28[0])]);
			x29 = 0u32;
			loop {
				if !(x29 < 64u32) { break; }
				let t268 = shr64(x11, (x29 as u64) as u32);
				let t269 = splat(1u32);
				let t270: R<1> = R([vandq_u32(t268[0], t269[0])]);
				let t271 = eq64(cat_w(t270, Z1), splat64(0u64));
				let t272: R<1> = R([vandq_u32(live[0], t271[0])]);
				{
					let t273 = splat(24u32);
					let t274: R<1> = R([vaddq_u32(x8[0], t273[0])]);
					let t275: R<1> = R([vaddq_u32(t274[0], x28[0])]);
					let t276 = splat((x29 as u8) as u32);
					let t277 = words1(t275);
					stj_u8(t272, t276, |j| (x5 as *mut u8).add(t277[j] as usize * 1));
					let t278 = x28;
					x28 = R([vsubq_u32(x28[0], t272[0])]);
				}
				let t279 = x29;
				x29 = x29.wrapping_add(1u32);
			}
		}
		let t280 = shr64(x9, 16u64 as u32);
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t280[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x12[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
		let t281 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t281[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `st_adds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5df55d7c5124bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5eb08a509cbcdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i33c18fc931fb820f(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i33c18fc931fb820f(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = ic77ae4622f2e0427(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `merge_rowsout_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad60479da8891f27(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t12 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t13 = i05d2dbd38ed457a9(l, lid0, live, t12);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t10, t11.wrapping_mul(t13));
	}
	res = t4;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8f16fdb2e20327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t17 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[16 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rel_own_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1f517d99912b43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae4bda76f6d9fe42(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_print`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5623e79ae2db2a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = splat64(2685821657736338717u64);
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i0f2e28f706a49eb1(l, lid0, t0, x0b, x0i, x1, t4);
		let t6 = x4 ^ t5;
		let t7 = t6 * splat64(15485907386658061715u64);
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x4[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t10 = shr64(x4, 56u64 as u32);
	res = R([t10[0]]);
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae91517f75f7df19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i034dcc8d62770ea2(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `k0_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeacf93e43525826(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = Z1;
		let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t6 = words1(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x5 = x5.wrapping_add(x3);
	}
	i1524a186ede64168(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z1;
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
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
			let t14: R<1> = R([vcltq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], t11[0])]);
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: R<1> = R([vcleq_u32(t19[0], t16[0])]);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t11[0])]);
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					i5603100753022c9b(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<1>;
			let t31 = bits(&t11);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t33 = [0u32; 16];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = icfbf9a2ce19e136f(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			x7 = t30;
		}
	}
	i1524a186ede64168(l, lid0, live);
}

/// `plan_lines_list_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaec554911fb81a44(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie8546e0fa30e9f16(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8546e0fa30e9f16(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `k0_pass_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf1fa1bd0491a414(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x19 = [[0u8; 136]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z1; 3];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = ic8d0e22a2c5c15e8(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = iedeb8262966b3b5c(l, lid0, live, x16);
		let t12 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t14 = Z1;
		let t15 = iota(0u32);
		let t16 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words1(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words1(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words1(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t26 = ifaeaa7447b81b56f(l, lid0, live, x18);
			let t27: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(16 * r))));
			} else {
				let mut t29 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words1(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 136));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words1(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 136));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = i951112aea2a5a020(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `ch_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf72914f51c62db3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7bf2f0baf37b246f(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = i7bf2f0baf37b246f(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x5);
				let t6 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = i25f768ffde258994(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = i25f768ffde258994(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf785c79c3dd2efb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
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
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie4ffb1111e92134f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4ffb1111e92134f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf83e601bf64e9f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `n_out`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa774092d0910a3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `wv_head_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib03f340ea6fe34bf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = i21b426c3859ec5ec(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words1(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `member_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib057a6b042aa3e15(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0: i32;
	if a0 {
		t0 = ((a1.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul((x1 as u32) & 15u32)) as u64) as usize) as *const u64).read_unaligned() != 0u64) as i32;
	} else {
		let t1 = i1b7af77037dc3ee4(l, lid0, live, x0, x1, x2);
		t0 = t1 as i32;
	}
	res = t0 != 0;
	return res;
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib078bf246a262a09(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = splat64((1u64 as usize as *const u8) as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = splat64(4u64) * t2;
	let t4 = x0 + t3;
	res = ie4051d8ded6a0e11(l, lid0, live, t4);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0cdb9cfcff2ff03(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6: R<1> = R([vcgeq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = Z1;
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(t12[0], t14[0])]);
		let t16 = words1(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<1> = R([t13[0]]);
		let t18 = t10 + cat_w(t17, Z1);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<1> = R([vceqzq_u32(t20[0])]);
		let t22 = splat(92u32);
		let t23: R<1> = R([vcneq_u32(x3[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t21[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27: R<1> = R([vcltq_u32(x3[0], t26[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t14[0], t28[0])]);
			}
			{
				let t31 = splat(224u32);
				let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
				let mut t33 = Z1;
				let t34: R<1> = R([vandq_u32(t30[0], t32[0])]);
				let t35: R<1> = R([vbicq_u32(t30[0], t32[0])]);
				{
					let t36 = splat(2u32);
					t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
				}
				{
					let t37 = splat(240u32);
					let t38: R<1> = R([vcltq_u32(x3[0], t37[0])]);
					let mut t39 = Z1;
					let t40: R<1> = R([vandq_u32(t35[0], t38[0])]);
					let t41: R<1> = R([vbicq_u32(t35[0], t38[0])]);
					{
						let t42 = splat(3u32);
						t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
					}
					{
						let t43 = splat(4u32);
						t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
					}
					t33 = R([vbslq_u32(t35[0], t39[0], t33[0])]);
				}
				t28 = R([vbslq_u32(t30[0], t33[0], t28[0])]);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words1(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48: R<1> = R([vcltq_u32(t47[0], x4[0])]);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53: R<1> = R([vcltq_u32(t50[0], t52[0])]);
				let t54: R<1> = R([vandq_u32(t48[0], t53[0])]);
				t46 = R([vandq_u32(t46[0], t54[0])]);
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62: R<1> = R([vaddq_u32(t60[0], t14[0])]);
				let t63 = words1(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<1> = R([t61[0]]);
				let t65 = t58 + cat_w(t64, Z1);
				let t66 = lda_u8(t65, t46);
				let t67: R<1> = R([vshlq_u32(t66[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t68: R<1> = R([vorrq_u32(t56[0], t67[0])]);
				let t69 = words1(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t25[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76: R<1> = R([vcgeq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t78 = iffd6f69c934f0972(l, lid0, t77, t22, x2b, x2i);
				}
				res = R([vbslq_u32(t77[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88: R<1> = R([vaddq_u32(t86[0], t14[0])]);
				let t89 = words1(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<1> = R([t87[0]]);
				let t91 = t84 + cat_w(t90, Z1);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6)]);
				let t93: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[0])]);
				let t94: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[0])]);
				let t95: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[0])]);
				let t96: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[0])]);
				let t97: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[0])]);
				let t98: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t97[0])]);
				let t99 = t98;
				't100: {
					let t101: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], Z))]);
					if any(&t101) {
						let t102: R<1>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 16];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = core::mem::transmute::<[u32; 16], R<1>>(t104);
						} else {
							let t107 = splat(34u32);
							t102 = iffd6f69c934f0972(l, lid0, t101, t107, x2b, x2i);
						}
						res = R([vbslq_u32(t101[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t101[0])]);
					}
					let t108: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(1)))]);
					if any(&t108) {
						let t109: R<1>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 16];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
						} else {
							t109 = iffd6f69c934f0972(l, lid0, t108, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t108[0], t109[0], res[0])]);
						live = R([vbicq_u32(live[0], t108[0])]);
					}
					let t114: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(2)))]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 16];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = splat(10u32);
							t115 = iffd6f69c934f0972(l, lid0, t114, t120, x2b, x2i);
						}
						res = R([vbslq_u32(t114[0], t115[0], res[0])]);
						live = R([vbicq_u32(live[0], t114[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(3)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 16];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t124);
						} else {
							let t127 = splat(9u32);
							t122 = iffd6f69c934f0972(l, lid0, t121, t127, x2b, x2i);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t128: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(4)))]);
					if any(&t128) {
						let t129: R<1>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 16];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 16], R<1>>(t131);
						} else {
							let t134 = splat(13u32);
							t129 = iffd6f69c934f0972(l, lid0, t128, t134, x2b, x2i);
						}
						res = R([vbslq_u32(t128[0], t129[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
					let t135: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(5)))]);
					if any(&t135) {
						let t136: R<1>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 16];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i92b5538626bfea90(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t136 = i7c76c7b0229cf34c(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = R([vbslq_u32(t135[0], t136[0], x7[0])]);
						let t141 = splat(4294967295u32);
						let t142: R<1> = R([vceqq_u32(x7[0], t141[0])]);
						let mut t143 = Z1;
						let t144: R<1> = R([vandq_u32(t135[0], t142[0])]);
						let t145: R<1> = R([vbicq_u32(t135[0], t142[0])]);
						{
							t143 = R([vbslq_u32(t144[0], t141[0], t143[0])]);
						}
						if any(&t145) {
							let t146: R<1>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t149 = [0u32; 16];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
							} else {
								t146 = iffd6f69c934f0972(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = R([vbslq_u32(t145[0], t146[0], t143[0])]);
						}
						res = R([vbslq_u32(t135[0], t143[0], res[0])]);
						live = R([vbicq_u32(live[0], t135[0])]);
					}
					let t152: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(6)))]);
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156: R<1> = R([vsubq_u32(t154[0], t14[0])]);
						let t157 = words1(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<1>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 16];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
						} else {
							t158 = iffd6f69c934f0972(l, lid0, t152, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t152[0], t158[0], res[0])]);
						live = R([vbicq_u32(live[0], t152[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib18f975fcf498234(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i29965f89be5e9eba(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = R([vandq_u32(t0[0], t1[0])]);
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x14[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vmulq_u32(t4[0], t7[0])]);
		let t9 = splat(384u32);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12: R<1> = R([vceqq_u32(x16[0], t6[0])]);
		let t13: R<1> = R([vandq_u32(t2[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			let t17: R<1> = R([vsubq_u32(x16[0], t16[0])]);
			let t18 = i866d44141bd27cfc(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x14[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t20) {
				let t21: R<1> = R([vaddq_u32(x14[0], t16[0])]);
				let t22 = splat(x13);
				x14 = R([vandq_u32(t21[0], t22[0])]);
			}
		}
		let t23: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `member_kills_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1c631c7e82f2595(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i33913ec16f0e851f(l, lid0, live, a3);
		let t2 = ie713fe6cb41d6eb5(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `chains_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e659193659b360(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

