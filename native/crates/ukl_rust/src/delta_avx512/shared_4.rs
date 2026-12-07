//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_lower`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0db6b7170921f527(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>, x5: *const u8, x6: R<1>, x7: bool) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = [[0u8; 56]; 16];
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
	let [mut x11, mut x12, mut x14, mut x15, mut x20, mut x21, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x40, mut x41, mut x42, mut x43, mut x44, mut x46, mut x49, mut x50, mut x54, mut x56, mut x57, mut x62, mut x63, mut x64, mut x65, mut x66, mut x67, mut x68, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x78, mut x79, mut x80, mut x81, mut x82, mut x84, mut x85, mut x86, mut x87, mut x88, mut x89, mut x92, mut x93, mut x94, mut x95, mut x96, mut x97, mut x98, mut x99, mut x100, mut x102, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x112, mut x114, mut x115, mut x117, mut x119, mut x121, mut x122, mut x125, mut x126, mut x127, mut x128] = [Z1; 81];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x19, mut x22, mut x23, mut x36, mut x39, mut x47, mut x58, mut x59, mut x60, mut x61, mut x70, mut x83, mut x91, mut x103, mut x113, mut x118, mut x124] = [Z2; 23];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(56))]);
	let t2: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(56))]);
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = i56d6790750add305(l, lid0, live, x0, x1, x2, x3, t5);
	let t7: R<1> = R([vmvnq_u32(t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = Z1;
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = i1d33a09eb1e0495d(l, lid0, live, x0, x1, x9, x10);
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 32];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = ie498c54a281b24a5(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[16 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t15);
		} else {
			t13 = i4ce4716d8e29078e(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = i755e37b809f39697(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 16];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = iac4af32dd16e7dfd(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t20 = i17236c10fd1039f5(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 32];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[16 + j] = (t31 >> 32) as u32;
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			let t32 = i33c18fc931fb820f(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<2>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 32];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[16 + j] = (t38 >> 32) as u32;
			}
			t33 = core::mem::transmute::<[u32; 32], R<2>>(t35);
		} else {
			let t39 = i33c18fc931fb820f(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 32];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[16 + j] = (t45 >> 32) as u32;
			}
			t40 = core::mem::transmute::<[u32; 32], R<2>>(t42);
		} else {
			let t46 = i33c18fc931fb820f(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat64(0i64 as u64);
		x19 = t47;
		x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x21 = i8f0a5f94d9f4c15f(l, lid0, live, x0, x9, x10, 1i32 != 0, t47, t47);
		let mut t48 = live;
		loop {
			let t49 = splat(4294967295u32);
			let t50: R<1> = R([vcneq_u32(x21[0], t49[0])]);
			let t51: R<1> = R([vandq_u32(t50[0], x12[0])]);
			let t52: R<1> = R([vmvnq_u32(x20[0])]);
			let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
			t48 = R([vandq_u32(t48[0], t53[0])]);
			if !any(&t48) { break; }
			let mut t54 = Z1;
			let t55 = splat64(a0 as usize as u64);
			let t56 = splat(a1);
			let t57 = splat(4u32);
			x22 = i35c2d45e0abb7129(l, lid0, t48, t55, t56, x21, t57);
			let t58 = ix_on(t48, t0);
			let t59 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t58, 56);
			let t60 = ix_on(t48, t0);
			let t61 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t60, 56);
			let t62 = splat64(x1 as usize as u64);
			let t63 = i87ac25564733b8e0(l, lid0, t48, x0, t62, t59, t61, x21);
			let t64: R<1> = R([vmvnq_u32(t63[0])]);
			let t65 = eq64(x22, x16);
			let t66: R<1> = R([vorrq_u32(t64[0], t65[0])]);
			let t67 = eq64(x22, x18);
			let t68: R<1> = R([vorrq_u32(t66[0], t67[0])]);
			let t69: R<1> = R([vbicq_u32(t48[0], t68[0])]);
			let mut t70: R<1> = t68;
			if any(&t69) {
				let t71 = splat64(x1 as usize as u64);
				let t72 = ibb1f684c5def415d(l, lid0, t69, x0, t71, x21);
				t70 = R([vbslq_u32(t69[0], t72[0], t70[0])]);
			}
			let t73: R<1> = R([vandq_u32(t48[0], t70[0])]);
			if any(&t73) {
				t54 = R([vorrq_u32(t54[0], t73[0])]);
			}
			let t74: R<1> = R([vbicq_u32(vandq_u32(t48[0], live[0]), t54[0])]);
			if any(&t74) {
				let t75 = splat(5u32);
				let t76 = i35c2d45e0abb7129(l, lid0, t74, t55, t56, x21, t75);
				let t77 = i7d19448374910ed6(l, lid0, t74, x0, x21);
				let t78 = i4482cd6f36c0d1a2(l, lid0, t74, x0, x21);
				let t79 = ibecb21b3fae94846(l, lid0, t74, x0, x9, x10, t77, t78);
				let t80: R<1>;
				let t81 = bits(&t74);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<2>, [u32; 32]>(t76);
					let t83 = core::mem::transmute::<R<1>, [u32; 16]>(t79);
					let mut t84 = [0u32; 16];
					let mut t85 = t81;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t82[16 + j] as u64) << 32 | t82[j] as u64) as i64, t83[j]);
						t84[j] = t86;
					}
					t80 = core::mem::transmute::<[u32; 16], R<1>>(t84);
				} else {
					let t87 = splat64(x1 as usize as u64);
					t80 = i038018cbe473ba35(l, lid0, t74, t87, t76, t79);
				}
				let t88: R<1> = R([vceqq_u32(t80[0], t49[0])]);
				let t89: R<1> = R([vandq_u32(t74[0], t88[0])]);
				if any(&t89) {
					t54 = R([vorrq_u32(t54[0], t89[0])]);
				}
				let t90: R<1> = R([vbicq_u32(vandq_u32(t74[0], live[0]), t54[0])]);
				if any(&t90) {
					let t91 = splat64(x1 as usize as u64);
					let t92 = Z1;
					let t93 = i64bc1c7bca73450e(l, lid0, t90, x0, t91, x9, x10, x21, t92, &mut x23);
					let t94 = splat(1u32);
					let t95: R<1> = R([vceqq_u32(t93[0], t94[0])]);
					let t96: R<1> = R([vandq_u32(t90[0], t95[0])]);
					{
						x19 = R(core::array::from_fn(|r| vbslq_u32(t96[0], x23[r], x19[r])));
						let t97 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x20 = R([vbslq_u32(t96[0], t97[0], x20[0])]);
					}
				}
			}
			let t98: R<1> = R([vandq_u32(t48[0], live[0])]);
			let t99 = i7d19448374910ed6(l, lid0, t98, x0, x21);
			let t100 = i4482cd6f36c0d1a2(l, lid0, t98, x0, x21);
			let t101 = i8f0a5f94d9f4c15f(l, lid0, t98, x0, x9, x10, 0i32 != 0, t99, t100);
			x21 = R([vbslq_u32(t98[0], t101[0], x21[0])]);
		}
		let t102 = splat(4294967295u32);
		x24 = t102;
		let t103 = Z1;
		x25 = t103;
		x26 = 0u32;
		let mut t104 = live;
		loop {
			let t105 = splat(x26);
			let t106: R<1> = R([vcltq_u32(t105[0], x11[0])]);
			t104 = R([vandq_u32(t104[0], t106[0])]);
			if !any(&t104) { break; }
			let t107 = splat64(x1 as usize as u64);
			let t108 = splat(x26);
			let t109 = if09df28f13056d39(l, lid0, t104, x0, t107, x8.as_mut_ptr() as *const u8, 0u32, t108);
			let t110 = splat64(x1 as usize as u64);
			let t111 = i1467b72aca7ebddf(l, lid0, t104, x0, t110, x8.as_mut_ptr() as *const u8, 0u32, t109);
			let t112: R<1>;
			let t113 = bits(&t104);
			if t113.count_ones() <= 2 {
				let t114 = core::mem::transmute::<R<2>, [u32; 32]>(t111);
				let mut t115 = [0u32; 16];
				let mut t116 = t113;
				while t116 != 0 {
					let j = t116.trailing_zeros() as usize;
					t116 &= t116 - 1;
					let t117 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t114[16 + j] as u64) << 32 | t114[j] as u64) as i64);
					t115[j] = if t117 { u32::MAX } else { 0 };
				}
				t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
			} else {
				let t118 = splat64(x1 as usize as u64);
				t112 = iff1fc6988d50357f(l, lid0, t104, t118, t111);
			}
			let t119: R<1> = R([vmvnq_u32(t112[0])]);
			let t120: R<1> = R([vandq_u32(t104[0], t119[0])]);
			if any(&t120) {
				let t121 = x25;
				x25 = R([vsubq_u32(x25[0], t120[0])]);
				let t122 = ix_on(t120, t0);
				let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t122, 56);
				let t124: R<1> = R([vcgtq_u32(t123[0], t103[0])]);
				let t125 = ix_on(t120, t0);
				let t126 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t125, 56);
				let t127: R<1> = R([vceqq_u32(x25[0], t126[0])]);
				let t128: R<1> = R([vandq_u32(t124[0], t127[0])]);
				let t129 = ix_on(t120, t0);
				let t130 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t129, 56);
				let t131: R<1> = R([vceqq_u32(t130[0], t103[0])]);
				let t132: R<1> = R([vandq_u32(t128[0], t131[0])]);
				let t133: R<1> = R([vandq_u32(t120[0], t132[0])]);
				{
					let t134 = splat(x26);
					x24 = R([vbslq_u32(t133[0], t134[0], x24[0])]);
				}
			}
			let t135: R<1> = R([vandq_u32(t104[0], live[0])]);
			let t136 = x26;
			x26 = x26.wrapping_add(1u32);
		}
		let t137 = ix_on(live, t0);
		let t138 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t137, 56);
		let t139: R<1> = R([vceqq_u32(t138[0], t103[0])]);
		let t140: R<1> = R([vmvnq_u32(x12[0])]);
		let t141: R<1> = R([vandq_u32(t139[0], t140[0])]);
		let t142 = ix_on(live, t0);
		let t143 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t142, 56);
		let t144 = splat(1u32);
		let t145: R<1> = R([vaddq_u32(x25[0], t144[0])]);
		let t146: R<1> = R([vceqq_u32(t143[0], t145[0])]);
		x27 = R([vandq_u32(t141[0], t146[0])]);
		let t147 = ix_on(live, t0);
		let t148 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t147, 56);
		let t149 = splat(2u32);
		let t150: R<1> = R([vceqq_u32(t148[0], t149[0])]);
		let mut t151 = Z1;
		let t152: R<1> = R([vandq_u32(live[0], t150[0])]);
		let t153: R<1> = R([vbicq_u32(live[0], t150[0])]);
		if any(&t152) {
			let t154 = ix_on(t152, t0);
			let t155 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t154, 56);
			let t156: R<1>;
			let t157 = bits(&t152);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<1>, [u32; 16]>(t155);
				let mut t159 = [0u32; 16];
				let mut t160 = t157;
				while t160 != 0 {
					let j = t160.trailing_zeros() as usize;
					t160 &= t160 - 1;
					let t161 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t158[j], 4u32);
					t159[j] = t161;
				}
				t156 = core::mem::transmute::<[u32; 16], R<1>>(t159);
			} else {
				let t162 = splat64(x1 as usize as u64);
				t156 = ie9dee7158312ecf0(l, lid0, t152, t162, t155, 4u32);
			}
			t151 = R([vbslq_u32(t152[0], t156[0], t151[0])]);
		}
		{
			t151 = R([vbslq_u32(t153[0], t103[0], t151[0])]);
		}
		x28 = t151;
		let t163 = splat(3u32);
		let t164: R<1> = R([vceqq_u32(x28[0], t163[0])]);
		let t165 = splat(4u32);
		let t166: R<1> = R([vceqq_u32(x28[0], t165[0])]);
		let t167: R<1> = R([vorrq_u32(t164[0], t166[0])]);
		let t168: R<1> = R([vmvnq_u32(x12[0])]);
		let t169: R<1> = R([vandq_u32(t167[0], t168[0])]);
		let t170 = ix_on(live, t0);
		let t171 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t170, 56);
		let t172: R<1> = R([vaddq_u32(x25[0], t144[0])]);
		let t173: R<1> = R([vceqq_u32(t171[0], t172[0])]);
		x29 = R([vandq_u32(t169[0], t173[0])]);
		x30 = R([vorrq_u32(x27[0], x29[0])]);
		let t174: R<1> = R([x9[0]]);
		let t175: R<1> = R([vaddq_u32(x4[0], t103[0])]);
		let t176 = words1(t175);
		stj_u32(live, t174, |j| (x1 as *mut u8).add(t176[j] as usize * 1));
		let t177: R<1> = R([x10[0]]);
		let t178: R<1> = R([vaddq_u32(x4[0], t165[0])]);
		let t179 = words1(t178);
		stj_u32(live, t177, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
		let t180: R<1> = R([x13[0]]);
		let t181 = splat(8u32);
		let t182: R<1> = R([vaddq_u32(x4[0], t181[0])]);
		let t183 = words1(t182);
		stj_u32(live, t180, |j| (x1 as *mut u8).add(t183[j] as usize * 1));
		let t184 = ic0441c12ffbcc719(l, lid0, live, x0, x9);
		let t185 = splat(12u32);
		let t186: R<1> = R([vaddq_u32(x4[0], t185[0])]);
		let t187 = words1(t186);
		stj_u32(live, t184, |j| (x1 as *mut u8).add(t187[j] as usize * 1));
		let t188 = splat(16u32);
		let t189: R<1> = R([vaddq_u32(x4[0], t188[0])]);
		let t190 = words1(t189);
		stj_u32(live, x24, |j| (x1 as *mut u8).add(t190[j] as usize * 1));
		let mut t191 = Z1;
		let t192: R<1> = R([vandq_u32(live[0], x12[0])]);
		let t193: R<1> = R([vbicq_u32(live[0], x12[0])]);
		{
			t191 = R([vbslq_u32(t192[0], t103[0], t191[0])]);
		}
		{
			let mut t194 = Z1;
			let t195: R<1> = R([vandq_u32(t193[0], x27[0])]);
			let t196: R<1> = R([vbicq_u32(t193[0], x27[0])]);
			{
				t194 = R([vbslq_u32(t195[0], t149[0], t194[0])]);
			}
			{
				t194 = R([vbslq_u32(t196[0], t144[0], t194[0])]);
			}
			t191 = R([vbslq_u32(t193[0], t194[0], t191[0])]);
		}
		x31 = t191;
		let t197 = ix_on(live, t0);
		let t198 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t197, 56);
		let t199: R<1> = R([vceqq_u32(t198[0], t144[0])]);
		let t200: R<1> = R([vandq_u32(live[0], t199[0])]);
		{
			let mut t201 = Z1;
			let t202: R<1> = R([vandq_u32(t200[0], x12[0])]);
			let t203: R<1> = R([vbicq_u32(t200[0], x12[0])]);
			{
				let t204 = splat(5u32);
				t201 = R([vbslq_u32(t202[0], t204[0], t201[0])]);
			}
			{
				t201 = R([vbslq_u32(t203[0], t163[0], t201[0])]);
			}
			x31 = R([vbslq_u32(t200[0], t201[0], x31[0])]);
		}
		let t205 = ix_on(live, t0);
		let t206 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t205, 56);
		let t207: R<1> = R([vceqq_u32(t206[0], t149[0])]);
		let t208: R<1> = R([vandq_u32(live[0], t207[0])]);
		{
			let mut t209 = Z1;
			let t210: R<1> = R([vandq_u32(t208[0], x12[0])]);
			let t211: R<1> = R([vbicq_u32(t208[0], x12[0])]);
			{
				let t212 = splat(6u32);
				t209 = R([vbslq_u32(t210[0], t212[0], t209[0])]);
			}
			{
				let mut t213 = Z1;
				let t214: R<1> = R([vandq_u32(t211[0], x29[0])]);
				let t215: R<1> = R([vbicq_u32(t211[0], x29[0])]);
				{
					let t216 = splat(7u32);
					t213 = R([vbslq_u32(t214[0], t216[0], t213[0])]);
				}
				{
					t213 = R([vbslq_u32(t215[0], t165[0], t213[0])]);
				}
				t209 = R([vbslq_u32(t211[0], t213[0], t209[0])]);
			}
			x31 = R([vbslq_u32(t208[0], t209[0], x31[0])]);
		}
		let t217 = ix_on(live, t0);
		let t218 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t217, 56);
		let t219: R<1> = R([vceqq_u32(t218[0], t144[0])]);
		let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
		{
			let mut t221 = Z1;
			let t222: R<1> = R([vandq_u32(t220[0], x12[0])]);
			let t223: R<1> = R([vbicq_u32(t220[0], x12[0])]);
			{
				let t224 = splat(10u32);
				t221 = R([vbslq_u32(t222[0], t224[0], t221[0])]);
			}
			{
				t221 = R([vbslq_u32(t223[0], t181[0], t221[0])]);
			}
			x31 = R([vbslq_u32(t220[0], t221[0], x31[0])]);
		}
		let t225 = ix_on(live, t0);
		let t226 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t225, 56);
		let t227: R<1> = R([vceqq_u32(t226[0], t149[0])]);
		let t228: R<1> = R([vandq_u32(live[0], t227[0])]);
		{
			let mut t229 = Z1;
			let t230: R<1> = R([vandq_u32(t228[0], x12[0])]);
			let t231: R<1> = R([vbicq_u32(t228[0], x12[0])]);
			{
				let t232 = splat(11u32);
				t229 = R([vbslq_u32(t230[0], t232[0], t229[0])]);
			}
			{
				let t233 = splat(9u32);
				t229 = R([vbslq_u32(t231[0], t233[0], t229[0])]);
			}
			x31 = R([vbslq_u32(t228[0], t229[0], x31[0])]);
		}
		let t234 = ix_on(live, t0);
		let t235 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t234, 56);
		x32 = R([vceqq_u32(t235[0], t149[0])]);
		let t236 = splat(20u32);
		let t237: R<1> = R([vaddq_u32(x4[0], t236[0])]);
		let t238 = words1(t237);
		stj_u32(live, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
		let t239: R<1> = R([vorrq_u32(x30[0], x32[0])]);
		let mut t240 = Z1;
		let t241: R<1> = R([vandq_u32(live[0], t239[0])]);
		let t242: R<1> = R([vbicq_u32(live[0], t239[0])]);
		{
			t240 = R([vbslq_u32(t241[0], t144[0], t240[0])]);
		}
		{
			t240 = R([vbslq_u32(t242[0], t103[0], t240[0])]);
		}
		let t243: R<1> = R([vaddq_u32(x11[0], t240[0])]);
		let t244 = splat(24u32);
		let t245: R<1> = R([vaddq_u32(x4[0], t244[0])]);
		let t246 = words1(t245);
		stj_u32(live, t243, |j| (x1 as *mut u8).add(t246[j] as usize * 1));
		let t247 = splat(28u32);
		let t248: R<1> = R([vaddq_u32(x4[0], t247[0])]);
		let t249 = words1(t248);
		stj_u32(live, t103, |j| (x1 as *mut u8).add(t249[j] as usize * 1));
		let t250 = splat(32u32);
		let t251: R<1> = R([vaddq_u32(x4[0], t250[0])]);
		let t252 = words1(t251);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t252[j] as usize * 1));
		let t253 = splat(36u32);
		let t254: R<1> = R([vaddq_u32(x4[0], t253[0])]);
		let t255 = words1(t254);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t255[j] as usize * 1));
		let t256 = splat(40u32);
		let t257: R<1> = R([vaddq_u32(x4[0], t256[0])]);
		let t258 = words1(t257);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t258[j] as usize * 1));
		let t259 = splat(44u32);
		let t260: R<1> = R([vaddq_u32(x4[0], t259[0])]);
		let t261 = words1(t260);
		stj_u32(live, t103, |j| (x1 as *mut u8).add(t261[j] as usize * 1));
		x33 = t185;
		x34 = t103;
		x35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x36 = splat64(0u64);
		let t262: R<1> = R([vandq_u32(live[0], x27[0])]);
		if any(&t262) {
			let t263: R<1> = R([vmulq_u32(t165[0], x33[0])]);
			let t264: R<1> = R([vaddq_u32(x4[0], t263[0])]);
			let t265 = splat(7u32);
			let t266 = words1(t264);
			stj_u32(t262, t265, |j| (x1 as *mut u8).add(t266[j] as usize * 1));
			let t267: R<1> = R([x13[0]]);
			let t268: R<1> = R([vaddq_u32(x33[0], t144[0])]);
			let t269: R<1> = R([vmulq_u32(t165[0], t268[0])]);
			let t270: R<1> = R([vaddq_u32(x4[0], t269[0])]);
			let t271 = words1(t270);
			stj_u32(t262, t267, |j| (x1 as *mut u8).add(t271[j] as usize * 1));
			let t272: R<1> = R([vaddq_u32(x33[0], t149[0])]);
			let t273: R<1> = R([vmulq_u32(t165[0], t272[0])]);
			let t274: R<1> = R([vaddq_u32(x4[0], t273[0])]);
			let t275 = words1(t274);
			stj_u32(t262, x14, |j| (x1 as *mut u8).add(t275[j] as usize * 1));
			let t276: R<1> = R([vaddq_u32(x33[0], t163[0])]);
			let t277: R<1> = R([vmulq_u32(t165[0], t276[0])]);
			let t278: R<1> = R([vaddq_u32(x4[0], t277[0])]);
			let t279 = splat(511u32);
			let t280 = words1(t278);
			stj_u32(t262, t279, |j| (x1 as *mut u8).add(t280[j] as usize * 1));
			let t281: R<1> = R([vaddq_u32(x33[0], t165[0])]);
			let t282: R<1> = R([vmulq_u32(t165[0], t281[0])]);
			let t283: R<1> = R([vaddq_u32(x4[0], t282[0])]);
			let t284 = words1(t283);
			stj_u32(t262, t102, |j| (x1 as *mut u8).add(t284[j] as usize * 1));
			let t285 = splat(5u32);
			let t286: R<1> = R([vaddq_u32(x33[0], t285[0])]);
			let t287: R<1> = R([vmulq_u32(t165[0], t286[0])]);
			let t288: R<1> = R([vaddq_u32(x4[0], t287[0])]);
			let t289 = words1(t288);
			stj_u32(t262, t102, |j| (x1 as *mut u8).add(t289[j] as usize * 1));
			let t290 = splat(6u32);
			let t291: R<1> = R([vaddq_u32(x33[0], t290[0])]);
			let t292: R<1> = R([vmulq_u32(t165[0], t291[0])]);
			let t293: R<1> = R([vaddq_u32(x4[0], t292[0])]);
			let t294 = words1(t293);
			stj_u32(t262, t103, |j| (x1 as *mut u8).add(t294[j] as usize * 1));
			x37 = t103;
			x38 = 0u32;
			let mut t295 = t262;
			loop {
				let t296 = splat(x38);
				let t297: R<1> = R([vcltq_u32(t296[0], x14[0])]);
				t295 = R([vandq_u32(t295[0], t297[0])]);
				if !any(&t295) { break; }
				let t298 = x8.as_mut_ptr() as *const u8;
				x40 = i54198acfb950196d(l, lid0, t295, x0, x1, t298, 0u32, x38, &mut x39);
				x41 = t103;
				let t299: R<1> = R([vaddq_u32(x33[0], t181[0])]);
				let t300 = splat(4u32.wrapping_mul(x38));
				x42 = R([vaddq_u32(t299[0], t300[0])]);
				let t301: R<1> = R([vmulq_u32(t165[0], x42[0])]);
				let t302: R<1> = R([vaddq_u32(x4[0], t301[0])]);
				let t303 = words1(t302);
				stj_u32(t295, t103, |j| (x1 as *mut u8).add(t303[j] as usize * 1));
				let t304: R<1> = R([vceqq_u32(x40[0], t144[0])]);
				let t305: R<1> = R([vandq_u32(t295[0], t304[0])]);
				if any(&t305) {
					let t306: R<1>;
					let t307 = bits(&t305);
					if t307.count_ones() <= 2 {
						let t308 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
						let t309 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
						let t310 = core::mem::transmute::<R<2>, [u32; 32]>(x39);
						let mut t311 = [0u32; 16];
						let mut t312 = t307;
						while t312 != 0 {
							let j = t312.trailing_zeros() as usize;
							t312 &= t312 - 1;
							let t313 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t308[j], t309[j], ((t310[16 + j] as u64) << 32 | t310[j] as u64) as i64);
							t311[j] = t313;
						}
						t306 = core::mem::transmute::<[u32; 16], R<1>>(t311);
					} else {
						t306 = ib4ba6d4e10d9f135(l, lid0, t305, x1, x4, x42, x39);
					}
					x43 = t306;
					let t314: R<1> = R([vcneq_u32(x43[0], t102[0])]);
					let t315: R<1> = R([vandq_u32(t305[0], t314[0])]);
					if any(&t315) {
						x40 = R([vbslq_u32(t315[0], t163[0], x40[0])]);
						let t316: R<1> = R([vaddq_u32(x43[0], t144[0])]);
						let t317: R<1> = R([vmulq_u32(t165[0], t316[0])]);
						let t318: R<1> = R([vaddq_u32(x4[0], t317[0])]);
						let t319 = ix_on(t315, t318);
						let t320 = ld_u32(x1 as *const u8, t319, 1);
						x41 = R([vbslq_u32(t315[0], t320[0], x41[0])]);
					}
					let t321: R<1> = R([vbicq_u32(t305[0], t314[0])]);
					{
						let t322: R<1>;
						let t323 = bits(&t321);
						if t323.count_ones() <= 2 {
							let mut t324 = [0u32; 16];
							let mut t325 = t323;
							while t325 != 0 {
								let j = t325.trailing_zeros() as usize;
								t325 &= t325 - 1;
								let t326 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x38);
								t324[j] = t326;
							}
							t322 = core::mem::transmute::<[u32; 16], R<1>>(t324);
						} else {
							let t327 = ia74b283322bfa4b0(l, lid0, t321, 0u32, 254u32, x38);
							t322 = splat(t327);
						}
						x41 = R([vbslq_u32(t321[0], t322[0], x41[0])]);
					}
				}
				let t328: R<1> = R([vbicq_u32(t295[0], t304[0])]);
				if any(&t328) {
					let t329: R<1> = R([vceqq_u32(x40[0], t290[0])]);
					let t330: R<1> = R([vandq_u32(t328[0], t329[0])]);
					{
						res = R([vbslq_u32(t330[0], t290[0], res[0])]);
						live = R([vbicq_u32(live[0], t330[0])]);
					}
					let t331: R<1> = R([vbicq_u32(t328[0], t329[0])]);
					if any(&t331) {
						let t332: R<1> = R([vceqq_u32(x40[0], t103[0])]);
						let t333: R<1> = R([vandq_u32(t331[0], t332[0])]);
						{
							res = R([vbslq_u32(t333[0], t181[0], res[0])]);
							live = R([vbicq_u32(live[0], t333[0])]);
						}
					}
				}
				let t334: R<1> = R([vandq_u32(t295[0], live[0])]);
				if any(&t334) {
					let t335: R<1> = R([vceqq_u32(x40[0], t165[0])]);
					let t336: R<1> = R([vceqq_u32(x40[0], t285[0])]);
					let t337: R<1> = R([vorrq_u32(t335[0], t336[0])]);
					let t338: R<1> = R([vandq_u32(t334[0], t337[0])]);
					{
						let t339 = splat(1u32.wrapping_shl(x38 as u32));
						let t340: R<1> = R([vorrq_u32(x37[0], t339[0])]);
						x37 = R([vbslq_u32(t338[0], t340[0], x37[0])]);
					}
					let t341: R<1> = R([vmulq_u32(t165[0], x42[0])]);
					let t342: R<1> = R([vaddq_u32(x4[0], t341[0])]);
					let t343 = words1(t342);
					stj_u32(t334, x40, |j| (x1 as *mut u8).add(t343[j] as usize * 1));
					let t344: R<1> = R([vaddq_u32(x42[0], t144[0])]);
					let t345: R<1> = R([vmulq_u32(t165[0], t344[0])]);
					let t346: R<1> = R([vaddq_u32(x4[0], t345[0])]);
					let t347 = words1(t346);
					stj_u32(t334, x41, |j| (x1 as *mut u8).add(t347[j] as usize * 1));
					let t348: R<1> = R([x39[0]]);
					let t349: R<1> = R([vaddq_u32(x42[0], t149[0])]);
					let t350: R<1> = R([vmulq_u32(t165[0], t349[0])]);
					let t351: R<1> = R([vaddq_u32(x4[0], t350[0])]);
					let t352 = words1(t351);
					stj_u32(t334, t348, |j| (x1 as *mut u8).add(t352[j] as usize * 1));
					let t353 = shr64(x39, 32u64 as u32);
					let t354: R<1> = R([t353[0]]);
					let t355: R<1> = R([vaddq_u32(x42[0], t163[0])]);
					let t356: R<1> = R([vmulq_u32(t165[0], t355[0])]);
					let t357: R<1> = R([vaddq_u32(x4[0], t356[0])]);
					let t358 = words1(t357);
					stj_u32(t334, t354, |j| (x1 as *mut u8).add(t358[j] as usize * 1));
				}
				let t359: R<1> = R([vandq_u32(t295[0], live[0])]);
				let t360 = x38;
				x38 = x38.wrapping_add(1u32);
				t295 = R([vandq_u32(t295[0], live[0])]);
			}
			let t361: R<1> = R([vandq_u32(t262[0], live[0])]);
			if any(&t361) {
				let t362: R<1> = R([vaddq_u32(x33[0], t265[0])]);
				let t363: R<1> = R([vmulq_u32(t165[0], t362[0])]);
				let t364: R<1> = R([vaddq_u32(x4[0], t363[0])]);
				let t365 = words1(t364);
				stj_u32(t361, x37, |j| (x1 as *mut u8).add(t365[j] as usize * 1));
				let t366: R<1> = R([vmulq_u32(t165[0], x14[0])]);
				let t367: R<1> = R([vaddq_u32(t181[0], t366[0])]);
				let t368: R<1> = R([vaddq_u32(x33[0], t367[0])]);
				x33 = R([vbslq_u32(t361[0], t368[0], x33[0])]);
				x34 = R([vbslq_u32(t361[0], t144[0], x34[0])]);
				let t369 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = R([vbslq_u32(t361[0], t369[0], x35[0])]);
			}
		}
		if any(&live) {
			let t370: R<1> = R([vandq_u32(live[0], x29[0])]);
			if any(&t370) {
				let t371 = ix_on(t370, t0);
				let t372 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t371, 56);
				let t373: R<1>;
				let t374 = bits(&t370);
				if t374.count_ones() <= 2 {
					let t375 = core::mem::transmute::<R<1>, [u32; 16]>(t372);
					let mut t376 = [0u32; 16];
					let mut t377 = t374;
					while t377 != 0 {
						let j = t377.trailing_zeros() as usize;
						t377 &= t377 - 1;
						let t378 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t375[j], 12u32);
						t376[j] = t378;
					}
					t373 = core::mem::transmute::<[u32; 16], R<1>>(t376);
				} else {
					let t379 = splat64(x1 as usize as u64);
					t373 = ie9dee7158312ecf0(l, lid0, t370, t379, t372, 12u32);
				}
				x44 = t373;
				let t380: R<1> = R([vmulq_u32(t165[0], x33[0])]);
				let t381: R<1> = R([vaddq_u32(x4[0], t380[0])]);
				let t382 = splat(7u32);
				let t383 = words1(t381);
				stj_u32(t370, t382, |j| (x1 as *mut u8).add(t383[j] as usize * 1));
				let t384 = ix_on(t370, t0);
				let t385 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t384, 56);
				let t386: R<1>;
				let t387 = bits(&t370);
				if t387.count_ones() <= 2 {
					let t388 = core::mem::transmute::<R<1>, [u32; 16]>(t385);
					let mut t389 = [0u32; 16];
					let mut t390 = t387;
					while t390 != 0 {
						let j = t390.trailing_zeros() as usize;
						t390 &= t390 - 1;
						let t391 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t388[j], 8u32);
						t389[j] = t391;
					}
					t386 = core::mem::transmute::<[u32; 16], R<1>>(t389);
				} else {
					let t392 = splat64(x1 as usize as u64);
					t386 = ie9dee7158312ecf0(l, lid0, t370, t392, t385, 8u32);
				}
				let t393: R<1>;
				let t394 = bits(&t370);
				if t394.count_ones() <= 2 {
					let t395 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let t396 = core::mem::transmute::<R<1>, [u32; 16]>(t386);
					let mut t397 = [0u32; 16];
					let mut t398 = t394;
					while t398 != 0 {
						let j = t398.trailing_zeros() as usize;
						t398 &= t398 - 1;
						let t399 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t395[j], t396[j], 0u32);
						t397[j] = t399;
					}
					t393 = core::mem::transmute::<[u32; 16], R<1>>(t397);
				} else {
					t393 = iac93a5ecc9e9f7cf(l, lid0, t370, x2, t386, t103);
				}
				let t400: R<1> = R([vaddq_u32(x33[0], t144[0])]);
				let t401: R<1> = R([vmulq_u32(t165[0], t400[0])]);
				let t402: R<1> = R([vaddq_u32(x4[0], t401[0])]);
				let t403 = words1(t402);
				stj_u32(t370, t393, |j| (x1 as *mut u8).add(t403[j] as usize * 1));
				let t404: R<1> = R([vaddq_u32(x44[0], t144[0])]);
				let t405: R<1> = R([vaddq_u32(x33[0], t149[0])]);
				let t406: R<1> = R([vmulq_u32(t165[0], t405[0])]);
				let t407: R<1> = R([vaddq_u32(x4[0], t406[0])]);
				let t408 = words1(t407);
				stj_u32(t370, t404, |j| (x1 as *mut u8).add(t408[j] as usize * 1));
				let t409: R<1> = R([vaddq_u32(x33[0], t163[0])]);
				let t410: R<1> = R([vmulq_u32(t165[0], t409[0])]);
				let t411: R<1> = R([vaddq_u32(x4[0], t410[0])]);
				let t412 = splat(511u32);
				let t413 = words1(t411);
				stj_u32(t370, t412, |j| (x1 as *mut u8).add(t413[j] as usize * 1));
				let t414 = ix_on(t370, t0);
				let t415 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t414, 56);
				let t416: R<1>;
				let t417 = bits(&t370);
				if t417.count_ones() <= 2 {
					let t418 = core::mem::transmute::<R<1>, [u32; 16]>(t415);
					let mut t419 = [0u32; 16];
					let mut t420 = t417;
					while t420 != 0 {
						let j = t420.trailing_zeros() as usize;
						t420 &= t420 - 1;
						let t421 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t418[j], 0u32);
						t419[j] = t421;
					}
					t416 = core::mem::transmute::<[u32; 16], R<1>>(t419);
				} else {
					let t422 = splat64(x1 as usize as u64);
					t416 = ie9dee7158312ecf0(l, lid0, t370, t422, t415, 0u32);
				}
				let t423: R<1> = R([vaddq_u32(x33[0], t165[0])]);
				let t424: R<1> = R([vmulq_u32(t165[0], t423[0])]);
				let t425: R<1> = R([vaddq_u32(x4[0], t424[0])]);
				let t426 = words1(t425);
				stj_u32(t370, t416, |j| (x1 as *mut u8).add(t426[j] as usize * 1));
				let t427 = splat(5u32);
				let t428: R<1> = R([vaddq_u32(x33[0], t427[0])]);
				let t429: R<1> = R([vmulq_u32(t165[0], t428[0])]);
				let t430: R<1> = R([vaddq_u32(x4[0], t429[0])]);
				let t431 = splat(4294967293u32);
				let t432 = words1(t430);
				stj_u32(t370, t431, |j| (x1 as *mut u8).add(t432[j] as usize * 1));
				let t433 = splat(6u32);
				let t434: R<1> = R([vaddq_u32(x33[0], t433[0])]);
				let t435: R<1> = R([vmulq_u32(t165[0], t434[0])]);
				let t436: R<1> = R([vaddq_u32(x4[0], t435[0])]);
				let t437 = words1(t436);
				stj_u32(t370, t103, |j| (x1 as *mut u8).add(t437[j] as usize * 1));
				let t438: R<1> = R([vaddq_u32(x33[0], t382[0])]);
				let t439: R<1> = R([vmulq_u32(t165[0], t438[0])]);
				let t440: R<1> = R([vaddq_u32(x4[0], t439[0])]);
				let t441 = words1(t440);
				stj_u32(t370, t103, |j| (x1 as *mut u8).add(t441[j] as usize * 1));
				x45 = 0u32;
				let mut t442 = t370;
				loop {
					let t443 = splat(x45);
					let t444: R<1> = R([vcleq_u32(t443[0], x44[0])]);
					t442 = R([vandq_u32(t442[0], t444[0])]);
					if !any(&t442) { break; }
					let t445: R<1> = R([vaddq_u32(x33[0], t181[0])]);
					let t446 = splat(4u32.wrapping_mul(x45));
					x46 = R([vaddq_u32(t445[0], t446[0])]);
					let t447 = splat(x45);
					let t448: R<1> = R([vcltq_u32(t447[0], x44[0])]);
					let mut t449 = Z2;
					let t450: R<1> = R([vandq_u32(t442[0], t448[0])]);
					let t451: R<1> = R([vbicq_u32(t442[0], t448[0])]);
					if any(&t450) {
						let t452 = ix_on(t450, t0);
						let t453 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t452, 56);
						let t454: R<2>;
						let t455 = bits(&t450);
						if t455.count_ones() <= 2 {
							let t456 = core::mem::transmute::<R<1>, [u32; 16]>(t453);
							let mut t457 = [0u32; 32];
							let mut t458 = t455;
							while t458 != 0 {
								let j = t458.trailing_zeros() as usize;
								t458 &= t458 - 1;
								let t459 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t456[j], x45);
								let t460: u64 = t459 as u64;
								t457[j] = t460 as u32;
								t457[16 + j] = (t460 >> 32) as u32;
							}
							t454 = core::mem::transmute::<[u32; 32], R<2>>(t457);
						} else {
							let t461 = splat64(x1 as usize as u64);
							let t462 = splat(x45);
							t454 = i3fd641322d540b7c(l, lid0, t450, t461, t453, t462);
						}
						t449 = R(core::array::from_fn(|r| vbslq_u32(t450[0], t454[r], t449[r])));
					}
					{
						t449 = R(core::array::from_fn(|r| vbslq_u32(t451[0], t47[r], t449[r])));
					}
					x47 = t449;
					let t463 = splat(x45);
					let t464: R<1> = R([vcltq_u32(t463[0], x44[0])]);
					let mut t465 = Z1;
					let t466: R<1> = R([vandq_u32(t442[0], t464[0])]);
					let t467: R<1> = R([vbicq_u32(t442[0], t464[0])]);
					{
						t465 = R([vbslq_u32(t466[0], t144[0], t465[0])]);
					}
					{
						t465 = R([vbslq_u32(t467[0], t433[0], t465[0])]);
					}
					let t468: R<1> = R([vmulq_u32(t165[0], x46[0])]);
					let t469: R<1> = R([vaddq_u32(x4[0], t468[0])]);
					let t470 = words1(t469);
					stj_u32(t442, t465, |j| (x1 as *mut u8).add(t470[j] as usize * 1));
					let t471 = splat(x45);
					let t472: R<1> = R([vcltq_u32(t471[0], x44[0])]);
					let mut t473 = Z1;
					let t474: R<1> = R([vandq_u32(t442[0], t472[0])]);
					let t475: R<1> = R([vbicq_u32(t442[0], t472[0])]);
					if any(&t474) {
						let t476: R<1>;
						let t477 = bits(&t474);
						if t477.count_ones() <= 2 {
							let mut t478 = [0u32; 16];
							let mut t479 = t477;
							while t479 != 0 {
								let j = t479.trailing_zeros() as usize;
								t479 &= t479 - 1;
								let t480 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x45);
								t478[j] = t480;
							}
							t476 = core::mem::transmute::<[u32; 16], R<1>>(t478);
						} else {
							let t481 = ia74b283322bfa4b0(l, lid0, t474, 0u32, 254u32, x45);
							t476 = splat(t481);
						}
						t473 = R([vbslq_u32(t474[0], t476[0], t473[0])]);
					}
					{
						t473 = R([vbslq_u32(t475[0], t103[0], t473[0])]);
					}
					let t482: R<1> = R([vaddq_u32(x46[0], t144[0])]);
					let t483: R<1> = R([vmulq_u32(t165[0], t482[0])]);
					let t484: R<1> = R([vaddq_u32(x4[0], t483[0])]);
					let t485 = words1(t484);
					stj_u32(t442, t473, |j| (x1 as *mut u8).add(t485[j] as usize * 1));
					let t486: R<1> = R([x47[0]]);
					let t487: R<1> = R([vaddq_u32(x46[0], t149[0])]);
					let t488: R<1> = R([vmulq_u32(t165[0], t487[0])]);
					let t489: R<1> = R([vaddq_u32(x4[0], t488[0])]);
					let t490 = words1(t489);
					stj_u32(t442, t486, |j| (x1 as *mut u8).add(t490[j] as usize * 1));
					let t491 = shr64(x47, 32u64 as u32);
					let t492: R<1> = R([t491[0]]);
					let t493: R<1> = R([vaddq_u32(x46[0], t163[0])]);
					let t494: R<1> = R([vmulq_u32(t165[0], t493[0])]);
					let t495: R<1> = R([vaddq_u32(x4[0], t494[0])]);
					let t496 = words1(t495);
					stj_u32(t442, t492, |j| (x1 as *mut u8).add(t496[j] as usize * 1));
					let t497: R<1> = R([vandq_u32(t442[0], live[0])]);
					let t498 = x45;
					x45 = x45.wrapping_add(1u32);
				}
				let t499: R<1> = R([vaddq_u32(x44[0], t144[0])]);
				let t500: R<1> = R([vmulq_u32(t165[0], t499[0])]);
				let t501: R<1> = R([vaddq_u32(t181[0], t500[0])]);
				let t502: R<1> = R([vaddq_u32(x33[0], t501[0])]);
				x33 = R([vbslq_u32(t370[0], t502[0], x33[0])]);
				x34 = R([vbslq_u32(t370[0], t144[0], x34[0])]);
				let t503 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x35 = R([vbslq_u32(t370[0], t503[0], x35[0])]);
			}
			x48 = 0u32;
			let mut t504 = live;
			loop {
				let t505 = splat(x48);
				let t506: R<1> = R([vcltq_u32(t505[0], x11[0])]);
				t504 = R([vandq_u32(t504[0], t506[0])]);
				if !any(&t504) { break; }
				let mut t507 = Z1;
				x49 = t102;
				let t508: R<1> = R([vcneq_u32(x24[0], t102[0])]);
				let t509: R<1> = R([vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t508[0])]);
				let t510: R<1> = R([vandq_u32(t504[0], t509[0])]);
				{
					x49 = R([vbslq_u32(t510[0], x24[0], x49[0])]);
				}
				let t511: R<1> = R([vbicq_u32(t504[0], t509[0])]);
				if any(&t511) {
					let t512: R<1> = R([vcneq_u32(x24[0], t102[0])]);
					let t513: R<1> = R([vorrq_u32(vdupq_n_u32(if x48 > 0u32 { u32::MAX } else { 0 }), t512[0])]);
					x50 = R([vorrq_u32(t513[0], x30[0])]);
					x51 = 0u32;
					let mut t514 = t511;
					loop {
						let t515 = splat(x51);
						let t516: R<1> = R([vcltq_u32(t515[0], x11[0])]);
						let t517: R<1> = R([vceqq_u32(x49[0], t102[0])]);
						let t518: R<1> = R([vandq_u32(t516[0], t517[0])]);
						let t519: R<1> = R([vandq_u32(t518[0], x50[0])]);
						t514 = R([vandq_u32(t514[0], t519[0])]);
						if !any(&t514) { break; }
						let t520 = shr64(x36, (x51 as u64) as u32);
						let t521: R<1> = R([vandq_u32(t520[0], t144[0])]);
						let t522 = eq64(cat_w(t521, Z1), splat64(0u64));
						let t523: R<1> = R([vandq_u32(t514[0], t522[0])]);
						let mut t524: R<1> = t522;
						if any(&t523) {
							let t525 = if209ec26afbb86a4(l, lid0, t523, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x33, x51, x12, x27, x13);
							t524 = R([vbslq_u32(t523[0], t525[0], t524[0])]);
						}
						let t526: R<1> = R([vandq_u32(t514[0], t524[0])]);
						{
							let t527 = splat(x51);
							x49 = R([vbslq_u32(t526[0], t527[0], x49[0])]);
						}
						let t528: R<1> = R([vandq_u32(t514[0], live[0])]);
						let t529 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t530: R<1> = R([vceqq_u32(x49[0], t102[0])]);
					let t531: R<1> = R([vandq_u32(t511[0], t530[0])]);
					if any(&t531) {
						x52 = 0u32;
						let mut t532 = t531;
						loop {
							let t533 = splat(x52);
							let t534: R<1> = R([vcltq_u32(t533[0], x11[0])]);
							let t535: R<1> = R([vceqq_u32(x49[0], t102[0])]);
							let t536: R<1> = R([vandq_u32(t534[0], t535[0])]);
							t532 = R([vandq_u32(t532[0], t536[0])]);
							if !any(&t532) { break; }
							let t537 = shr64(x36, (x52 as u64) as u32);
							let t538: R<1> = R([vandq_u32(t537[0], t144[0])]);
							let t539 = eq64(cat_w(t538, Z1), splat64(0u64));
							let t540: R<1> = R([vandq_u32(t532[0], t539[0])]);
							let mut t541: R<1> = t539;
							if any(&t540) {
								let t542 = splat(x52);
								let t543 = i749a2dc0ee18b03c(l, lid0, t540, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t542, x36, x4, x33);
								let t544: R<1> = R([vmvnq_u32(t543[0])]);
								t541 = R([vbslq_u32(t540[0], t544[0], t541[0])]);
							}
							let t545: R<1> = R([vandq_u32(t532[0], t541[0])]);
							{
								let t546 = splat(x52);
								x49 = R([vbslq_u32(t545[0], t546[0], x49[0])]);
							}
							let t547: R<1> = R([vandq_u32(t532[0], live[0])]);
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
									let t552 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
									let mut x11_j: u32 = t552[j];
									let t553 = core::mem::transmute::<R<2>, [u32; 32]>(x36);
									let mut x36_j: u64 = (t553[16 + j] as u64) << 32 | t553[j] as u64;
									let t554 = core::mem::transmute::<R<1>, [u32; 16]>(x49);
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
									let mut t557 = words1(x49);
									t557[j] = x49_j as u32;
									x49 = regs1(t557);
								}
								break;
							}
							let t558 = splat(x53);
							let t559: R<1> = R([vcltq_u32(t558[0], x11[0])]);
							let t560: R<1> = R([vceqq_u32(x49[0], t102[0])]);
							let t561: R<1> = R([vandq_u32(t559[0], t560[0])]);
							t549 = R([vandq_u32(t549[0], t561[0])]);
							if !any(&t549) { break; }
							let t562 = shr64(x36, (x53 as u64) as u32);
							let t563: R<1> = R([vandq_u32(t562[0], t144[0])]);
							let t564 = eq64(cat_w(t563, Z1), splat64(0u64));
							let t565: R<1> = R([vandq_u32(t549[0], t564[0])]);
							{
								let t566 = splat(x53);
								x49 = R([vbslq_u32(t565[0], t566[0], x49[0])]);
							}
							let t567: R<1> = R([vandq_u32(t549[0], live[0])]);
							let t568 = x53;
							x53 = x53.wrapping_add(1u32);
						}
						let mut t569 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t569 = i0cb45a30643c6368(l, lid0, t531, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x49);
						}
						let t570: R<1> = R([vandq_u32(t531[0], t569[0])]);
						if any(&t570) {
							x54 = t102;
							x55 = 0u32;
							let mut t571 = t570;
							loop {
								let t572: R<1> = R([vceqq_u32(x54[0], t102[0])]);
								let t573: R<1> = R([vandq_u32(vdupq_n_u32(if x55 < 64u32 { u32::MAX } else { 0 }), t572[0])]);
								t571 = R([vandq_u32(t571[0], t573[0])]);
								if !any(&t571) { break; }
								let t574 = splat(x55);
								let t575: R<1> = R([vaddq_u32(x6[0], t574[0])]);
								let t576 = ix_on(t571, t575);
								x56 = ld_u8(x5 as *const u8, t576, 1);
								let t577: R<1> = R([vcltq_u32(x56[0], x11[0])]);
								let t578: R<1> = R([x56[0]]);
								let t579 = shrv64(x36, t578);
								let t580: R<1> = R([vandq_u32(t579[0], t144[0])]);
								let t581 = eq64(cat_w(t580, Z1), splat64(0u64));
								let t582: R<1> = R([vandq_u32(t577[0], t581[0])]);
								let t583: R<1> = R([vandq_u32(t571[0], t582[0])]);
								let mut t584: R<1> = t582;
								if any(&t583) {
									let t585 = i0cb45a30643c6368(l, lid0, t583, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56);
									t584 = R([vbslq_u32(t583[0], t585[0], t584[0])]);
								}
								let t586: R<1> = R([vandq_u32(t571[0], t584[0])]);
								let mut t587: R<1> = t584;
								if any(&t586) {
									let t588 = i749a2dc0ee18b03c(l, lid0, t586, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x56, x36, x4, x33);
									let t589: R<1> = R([vmvnq_u32(t588[0])]);
									t587 = R([vbslq_u32(t586[0], t589[0], t587[0])]);
								}
								let t590: R<1> = R([vandq_u32(t571[0], t587[0])]);
								{
									x54 = R([vbslq_u32(t590[0], x56[0], x54[0])]);
								}
								let t591: R<1> = R([vandq_u32(t571[0], live[0])]);
								let t592 = x55;
								x55 = x55.wrapping_add(1u32);
							}
							let t593: R<1> = R([vcneq_u32(x54[0], t102[0])]);
							let t594: R<1> = R([vandq_u32(t570[0], t593[0])]);
							{
								x49 = R([vbslq_u32(t594[0], x54[0], x49[0])]);
							}
						}
					}
				}
				let t595: R<1> = R([x49[0]]);
				let t596 = shlv64(splat64(1u64), t595);
				let t597 = x36 | t596;
				x36 = R(core::array::from_fn(|r| vbslq_u32(t504[0], t597[r], x36[r])));
				let t598 = splat64(x1 as usize as u64);
				x57 = if09df28f13056d39(l, lid0, t504, x0, t598, x8.as_mut_ptr() as *const u8, 0u32, x49);
				let t599 = splat64(x1 as usize as u64);
				let t600 = x8.as_mut_ptr() as *const u8;
				i523da98b349c06f2(l, lid0, t504, x0, t599, t600, 0u32, x57, &mut x58, &mut x59);
				let t601 = splat64(x1 as usize as u64);
				x60 = i1467b72aca7ebddf(l, lid0, t504, x0, t601, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t602 = splat64(x1 as usize as u64);
				x61 = i60f58395fe63a21b(l, lid0, t504, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t603 = splat64(x1 as usize as u64);
				x62 = ie308080c1241251d(l, lid0, t504, x0, t603, x8.as_mut_ptr() as *const u8, 0u32, x57);
				let t604 = eq64(x60, x18);
				let t605: R<1> = R([vandq_u32(t504[0], t604[0])]);
				if any(&t605) {
					x63 = x33;
					x64 = i28e5fe6ed2c6152d(l, lid0, t605, x0, x1, x4, x33, x9, x10, x57, &mut x34, &mut x63);
					let t606: R<1> = R([vcneq_u32(x64[0], t103[0])]);
					let t607: R<1> = R([vandq_u32(t605[0], t606[0])]);
					{
						res = R([vbslq_u32(t607[0], x64[0], res[0])]);
						live = R([vbicq_u32(live[0], t607[0])]);
					}
					let t608: R<1> = R([vbicq_u32(vandq_u32(t605[0], live[0]), t507[0])]);
					if any(&t608) {
						x33 = R([vbslq_u32(t608[0], x63[0], x33[0])]);
						t507 = R([vorrq_u32(t507[0], t608[0])]);
					}
				}
				let t609: R<1> = R([vbicq_u32(vandq_u32(t504[0], live[0]), t507[0])]);
				if any(&t609) {
					let t610: R<1> = R([vcneq_u32(x24[0], t102[0])]);
					x65 = R([vandq_u32(vdupq_n_u32(if x48 == 0u32 { u32::MAX } else { 0 }), t610[0])]);
					let t611: R<1> = R([vceqq_u32(x24[0], t102[0])]);
					let t612 = eq64(x60, x16);
					let t613: R<1> = R([vorrq_u32(t611[0], t612[0])]);
					let mut t614 = Z1;
					let t615: R<1> = R([vandq_u32(t609[0], t613[0])]);
					let t616: R<1> = R([vbicq_u32(t609[0], t613[0])]);
					{
						t614 = R([vbslq_u32(t615[0], t103[0], t614[0])]);
					}
					{
						let mut t617 = Z1;
						let t618: R<1> = R([vandq_u32(t616[0], x65[0])]);
						let t619: R<1> = R([vbicq_u32(t616[0], x65[0])]);
						{
							t617 = R([vbslq_u32(t618[0], t149[0], t617[0])]);
						}
						{
							let t620: R<1> = R([vcltq_u32(x49[0], x24[0])]);
							let mut t621 = Z1;
							let t622: R<1> = R([vandq_u32(t619[0], t620[0])]);
							let t623: R<1> = R([vbicq_u32(t619[0], t620[0])]);
							{
								t621 = R([vbslq_u32(t622[0], t165[0], t621[0])]);
							}
							{
								t621 = R([vbslq_u32(t623[0], t163[0], t621[0])]);
							}
							t617 = R([vbslq_u32(t619[0], t621[0], t617[0])]);
						}
						t614 = R([vbslq_u32(t616[0], t617[0], t614[0])]);
					}
					x66 = t614;
					x67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x68 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x69 = 0u32;
					let mut t624 = t609;
					loop {
						let t625 = splat(x69);
						let t626: R<1> = R([vcltq_u32(t625[0], x62[0])]);
						t624 = R([vandq_u32(t624[0], t626[0])]);
						if !any(&t624) { break; }
						let t627 = splat64(x1 as usize as u64);
						let t628 = splat(x69);
						let t629 = x8.as_mut_ptr() as *const u8;
						x71 = idfd3c1c447bc1299(l, lid0, t624, x0, t627, t629, 0u32, x57, t628, &mut x70);
						let t630: R<1> = R([vceqq_u32(x71[0], t103[0])]);
						let t631: R<1> = R([vandq_u32(t624[0], t630[0])]);
						{
							res = R([vbslq_u32(t631[0], t181[0], res[0])]);
							live = R([vbicq_u32(live[0], t631[0])]);
						}
						let t632: R<1> = R([vandq_u32(t624[0], live[0])]);
						if any(&t632) {
							let t633: R<1> = R([vceqq_u32(x71[0], t144[0])]);
							let t634: R<1> = R([vandq_u32(t632[0], t633[0])]);
							let mut t635: R<1> = t633;
							if any(&t634) {
								let t636: R<1>;
								let t637 = bits(&t634);
								if t637.count_ones() <= 2 {
									let t638 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
									let t639 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
									let t640 = core::mem::transmute::<R<2>, [u32; 32]>(x70);
									let mut t641 = [0u32; 16];
									let mut t642 = t637;
									while t642 != 0 {
										let j = t642.trailing_zeros() as usize;
										t642 &= t642 - 1;
										let t643 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t638[j], t639[j], ((t640[16 + j] as u64) << 32 | t640[j] as u64) as i64);
										t641[j] = t643;
									}
									t636 = core::mem::transmute::<[u32; 16], R<1>>(t641);
								} else {
									t636 = ib4ba6d4e10d9f135(l, lid0, t634, x1, x4, x33, x70);
								}
								let t644: R<1> = R([vceqq_u32(t636[0], t102[0])]);
								t635 = R([vbslq_u32(t634[0], t644[0], t635[0])]);
							}
							let t645: R<1> = R([vandq_u32(t632[0], t635[0])]);
							{
								let t646 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x67 = R([vbslq_u32(t645[0], t646[0], x67[0])]);
							}
							let t647 = splat(6u32);
							let t648: R<1> = R([vceqq_u32(x71[0], t647[0])]);
							let t649: R<1> = R([vandq_u32(t632[0], t648[0])]);
							{
								let t650 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x68 = R([vbslq_u32(t649[0], t650[0], x68[0])]);
							}
						}
						let t651: R<1> = R([vandq_u32(t624[0], live[0])]);
						let t652 = x69;
						x69 = x69.wrapping_add(1u32);
						t624 = R([vandq_u32(t624[0], live[0])]);
					}
					let t653: R<1> = R([vbicq_u32(vandq_u32(t609[0], live[0]), t507[0])]);
					if any(&t653) {
						let t654 = eq64(x60, x16);
						let mut t655 = Z1;
						let t656: R<1> = R([vandq_u32(t653[0], t654[0])]);
						let t657: R<1> = R([vbicq_u32(t653[0], t654[0])]);
						{
							t655 = R([vbslq_u32(t656[0], t102[0], t655[0])]);
						}
						if any(&t657) {
							let t658: R<1>;
							let t659 = bits(&t657);
							if t659.count_ones() <= 2 {
								let t660 = core::mem::transmute::<R<2>, [u32; 32]>(x61);
								let t661 = core::mem::transmute::<R<1>, [u32; 16]>(x62);
								let mut t662 = [0u32; 16];
								let mut t663 = t659;
								while t663 != 0 {
									let j = t663.trailing_zeros() as usize;
									t663 &= t663 - 1;
									let t664 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t660[16 + j] as u64) << 32 | t660[j] as u64) as i64, t661[j]);
									t662[j] = t664;
								}
								t658 = core::mem::transmute::<[u32; 16], R<1>>(t662);
							} else {
								let t665 = splat64(x1 as usize as u64);
								t658 = i038018cbe473ba35(l, lid0, t657, t665, x61, x62);
							}
							t655 = R([vbslq_u32(t657[0], t658[0], t655[0])]);
						}
						x72 = t655;
						x75 = t103;
						let t666 = eq64(x60, x16);
						let t667: R<1> = R([vandq_u32(t653[0], t666[0])]);
						if any(&t667) {
							x76 = t102;
							x77 = 0u32;
							let mut t668 = t667;
							loop {
								let t669: R<1> = R([vceqq_u32(x76[0], t102[0])]);
								let t670: R<1> = R([vandq_u32(vdupq_n_u32(if x77 < 6u32 { u32::MAX } else { 0 }), t669[0])]);
								t668 = R([vandq_u32(t668[0], t670[0])]);
								if !any(&t668) { break; }
								let t671: R<2>;
								let t672 = bits(&t668);
								if t672.count_ones() <= 2 {
									let mut t673 = [0u32; 32];
									let mut t674 = t672;
									while t674 != 0 {
										let j = t674.trailing_zeros() as usize;
										t674 &= t674 - 1;
										let t675 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
										let t676: u64 = t675 as u64;
										t673[j] = t676 as u32;
										t673[16 + j] = (t676 >> 32) as u32;
									}
									t671 = core::mem::transmute::<[u32; 32], R<2>>(t673);
								} else {
									let t677 = i33c18fc931fb820f(l, lid0, t668, x1, 7u32.wrapping_add(x77));
									t671 = splat64(t677 as u64);
								}
								let t678 = ne64(t671, splat64(0i64 as u64));
								let t679: R<1> = R([vandq_u32(t668[0], t678[0])]);
								let mut t680: R<1> = t678;
								if any(&t679) {
									let t681: R<2>;
									let t682 = bits(&t679);
									if t682.count_ones() <= 2 {
										let mut t683 = [0u32; 32];
										let mut t684 = t682;
										while t684 != 0 {
											let j = t684.trailing_zeros() as usize;
											t684 &= t684 - 1;
											let t685 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x77));
											let t686: u64 = t685 as u64;
											t683[j] = t686 as u32;
											t683[16 + j] = (t686 >> 32) as u32;
										}
										t681 = core::mem::transmute::<[u32; 32], R<2>>(t683);
									} else {
										let t687 = i33c18fc931fb820f(l, lid0, t679, x1, 7u32.wrapping_add(x77));
										t681 = splat64(t687 as u64);
									}
									let t688 = eq64(t681, x61);
									t680 = R([vbslq_u32(t679[0], t688[0], t680[0])]);
								}
								let t689: R<1> = R([vandq_u32(t668[0], t680[0])]);
								{
									let t690 = splat(x77);
									x76 = R([vbslq_u32(t689[0], t690[0], x76[0])]);
								}
								let t691: R<1> = R([vandq_u32(t668[0], live[0])]);
								let t692 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t693: R<1> = R([vceqq_u32(x76[0], t102[0])]);
							let t694: R<1> = R([vandq_u32(t667[0], t693[0])]);
							{
								let t695 = splat(7u32);
								res = R([vbslq_u32(t694[0], t695[0], res[0])]);
								live = R([vbicq_u32(live[0], t694[0])]);
							}
							let t696: R<1> = R([vbicq_u32(vandq_u32(t667[0], live[0]), t507[0])]);
							if any(&t696) {
								let t697: R<1> = R([vorrq_u32(x67[0], x68[0])]);
								let t698: R<1> = R([vandq_u32(t696[0], t697[0])]);
								{
									let t699 = splat(5u32);
									res = R([vbslq_u32(t698[0], t699[0], res[0])]);
									live = R([vbicq_u32(live[0], t698[0])]);
								}
								let t700: R<1> = R([vbicq_u32(vandq_u32(t696[0], live[0]), t507[0])]);
								if any(&t700) {
									let t701 = splat(5u32);
									x73 = R([vbslq_u32(t700[0], t701[0], x73[0])]);
									x74 = R([vbslq_u32(t700[0], x76[0], x74[0])]);
								}
							}
						}
						let t702: R<1> = R([vbicq_u32(t653[0], t666[0])]);
						if any(&t702) {
							let t703 = eq64(x60, x17);
							let t704: R<1> = R([vandq_u32(t702[0], t703[0])]);
							if any(&t704) {
								let t705: R<1> = R([vmvnq_u32(x65[0])]);
								let t706: R<1> = R([vandq_u32(t705[0], x67[0])]);
								let t707: R<1> = R([vandq_u32(t704[0], t706[0])]);
								{
									res = R([vbslq_u32(t707[0], t165[0], res[0])]);
									live = R([vbicq_u32(live[0], t707[0])]);
								}
								let t708: R<1> = R([vbicq_u32(vandq_u32(t704[0], live[0]), t507[0])]);
								if any(&t708) {
									let mut t709 = Z1;
									let t710: R<1> = R([vandq_u32(t708[0], x65[0])]);
									let t711: R<1> = R([vbicq_u32(t708[0], x65[0])]);
									{
										t709 = R([vbslq_u32(t710[0], t144[0], t709[0])]);
									}
									{
										t709 = R([vbslq_u32(t711[0], t165[0], t709[0])]);
									}
									x73 = R([vbslq_u32(t708[0], t709[0], x73[0])]);
									let t712: R<1> = R([vceqq_u32(x72[0], t102[0])]);
									let mut t713 = Z1;
									let t714: R<1> = R([vandq_u32(t708[0], t712[0])]);
									let t715: R<1> = R([vbicq_u32(t708[0], t712[0])]);
									{
										let t716 = splat(255u32);
										t713 = R([vbslq_u32(t714[0], t716[0], t713[0])]);
									}
									{
										t713 = R([vbslq_u32(t715[0], x72[0], t713[0])]);
									}
									x74 = R([vbslq_u32(t708[0], t713[0], x74[0])]);
									x75 = R([vbslq_u32(t708[0], t144[0], x75[0])]);
								}
							}
							let t717: R<1> = R([vbicq_u32(t702[0], t703[0])]);
							if any(&t717) {
								let t718: R<1> = R([vmvnq_u32(x12[0])]);
								let t719: R<1> = R([vandq_u32(x68[0], t718[0])]);
								let t720: R<1> = R([vmvnq_u32(x27[0])]);
								let t721: R<1> = R([vandq_u32(t719[0], t720[0])]);
								let t722: R<1> = R([vorrq_u32(x67[0], t721[0])]);
								let t723: R<1> = R([vbicq_u32(t717[0], t722[0])]);
								let mut t724: R<1> = t722;
								if any(&t723) {
									let t725: R<1> = R([vmvnq_u32(x12[0])]);
									let t726: R<1> = R([vandq_u32(t723[0], t725[0])]);
									let mut t727: R<1> = t725;
									if any(&t726) {
										let t728 = eq64(x61, x13);
										let t729: R<1> = R([vbicq_u32(t726[0], t728[0])]);
										let mut t730: R<1> = t728;
										if any(&t729) {
											let t731 = ia1123f684fd932c7(l, lid0, t729, x0, x61);
											t730 = R([vbslq_u32(t729[0], t731[0], t730[0])]);
										}
										t727 = R([vbslq_u32(t726[0], t730[0], t727[0])]);
									}
									t724 = R([vbslq_u32(t723[0], t727[0], t724[0])]);
								}
								x78 = t724;
								let t732: R<1> = R([vandq_u32(x78[0], x35[0])]);
								let t733: R<1> = R([vorrq_u32(x65[0], t732[0])]);
								let mut t734 = Z1;
								let t735: R<1> = R([vandq_u32(t717[0], t733[0])]);
								let t736: R<1> = R([vbicq_u32(t717[0], t733[0])]);
								{
									t734 = R([vbslq_u32(t735[0], t144[0], t734[0])]);
								}
								{
									let mut t737 = Z1;
									let t738: R<1> = R([vandq_u32(t736[0], x78[0])]);
									let t739: R<1> = R([vbicq_u32(t736[0], x78[0])]);
									{
										t737 = R([vbslq_u32(t738[0], t149[0], t737[0])]);
									}
									{
										t737 = R([vbslq_u32(t739[0], t163[0], t737[0])]);
									}
									t734 = R([vbslq_u32(t736[0], t737[0], t734[0])]);
								}
								x73 = R([vbslq_u32(t717[0], t734[0], x73[0])]);
								let t740: R<1> = R([vceqq_u32(x72[0], t102[0])]);
								let mut t741 = Z1;
								let t742: R<1> = R([vandq_u32(t717[0], t740[0])]);
								let t743: R<1> = R([vbicq_u32(t717[0], t740[0])]);
								{
									let t744 = splat(255u32);
									t741 = R([vbslq_u32(t742[0], t744[0], t741[0])]);
								}
								{
									t741 = R([vbslq_u32(t743[0], x72[0], t741[0])]);
								}
								x74 = R([vbslq_u32(t717[0], t741[0], x74[0])]);
							}
						}
						let t745: R<1> = R([vbicq_u32(vandq_u32(t653[0], live[0]), t507[0])]);
						if any(&t745) {
							x79 = t102;
							x80 = splat(255u32);
							let t746: R<1> = R([vceqq_u32(x73[0], t144[0])]);
							let t747: R<1> = R([vceqq_u32(x73[0], t149[0])]);
							let t748: R<1> = R([vorrq_u32(t746[0], t747[0])]);
							let t749: R<1> = R([vandq_u32(t745[0], t748[0])]);
							if any(&t749) {
								let t750: R<1> = R([vceqq_u32(x72[0], t102[0])]);
								let mut t751 = Z1;
								let t752: R<1> = R([vandq_u32(t749[0], t750[0])]);
								let t753: R<1> = R([vbicq_u32(t749[0], t750[0])]);
								{
									t751 = R([vbslq_u32(t752[0], t102[0], t751[0])]);
								}
								if any(&t753) {
									let t754: R<1>;
									let t755 = bits(&t753);
									if t755.count_ones() <= 2 {
										let t756 = core::mem::transmute::<R<1>, [u32; 16]>(x72);
										let mut t757 = [0u32; 16];
										let mut t758 = t755;
										while t758 != 0 {
											let j = t758.trailing_zeros() as usize;
											t758 &= t758 - 1;
											let t759 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t756[j]);
											t757[j] = t759;
										}
										t754 = core::mem::transmute::<[u32; 16], R<1>>(t757);
									} else {
										t754 = i353605ab1b6da8e1(l, lid0, t753, x72);
									}
									t751 = R([vbslq_u32(t753[0], t754[0], t751[0])]);
								}
								x81 = t751;
								x82 = t102;
								let t760: R<1> = R([vcneq_u32(x81[0], t102[0])]);
								let t761: R<1> = R([vandq_u32(t749[0], t760[0])]);
								if any(&t761) {
									let t762 = splat64(x1 as usize as u64);
									let t763 = x8.as_mut_ptr() as *const u8;
									let t764 = idfd3c1c447bc1299(l, lid0, t761, x0, t762, t763, 0u32, x57, x81, &mut x83);
									let t765: R<1> = R([vceqq_u32(t764[0], t144[0])]);
									let t766: R<1> = R([vandq_u32(t761[0], t765[0])]);
									if any(&t766) {
										let t767: R<1>;
										let t768 = bits(&t766);
										if t768.count_ones() <= 2 {
											let t769 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t770 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
											let t771 = core::mem::transmute::<R<2>, [u32; 32]>(x83);
											let mut t772 = [0u32; 16];
											let mut t773 = t768;
											while t773 != 0 {
												let j = t773.trailing_zeros() as usize;
												t773 &= t773 - 1;
												let t774 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t769[j], t770[j], ((t771[16 + j] as u64) << 32 | t771[j] as u64) as i64);
												t772[j] = t774;
											}
											t767 = core::mem::transmute::<[u32; 16], R<1>>(t772);
										} else {
											t767 = ib4ba6d4e10d9f135(l, lid0, t766, x1, x4, x33, x83);
										}
										x84 = t767;
										let t775: R<1> = R([vcneq_u32(x84[0], t102[0])]);
										let t776: R<1> = R([vandq_u32(t766[0], t775[0])]);
										if any(&t776) {
											let t777: R<1> = R([vaddq_u32(x84[0], t144[0])]);
											let t778: R<1> = R([vmulq_u32(t165[0], t777[0])]);
											let t779: R<1> = R([vaddq_u32(x4[0], t778[0])]);
											let t780 = ix_on(t776, t779);
											x85 = ld_u32(x1 as *const u8, t780, 1);
											let t781: R<1>;
											let t782 = bits(&t776);
											if t782.count_ones() <= 2 {
												let t783 = core::mem::transmute::<R<1>, [u32; 16]>(x85);
												let mut t784 = [0u32; 16];
												let mut t785 = t782;
												while t785 != 0 {
													let j = t785.trailing_zeros() as usize;
													t785 &= t785 - 1;
													let t786 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t783[j]);
													t784[j] = t786;
												}
												t781 = core::mem::transmute::<[u32; 16], R<1>>(t784);
											} else {
												t781 = i417e6678c131dda1(l, lid0, t776, x85);
											}
											let t787 = splat(6u32);
											let t788: R<1> = R([vcltq_u32(t781[0], t787[0])]);
											let t789: R<1> = R([vandq_u32(t776[0], t788[0])]);
											let mut t790: R<1> = t788;
											if any(&t789) {
												let t791: R<1>;
												let t792 = bits(&t789);
												if t792.count_ones() <= 2 {
													let t793 = core::mem::transmute::<R<1>, [u32; 16]>(x85);
													let mut t794 = [0u32; 16];
													let mut t795 = t792;
													while t795 != 0 {
														let j = t795.trailing_zeros() as usize;
														t795 &= t795 - 1;
														let t796 = iacc2235152d60125(l, lid0, splat(u32::MAX), t793[j]);
														t794[j] = t796;
													}
													t791 = core::mem::transmute::<[u32; 16], R<1>>(t794);
												} else {
													t791 = i8befe95a94bef25a(l, lid0, t789, x85);
												}
												let t797: R<1>;
												let t798 = bits(&t789);
												if t798.count_ones() <= 2 {
													let t799 = core::mem::transmute::<R<1>, [u32; 16]>(x85);
													let mut t800 = [0u32; 16];
													let mut t801 = t798;
													while t801 != 0 {
														let j = t801.trailing_zeros() as usize;
														t801 &= t801 - 1;
														let t802 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t799[j]);
														t800[j] = t802;
													}
													t797 = core::mem::transmute::<[u32; 16], R<1>>(t800);
												} else {
													t797 = i417e6678c131dda1(l, lid0, t789, x85);
												}
												let t803: R<1>;
												let t804 = bits(&t789);
												if t804.count_ones() <= 2 {
													let t805 = core::mem::transmute::<R<1>, [u32; 16]>(t797);
													let mut t806 = [0u32; 16];
													let mut t807 = t804;
													while t807 != 0 {
														let j = t807.trailing_zeros() as usize;
														t807 &= t807 - 1;
														let t808 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t805[j]);
														t806[j] = t808;
													}
													t803 = core::mem::transmute::<[u32; 16], R<1>>(t806);
												} else {
													t803 = i353605ab1b6da8e1(l, lid0, t789, t797);
												}
												let t809: R<1> = R([vceqq_u32(t791[0], t803[0])]);
												t790 = R([vbslq_u32(t789[0], t809[0], t790[0])]);
											}
											let t810: R<1> = R([vandq_u32(t776[0], t790[0])]);
											{
												x82 = R([vbslq_u32(t810[0], x85[0], x82[0])]);
											}
										}
									}
								}
								let t811: R<1> = R([vcneq_u32(x82[0], t102[0])]);
								let t812: R<1> = R([vandq_u32(t749[0], t811[0])]);
								{
									let t813: R<1>;
									let t814 = bits(&t812);
									if t814.count_ones() <= 2 {
										let t815 = core::mem::transmute::<R<1>, [u32; 16]>(x82);
										let mut t816 = [0u32; 16];
										let mut t817 = t814;
										while t817 != 0 {
											let j = t817.trailing_zeros() as usize;
											t817 &= t817 - 1;
											let t818 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t815[j]);
											t816[j] = t818;
										}
										t813 = core::mem::transmute::<[u32; 16], R<1>>(t816);
									} else {
										t813 = iede3aa064b7dd162(l, lid0, t812, x82);
									}
									x80 = R([vbslq_u32(t812[0], t813[0], x80[0])]);
								}
								let t819: R<1> = R([vbicq_u32(t749[0], t811[0])]);
								{
									let t820 = splat(6u32);
									let t821: R<1> = R([vceqq_u32(x72[0], t820[0])]);
									let t822: R<1> = R([vandq_u32(x12[0], t821[0])]);
									let t823: R<1> = R([vmvnq_u32(t822[0])]);
									let t824: R<1> = R([vorrq_u32(t823[0], x65[0])]);
									let t825: R<1> = R([vandq_u32(t819[0], t824[0])]);
									{
										x79 = R([vbslq_u32(t825[0], x34[0], x79[0])]);
										x80 = R([vbslq_u32(t825[0], x34[0], x80[0])]);
										let t826 = x34;
										x34 = R([vsubq_u32(x34[0], t825[0])]);
									}
								}
							}
							let t827 = splat64(x1 as usize as u64);
							x86 = i167ff31b3d97da28(l, lid0, t745, x0, t827, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t828: R<1> = R([vceqq_u32(x86[0], t102[0])]);
							let mut t829 = Z1;
							let t830: R<1> = R([vandq_u32(t745[0], t828[0])]);
							let t831: R<1> = R([vbicq_u32(t745[0], t828[0])]);
							{
								t829 = R([vbslq_u32(t830[0], t103[0], t829[0])]);
							}
							if any(&t831) {
								let t832: R<1>;
								let t833 = bits(&t831);
								if t833.count_ones() <= 2 {
									let t834 = core::mem::transmute::<R<1>, [u32; 16]>(x86);
									let mut t835 = [0u32; 16];
									let mut t836 = t833;
									while t836 != 0 {
										let j = t836.trailing_zeros() as usize;
										t836 &= t836 - 1;
										let t837 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t834[j], 12u32);
										t835[j] = t837;
									}
									t832 = core::mem::transmute::<[u32; 16], R<1>>(t835);
								} else {
									let t838 = splat64(x1 as usize as u64);
									t832 = ie9dee7158312ecf0(l, lid0, t831, t838, x86, 12u32);
								}
								t829 = R([vbslq_u32(t831[0], t832[0], t829[0])]);
							}
							x87 = t829;
							let t839 = splat64(x1 as usize as u64);
							x88 = i00a7b24ae3cbe79a(l, lid0, t745, x0, t839, x8.as_mut_ptr() as *const u8, 0u32, x57);
							let t840: R<1> = R([vmulq_u32(t165[0], x33[0])]);
							let t841: R<1> = R([vaddq_u32(x4[0], t840[0])]);
							let t842 = words1(t841);
							stj_u32(t745, x73, |j| (x1 as *mut u8).add(t842[j] as usize * 1));
							let t843: R<1> = R([x61[0]]);
							let t844: R<1> = R([vaddq_u32(x33[0], t144[0])]);
							let t845: R<1> = R([vmulq_u32(t165[0], t844[0])]);
							let t846: R<1> = R([vaddq_u32(x4[0], t845[0])]);
							let t847 = words1(t846);
							stj_u32(t745, t843, |j| (x1 as *mut u8).add(t847[j] as usize * 1));
							let t848: R<1> = R([vaddq_u32(x33[0], t149[0])]);
							let t849: R<1> = R([vmulq_u32(t165[0], t848[0])]);
							let t850: R<1> = R([vaddq_u32(x4[0], t849[0])]);
							let t851 = words1(t850);
							stj_u32(t745, x62, |j| (x1 as *mut u8).add(t851[j] as usize * 1));
							let t852: R<1> = R([x58[0]]);
							let t853: R<1> = R([vaddq_u32(x33[0], t165[0])]);
							let t854: R<1> = R([vmulq_u32(t165[0], t853[0])]);
							let t855: R<1> = R([vaddq_u32(x4[0], t854[0])]);
							let t856 = words1(t855);
							stj_u32(t745, t852, |j| (x1 as *mut u8).add(t856[j] as usize * 1));
							let t857: R<1> = R([x59[0]]);
							let t858 = splat(5u32);
							let t859: R<1> = R([vaddq_u32(x33[0], t858[0])]);
							let t860: R<1> = R([vmulq_u32(t165[0], t859[0])]);
							let t861: R<1> = R([vaddq_u32(x4[0], t860[0])]);
							let t862 = words1(t861);
							stj_u32(t745, t857, |j| (x1 as *mut u8).add(t862[j] as usize * 1));
							let t863 = splat(6u32);
							let t864: R<1> = R([vaddq_u32(x33[0], t863[0])]);
							let t865: R<1> = R([vmulq_u32(t165[0], t864[0])]);
							let t866: R<1> = R([vaddq_u32(x4[0], t865[0])]);
							let t867 = words1(t866);
							stj_u32(t745, x79, |j| (x1 as *mut u8).add(t867[j] as usize * 1));
							x89 = t103;
							x90 = 0u32;
							let mut t868 = t745;
							loop {
								let t869 = splat(x90);
								let t870: R<1> = R([vcltq_u32(t869[0], x62[0])]);
								t868 = R([vandq_u32(t868[0], t870[0])]);
								if !any(&t868) { break; }
								let t871 = splat64(x1 as usize as u64);
								let t872 = splat(x90);
								let t873 = x8.as_mut_ptr() as *const u8;
								x92 = idfd3c1c447bc1299(l, lid0, t868, x0, t871, t873, 0u32, x57, t872, &mut x91);
								x93 = t103;
								let t874: R<1> = R([vaddq_u32(x33[0], t181[0])]);
								let t875 = splat(4u32.wrapping_mul(x90));
								x94 = R([vaddq_u32(t874[0], t875[0])]);
								let t876 = ix_on(t868, t0);
								let t877 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t876, 56);
								let t878: R<1> = R([vceqq_u32(t877[0], t144[0])]);
								let t879: R<1> = R([vceqq_u32(x92[0], t863[0])]);
								let t880: R<1> = R([vandq_u32(t878[0], t879[0])]);
								let t881: R<1> = R([vceqq_u32(x73[0], t144[0])]);
								let t882: R<1> = R([vceqq_u32(x73[0], t149[0])]);
								let t883: R<1> = R([vorrq_u32(t881[0], t882[0])]);
								let t884: R<1> = R([vandq_u32(t880[0], t883[0])]);
								let t885: R<1> = R([vandq_u32(t868[0], t884[0])]);
								{
									x92 = R([vbslq_u32(t885[0], t144[0], x92[0])]);
									let t886: R<2>;
									let t887 = bits(&t885);
									if t887.count_ones() <= 2 {
										let t888 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
										let mut t889 = [0u32; 32];
										let mut t890 = t887;
										while t890 != 0 {
											let j = t890.trailing_zeros() as usize;
											t890 &= t890 - 1;
											let t891 = ibb3ca40d8b3a9e41(l, lid0, splat(u32::MAX), t888[j], x90);
											let t892: u64 = t891 as u64;
											t889[j] = t892 as u32;
											t889[16 + j] = (t892 >> 32) as u32;
										}
										t886 = core::mem::transmute::<[u32; 32], R<2>>(t889);
									} else {
										t886 = ia318e39f34f2fc93(l, lid0, t885, x33, x90);
									}
									x91 = R(core::array::from_fn(|r| vbslq_u32(t885[0], t886[r], x91[r])));
								}
								let t893: R<1> = R([vmulq_u32(t165[0], x94[0])]);
								let t894: R<1> = R([vaddq_u32(x4[0], t893[0])]);
								let t895 = words1(t894);
								stj_u32(t868, t103, |j| (x1 as *mut u8).add(t895[j] as usize * 1));
								let t896: R<1> = R([vceqq_u32(x92[0], t144[0])]);
								let t897: R<1> = R([vandq_u32(t868[0], t896[0])]);
								if any(&t897) {
									let t898: R<1>;
									let t899 = bits(&t897);
									if t899.count_ones() <= 2 {
										let t900 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t901 = core::mem::transmute::<R<1>, [u32; 16]>(x94);
										let t902 = core::mem::transmute::<R<2>, [u32; 32]>(x91);
										let mut t903 = [0u32; 16];
										let mut t904 = t899;
										while t904 != 0 {
											let j = t904.trailing_zeros() as usize;
											t904 &= t904 - 1;
											let t905 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t900[j], t901[j], ((t902[16 + j] as u64) << 32 | t902[j] as u64) as i64);
											t903[j] = t905;
										}
										t898 = core::mem::transmute::<[u32; 16], R<1>>(t903);
									} else {
										t898 = ib4ba6d4e10d9f135(l, lid0, t897, x1, x4, x94, x91);
									}
									x95 = t898;
									let t906: R<1> = R([vcneq_u32(x95[0], t102[0])]);
									let t907: R<1> = R([vcgeq_u32(x95[0], x33[0])]);
									let t908: R<1> = R([vandq_u32(t906[0], t907[0])]);
									let t909: R<1> = R([vandq_u32(t897[0], t908[0])]);
									if any(&t909) {
										x92 = R([vbslq_u32(t909[0], t163[0], x92[0])]);
										let t910: R<1> = R([vaddq_u32(x95[0], t144[0])]);
										let t911: R<1> = R([vmulq_u32(t165[0], t910[0])]);
										let t912: R<1> = R([vaddq_u32(x4[0], t911[0])]);
										let t913 = ix_on(t909, t912);
										let t914 = ld_u32(x1 as *const u8, t913, 1);
										x93 = R([vbslq_u32(t909[0], t914[0], x93[0])]);
									}
									let t915: R<1> = R([vbicq_u32(t897[0], t908[0])]);
									if any(&t915) {
										let t916: R<1> = R([vcneq_u32(x95[0], t102[0])]);
										let t917: R<1> = R([vandq_u32(t915[0], t916[0])]);
										if any(&t917) {
											x92 = R([vbslq_u32(t917[0], t149[0], x92[0])]);
											let t918: R<1> = R([vaddq_u32(x95[0], t144[0])]);
											let t919: R<1> = R([vmulq_u32(t165[0], t918[0])]);
											let t920: R<1> = R([vaddq_u32(x4[0], t919[0])]);
											let t921 = ix_on(t917, t920);
											let t922 = ld_u32(x1 as *const u8, t921, 1);
											x93 = R([vbslq_u32(t917[0], t922[0], x93[0])]);
										}
										let t923: R<1> = R([vbicq_u32(t915[0], t916[0])]);
										{
											let t924: R<1> = R([vcneq_u32(x72[0], t102[0])]);
											let t925: R<1> = R([vandq_u32(x12[0], t924[0])]);
											let t926 = splat(if x90 == 0u32 { u32::MAX } else { 0 });
											let t927: R<1> = R([vandq_u32(t925[0], t926[0])]);
											let t928: R<1> = R([vandq_u32(t923[0], t927[0])]);
											{
												let t929: R<1>;
												let t930 = bits(&t928);
												if t930.count_ones() <= 2 {
													let mut t931 = [0u32; 16];
													let mut t932 = t930;
													while t932 != 0 {
														let j = t932.trailing_zeros() as usize;
														t932 &= t932 - 1;
														let t933 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t931[j] = t933;
													}
													t929 = core::mem::transmute::<[u32; 16], R<1>>(t931);
												} else {
													let t934 = ia74b283322bfa4b0(l, lid0, t928, 255u32, 255u32, 0u32);
													t929 = splat(t934);
												}
												x93 = R([vbslq_u32(t928[0], t929[0], x93[0])]);
											}
											let t935: R<1> = R([vbicq_u32(t923[0], t927[0])]);
											{
												let t936: R<1> = R([vceqq_u32(x72[0], t102[0])]);
												let t937: R<1> = R([vandq_u32(t936[0], x20[0])]);
												let t938 = eq64(x91, x19);
												let t939: R<1> = R([vandq_u32(t937[0], t938[0])]);
												let t940: R<1> = R([vandq_u32(t935[0], t939[0])]);
												{
													x92 = R([vbslq_u32(t940[0], t149[0], x92[0])]);
													let t941: R<1>;
													let t942 = bits(&t940);
													if t942.count_ones() <= 2 {
														let mut t943 = [0u32; 16];
														let mut t944 = t942;
														while t944 != 0 {
															let j = t944.trailing_zeros() as usize;
															t944 &= t944 - 1;
															let t945 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
															t943[j] = t945;
														}
														t941 = core::mem::transmute::<[u32; 16], R<1>>(t943);
													} else {
														let t946 = ia74b283322bfa4b0(l, lid0, t940, 255u32, 255u32, 0u32);
														t941 = splat(t946);
													}
													x93 = R([vbslq_u32(t940[0], t941[0], x93[0])]);
												}
												let t947: R<1> = R([vbicq_u32(t935[0], t939[0])]);
												{
													let t948: R<1> = R([vceqq_u32(x72[0], t102[0])]);
													let mut t949 = Z1;
													let t950: R<1> = R([vandq_u32(t947[0], t948[0])]);
													let t951: R<1> = R([vbicq_u32(t947[0], t948[0])]);
													{
														let t952 = splat(254u32);
														t949 = R([vbslq_u32(t950[0], t952[0], t949[0])]);
													}
													{
														t949 = R([vbslq_u32(t951[0], x72[0], t949[0])]);
													}
													let t953: R<1>;
													let t954 = bits(&t947);
													if t954.count_ones() <= 2 {
														let t955 = core::mem::transmute::<R<1>, [u32; 16]>(x80);
														let t956 = core::mem::transmute::<R<1>, [u32; 16]>(t949);
														let mut t957 = [0u32; 16];
														let mut t958 = t954;
														while t958 != 0 {
															let j = t958.trailing_zeros() as usize;
															t958 &= t958 - 1;
															let t959 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t955[j], t956[j], x90);
															t957[j] = t959;
														}
														t953 = core::mem::transmute::<[u32; 16], R<1>>(t957);
													} else {
														t953 = i0ccbb6aa19eaf48c(l, lid0, t947, x80, t949, x90);
													}
													x93 = R([vbslq_u32(t947[0], t953[0], x93[0])]);
												}
											}
										}
									}
								}
								let t960: R<1> = R([vceqq_u32(x92[0], t149[0])]);
								let t961: R<1> = R([vceqq_u32(x92[0], t165[0])]);
								let t962: R<1> = R([vorrq_u32(t960[0], t961[0])]);
								let t963: R<1> = R([vceqq_u32(x92[0], t858[0])]);
								let t964: R<1> = R([vorrq_u32(t962[0], t963[0])]);
								let t965: R<1> = R([vandq_u32(t868[0], t964[0])]);
								{
									let t966 = splat(1u32.wrapping_shl(x90 as u32));
									let t967: R<1> = R([vorrq_u32(x89[0], t966[0])]);
									x89 = R([vbslq_u32(t965[0], t967[0], x89[0])]);
								}
								let t968: R<1> = R([vmulq_u32(t165[0], x94[0])]);
								let t969: R<1> = R([vaddq_u32(x4[0], t968[0])]);
								let t970 = words1(t969);
								stj_u32(t868, x92, |j| (x1 as *mut u8).add(t970[j] as usize * 1));
								let t971: R<1> = R([vaddq_u32(x94[0], t144[0])]);
								let t972: R<1> = R([vmulq_u32(t165[0], t971[0])]);
								let t973: R<1> = R([vaddq_u32(x4[0], t972[0])]);
								let t974 = words1(t973);
								stj_u32(t868, x93, |j| (x1 as *mut u8).add(t974[j] as usize * 1));
								let t975: R<1> = R([x91[0]]);
								let t976: R<1> = R([vaddq_u32(x94[0], t149[0])]);
								let t977: R<1> = R([vmulq_u32(t165[0], t976[0])]);
								let t978: R<1> = R([vaddq_u32(x4[0], t977[0])]);
								let t979 = words1(t978);
								stj_u32(t868, t975, |j| (x1 as *mut u8).add(t979[j] as usize * 1));
								let t980 = shr64(x91, 32u64 as u32);
								let t981: R<1> = R([t980[0]]);
								let t982: R<1> = R([vaddq_u32(x94[0], t163[0])]);
								let t983: R<1> = R([vmulq_u32(t165[0], t982[0])]);
								let t984: R<1> = R([vaddq_u32(x4[0], t983[0])]);
								let t985 = words1(t984);
								stj_u32(t868, t981, |j| (x1 as *mut u8).add(t985[j] as usize * 1));
								let t986: R<1> = R([vandq_u32(t868[0], live[0])]);
								let t987 = x90;
								x90 = x90.wrapping_add(1u32);
							}
							let t988: R<1> = R([vshlq_u32(t144[0], vreinterpretq_s32_u32(vandq_u32(x87[0], vdupq_n_u32(31))))]);
							x96 = R([vsubq_u32(t988[0], t144[0])]);
							let t989: R<1> = R([vshlq_u32(x66[0], vdupq_n_s32((8u32 & 31) as i32))]);
							let t990: R<1> = R([vorrq_u32(x74[0], t989[0])]);
							let t991: R<1> = R([vshlq_u32(x75[0], vdupq_n_s32((16u32 & 31) as i32))]);
							let t992: R<1> = R([vorrq_u32(t990[0], t991[0])]);
							let t993: R<1> = R([vandq_u32(x89[0], x96[0])]);
							let t994: R<1> = R([vceqq_u32(t993[0], x96[0])]);
							let t995: R<1> = R([vceqq_u32(x66[0], t149[0])]);
							let t996: R<1> = R([vorrq_u32(t994[0], t995[0])]);
							let t997: R<1> = R([vandq_u32(x88[0], t996[0])]);
							let mut t998 = Z1;
							let t999: R<1> = R([vandq_u32(t745[0], t997[0])]);
							let t1000: R<1> = R([vbicq_u32(t745[0], t997[0])]);
							{
								let t1001 = splat(536870912u32);
								t998 = R([vbslq_u32(t999[0], t1001[0], t998[0])]);
							}
							{
								t998 = R([vbslq_u32(t1000[0], t103[0], t998[0])]);
							}
							let t1002: R<1> = R([vorrq_u32(t992[0], t998[0])]);
							let t1003: R<1> = R([vaddq_u32(x33[0], t163[0])]);
							let t1004: R<1> = R([vmulq_u32(t165[0], t1003[0])]);
							let t1005: R<1> = R([vaddq_u32(x4[0], t1004[0])]);
							let t1006 = words1(t1005);
							stj_u32(t745, t1002, |j| (x1 as *mut u8).add(t1006[j] as usize * 1));
							let t1007 = splat(7u32);
							let t1008: R<1> = R([vaddq_u32(x33[0], t1007[0])]);
							let t1009: R<1> = R([vmulq_u32(t165[0], t1008[0])]);
							let t1010: R<1> = R([vaddq_u32(x4[0], t1009[0])]);
							let t1011 = words1(t1010);
							stj_u32(t745, x89, |j| (x1 as *mut u8).add(t1011[j] as usize * 1));
							let t1012: R<1> = R([vmulq_u32(t165[0], x62[0])]);
							let t1013: R<1> = R([vaddq_u32(t181[0], t1012[0])]);
							let t1014: R<1> = R([vaddq_u32(x33[0], t1013[0])]);
							x33 = R([vbslq_u32(t745[0], t1014[0], x33[0])]);
							let t1015 = ne64(x60, x16);
							let t1016: R<1> = R([vandq_u32(t745[0], t1015[0])]);
							{
								let t1017 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x35 = R([vbslq_u32(t1016[0], t1017[0], x35[0])]);
							}
						}
					}
				}
				let t1018: R<1> = R([vandq_u32(t504[0], live[0])]);
				let t1019 = x48;
				x48 = x48.wrapping_add(1u32);
				t504 = R([vandq_u32(t504[0], live[0])]);
			}
			if any(&live) {
				let t1020: R<1> = R([vandq_u32(live[0], x27[0])]);
				if any(&t1020) {
					let t1021: R<1> = R([vmulq_u32(t165[0], x33[0])]);
					let t1022: R<1> = R([vaddq_u32(x4[0], t1021[0])]);
					let t1023 = words1(t1022);
					stj_u32(t1020, t181, |j| (x1 as *mut u8).add(t1023[j] as usize * 1));
					let t1024: R<1> = R([x13[0]]);
					let t1025: R<1> = R([vaddq_u32(x33[0], t144[0])]);
					let t1026: R<1> = R([vmulq_u32(t165[0], t1025[0])]);
					let t1027: R<1> = R([vaddq_u32(x4[0], t1026[0])]);
					let t1028 = words1(t1027);
					stj_u32(t1020, t1024, |j| (x1 as *mut u8).add(t1028[j] as usize * 1));
					let t1029: R<1> = R([vaddq_u32(x33[0], t149[0])]);
					let t1030: R<1> = R([vmulq_u32(t165[0], t1029[0])]);
					let t1031: R<1> = R([vaddq_u32(x4[0], t1030[0])]);
					let t1032 = words1(t1031);
					stj_u32(t1020, t103, |j| (x1 as *mut u8).add(t1032[j] as usize * 1));
					let t1033: R<1> = R([vaddq_u32(x33[0], t163[0])]);
					let t1034: R<1> = R([vmulq_u32(t165[0], t1033[0])]);
					let t1035: R<1> = R([vaddq_u32(x4[0], t1034[0])]);
					let t1036 = splat(255u32);
					let t1037 = words1(t1035);
					stj_u32(t1020, t1036, |j| (x1 as *mut u8).add(t1037[j] as usize * 1));
					let t1038: R<1> = R([vaddq_u32(x33[0], t165[0])]);
					let t1039: R<1> = R([vmulq_u32(t165[0], t1038[0])]);
					let t1040: R<1> = R([vaddq_u32(x4[0], t1039[0])]);
					let t1041 = words1(t1040);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1041[j] as usize * 1));
					let t1042 = splat(5u32);
					let t1043: R<1> = R([vaddq_u32(x33[0], t1042[0])]);
					let t1044: R<1> = R([vmulq_u32(t165[0], t1043[0])]);
					let t1045: R<1> = R([vaddq_u32(x4[0], t1044[0])]);
					let t1046 = words1(t1045);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1046[j] as usize * 1));
					let t1047 = splat(6u32);
					let t1048: R<1> = R([vaddq_u32(x33[0], t1047[0])]);
					let t1049: R<1> = R([vmulq_u32(t165[0], t1048[0])]);
					let t1050: R<1> = R([vaddq_u32(x4[0], t1049[0])]);
					let t1051 = words1(t1050);
					stj_u32(t1020, t102, |j| (x1 as *mut u8).add(t1051[j] as usize * 1));
					let t1052 = splat(7u32);
					let t1053: R<1> = R([vaddq_u32(x33[0], t1052[0])]);
					let t1054: R<1> = R([vmulq_u32(t165[0], t1053[0])]);
					let t1055: R<1> = R([vaddq_u32(x4[0], t1054[0])]);
					let t1056 = words1(t1055);
					stj_u32(t1020, t103, |j| (x1 as *mut u8).add(t1056[j] as usize * 1));
					let t1057: R<1> = R([vaddq_u32(x4[0], t247[0])]);
					let t1058 = words1(t1057);
					stj_u32(t1020, x34, |j| (x1 as *mut u8).add(t1058[j] as usize * 1));
					res = R([vbslq_u32(t1020[0], t103[0], res[0])]);
					live = R([vbicq_u32(live[0], t1020[0])]);
				}
				if any(&live) {
					x97 = R([vbslq_u32(live[0], t102[0], x97[0])]);
					let t1059: R<1> = R([vandq_u32(live[0], x32[0])]);
					if any(&t1059) {
						let t1060 = ix_on(t1059, t0);
						let t1061 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1060, 56);
						let t1062: R<1>;
						let t1063 = bits(&t1059);
						if t1063.count_ones() <= 2 {
							let t1064 = core::mem::transmute::<R<1>, [u32; 16]>(t1061);
							let mut t1065 = [0u32; 16];
							let mut t1066 = t1063;
							while t1066 != 0 {
								let j = t1066.trailing_zeros() as usize;
								t1066 &= t1066 - 1;
								let t1067 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1064[j], 44u32);
								t1065[j] = t1067;
							}
							t1062 = core::mem::transmute::<[u32; 16], R<1>>(t1065);
						} else {
							let t1068 = splat64(x1 as usize as u64);
							t1062 = ie9dee7158312ecf0(l, lid0, t1059, t1068, t1061, 44u32);
						}
						x98 = t1062;
						let t1069 = ix_on(t1059, t0);
						let t1070 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1069, 56);
						let t1071: R<1>;
						let t1072 = bits(&t1059);
						if t1072.count_ones() <= 2 {
							let t1073 = core::mem::transmute::<R<1>, [u32; 16]>(t1070);
							let mut t1074 = [0u32; 16];
							let mut t1075 = t1072;
							while t1075 != 0 {
								let j = t1075.trailing_zeros() as usize;
								t1075 &= t1075 - 1;
								let t1076 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1073[j], 12u32);
								t1074[j] = t1076;
							}
							t1071 = core::mem::transmute::<[u32; 16], R<1>>(t1074);
						} else {
							let t1077 = splat64(x1 as usize as u64);
							t1071 = ie9dee7158312ecf0(l, lid0, t1059, t1077, t1070, 12u32);
						}
						x99 = t1071;
						let t1078 = splat(31744u32);
						let t1079: R<1> = R([vandq_u32(x98[0], t1078[0])]);
						x100 = R([vshlq_u32(t1079[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
						let t1080: R<1> = R([vmulq_u32(t165[0], x33[0])]);
						let t1081: R<1> = R([vaddq_u32(x4[0], t1080[0])]);
						let t1082 = splat(10u32);
						let t1083 = words1(t1081);
						stj_u32(t1059, t1082, |j| (x1 as *mut u8).add(t1083[j] as usize * 1));
						let t1084 = ix_on(t1059, t0);
						let t1085 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1084, 56);
						let t1086: R<1>;
						let t1087 = bits(&t1059);
						if t1087.count_ones() <= 2 {
							let t1088 = core::mem::transmute::<R<1>, [u32; 16]>(t1085);
							let mut t1089 = [0u32; 16];
							let mut t1090 = t1087;
							while t1090 != 0 {
								let j = t1090.trailing_zeros() as usize;
								t1090 &= t1090 - 1;
								let t1091 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1088[j], 8u32);
								t1089[j] = t1091;
							}
							t1086 = core::mem::transmute::<[u32; 16], R<1>>(t1089);
						} else {
							let t1092 = splat64(x1 as usize as u64);
							t1086 = ie9dee7158312ecf0(l, lid0, t1059, t1092, t1085, 8u32);
						}
						let t1093: R<1>;
						let t1094 = bits(&t1059);
						if t1094.count_ones() <= 2 {
							let t1095 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
							let t1096 = core::mem::transmute::<R<1>, [u32; 16]>(t1086);
							let mut t1097 = [0u32; 16];
							let mut t1098 = t1094;
							while t1098 != 0 {
								let j = t1098.trailing_zeros() as usize;
								t1098 &= t1098 - 1;
								let t1099 = ifb675e8bacc06e11(l, lid0, splat(u32::MAX), t1095[j], t1096[j], 3u32);
								t1097[j] = t1099;
							}
							t1093 = core::mem::transmute::<[u32; 16], R<1>>(t1097);
						} else {
							t1093 = iac93a5ecc9e9f7cf(l, lid0, t1059, x2, t1086, t163);
						}
						let t1100: R<1> = R([vaddq_u32(x33[0], t144[0])]);
						let t1101: R<1> = R([vmulq_u32(t165[0], t1100[0])]);
						let t1102: R<1> = R([vaddq_u32(x4[0], t1101[0])]);
						let t1103 = words1(t1102);
						stj_u32(t1059, t1093, |j| (x1 as *mut u8).add(t1103[j] as usize * 1));
						let t1104: R<1> = R([vaddq_u32(x33[0], t149[0])]);
						let t1105: R<1> = R([vmulq_u32(t165[0], t1104[0])]);
						let t1106: R<1> = R([vaddq_u32(x4[0], t1105[0])]);
						let t1107 = words1(t1106);
						stj_u32(t1059, x99, |j| (x1 as *mut u8).add(t1107[j] as usize * 1));
						let t1108 = splat(15u32);
						let t1109: R<1> = R([vandq_u32(x98[0], t1108[0])]);
						let t1110: R<1> = R([vshlq_u32(t1109[0], vdupq_n_s32((17u32 & 31) as i32))]);
						let t1111 = splat(255u32);
						let t1112: R<1> = R([vorrq_u32(t1111[0], t1110[0])]);
						let t1113: R<1> = R([vaddq_u32(x33[0], t163[0])]);
						let t1114: R<1> = R([vmulq_u32(t165[0], t1113[0])]);
						let t1115: R<1> = R([vaddq_u32(x4[0], t1114[0])]);
						let t1116 = words1(t1115);
						stj_u32(t1059, t1112, |j| (x1 as *mut u8).add(t1116[j] as usize * 1));
						let t1117 = ix_on(t1059, t0);
						let t1118 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1117, 56);
						let t1119: R<1>;
						let t1120 = bits(&t1059);
						if t1120.count_ones() <= 2 {
							let t1121 = core::mem::transmute::<R<1>, [u32; 16]>(t1118);
							let mut t1122 = [0u32; 16];
							let mut t1123 = t1120;
							while t1123 != 0 {
								let j = t1123.trailing_zeros() as usize;
								t1123 &= t1123 - 1;
								let t1124 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1121[j], 0u32);
								t1122[j] = t1124;
							}
							t1119 = core::mem::transmute::<[u32; 16], R<1>>(t1122);
						} else {
							let t1125 = splat64(x1 as usize as u64);
							t1119 = ie9dee7158312ecf0(l, lid0, t1059, t1125, t1118, 0u32);
						}
						let t1126: R<1> = R([vaddq_u32(x33[0], t165[0])]);
						let t1127: R<1> = R([vmulq_u32(t165[0], t1126[0])]);
						let t1128: R<1> = R([vaddq_u32(x4[0], t1127[0])]);
						let t1129 = words1(t1128);
						stj_u32(t1059, t1119, |j| (x1 as *mut u8).add(t1129[j] as usize * 1));
						let t1130 = splat(5u32);
						let t1131: R<1> = R([vaddq_u32(x33[0], t1130[0])]);
						let t1132: R<1> = R([vmulq_u32(t165[0], t1131[0])]);
						let t1133: R<1> = R([vaddq_u32(x4[0], t1132[0])]);
						let t1134 = splat(4294967292u32);
						let t1135 = words1(t1133);
						stj_u32(t1059, t1134, |j| (x1 as *mut u8).add(t1135[j] as usize * 1));
						let t1136 = splat(6u32);
						let t1137: R<1> = R([vaddq_u32(x33[0], t1136[0])]);
						let t1138: R<1> = R([vmulq_u32(t165[0], t1137[0])]);
						let t1139: R<1> = R([vaddq_u32(x4[0], t1138[0])]);
						let t1140 = words1(t1139);
						stj_u32(t1059, x34, |j| (x1 as *mut u8).add(t1140[j] as usize * 1));
						let t1141: R<1> = R([vshlq_u32(t144[0], vreinterpretq_s32_u32(vandq_u32(x99[0], vdupq_n_u32(31))))]);
						let t1142: R<1> = R([vsubq_u32(t1141[0], t144[0])]);
						let t1143 = splat(7u32);
						let t1144: R<1> = R([vaddq_u32(x33[0], t1143[0])]);
						let t1145: R<1> = R([vmulq_u32(t165[0], t1144[0])]);
						let t1146: R<1> = R([vaddq_u32(x4[0], t1145[0])]);
						let t1147 = words1(t1146);
						stj_u32(t1059, t1142, |j| (x1 as *mut u8).add(t1147[j] as usize * 1));
						x101 = 0u32;
						let mut t1148 = t1059;
						loop {
							let t1149 = splat(x101);
							let t1150: R<1> = R([vcltq_u32(t1149[0], x99[0])]);
							t1148 = R([vandq_u32(t1148[0], t1150[0])]);
							if !any(&t1148) { break; }
							let t1151 = splat(x101.wrapping_add(1u32));
							let t1152: R<1> = R([vceqq_u32(t1151[0], x99[0])]);
							let mut t1153 = Z1;
							let t1154: R<1> = R([vandq_u32(t1148[0], t1152[0])]);
							let t1155: R<1> = R([vbicq_u32(t1148[0], t1152[0])]);
							{
								t1153 = R([vbslq_u32(t1154[0], x100[0], t1153[0])]);
							}
							{
								let t1156 = splat(x101);
								let t1157: R<1> = R([vcltq_u32(t1156[0], x100[0])]);
								let mut t1158 = Z1;
								let t1159: R<1> = R([vandq_u32(t1155[0], t1157[0])]);
								let t1160: R<1> = R([vbicq_u32(t1155[0], t1157[0])]);
								{
									let t1161 = splat(x101);
									t1158 = R([vbslq_u32(t1159[0], t1161[0], t1158[0])]);
								}
								{
									let t1162 = splat(x101.wrapping_add(1u32));
									t1158 = R([vbslq_u32(t1160[0], t1162[0], t1158[0])]);
								}
								t1153 = R([vbslq_u32(t1155[0], t1158[0], t1153[0])]);
							}
							x102 = t1153;
							let t1163 = ix_on(t1148, t0);
							let t1164 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1163, 56);
							let t1165: R<2>;
							let t1166 = bits(&t1148);
							if t1166.count_ones() <= 2 {
								let t1167 = core::mem::transmute::<R<1>, [u32; 16]>(t1164);
								let t1168 = core::mem::transmute::<R<1>, [u32; 16]>(x102);
								let mut t1169 = [0u32; 32];
								let mut t1170 = t1166;
								while t1170 != 0 {
									let j = t1170.trailing_zeros() as usize;
									t1170 &= t1170 - 1;
									let t1171 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t1167[j], t1168[j]);
									let t1172: u64 = t1171 as u64;
									t1169[j] = t1172 as u32;
									t1169[16 + j] = (t1172 >> 32) as u32;
								}
								t1165 = core::mem::transmute::<[u32; 32], R<2>>(t1169);
							} else {
								let t1173 = splat64(x1 as usize as u64);
								t1165 = i3fd641322d540b7c(l, lid0, t1148, t1173, t1164, x102);
							}
							x103 = t1165;
							let t1174: R<1> = R([vaddq_u32(x33[0], t181[0])]);
							let t1175 = splat(4u32.wrapping_mul(x101));
							x104 = R([vaddq_u32(t1174[0], t1175[0])]);
							let t1176: R<1>;
							let t1177 = bits(&t1148);
							if t1177.count_ones() <= 2 {
								let t1178 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
								let t1179 = core::mem::transmute::<R<1>, [u32; 16]>(x104);
								let t1180 = core::mem::transmute::<R<2>, [u32; 32]>(x103);
								let mut t1181 = [0u32; 16];
								let mut t1182 = t1177;
								while t1182 != 0 {
									let j = t1182.trailing_zeros() as usize;
									t1182 &= t1182 - 1;
									let t1183 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t1178[j], t1179[j], ((t1180[16 + j] as u64) << 32 | t1180[j] as u64) as i64);
									t1181[j] = t1183;
								}
								t1176 = core::mem::transmute::<[u32; 16], R<1>>(t1181);
							} else {
								t1176 = ib4ba6d4e10d9f135(l, lid0, t1148, x1, x4, x104, x103);
							}
							x105 = t1176;
							let t1184: R<1> = R([vcneq_u32(x105[0], t102[0])]);
							let t1185: R<1> = R([vandq_u32(t1148[0], t1184[0])]);
							if any(&t1185) {
								let t1186: R<1> = R([vaddq_u32(x105[0], t144[0])]);
								let t1187: R<1> = R([vmulq_u32(t165[0], t1186[0])]);
								let t1188: R<1> = R([vaddq_u32(x4[0], t1187[0])]);
								let t1189 = ix_on(t1185, t1188);
								let t1190 = ld_u32(x1 as *const u8, t1189, 1);
								x106 = R([vbslq_u32(t1185[0], t1190[0], x106[0])]);
							}
							let t1191: R<1> = R([vbicq_u32(t1148[0], t1184[0])]);
							if any(&t1191) {
								let t1192 = eq64(x103, x19);
								let t1193: R<1> = R([vandq_u32(x20[0], t1192[0])]);
								let t1194: R<1> = R([vandq_u32(t1191[0], t1193[0])]);
								if any(&t1194) {
									let t1195: R<1>;
									let t1196 = bits(&t1194);
									if t1196.count_ones() <= 2 {
										let mut t1197 = [0u32; 16];
										let mut t1198 = t1196;
										while t1198 != 0 {
											let j = t1198.trailing_zeros() as usize;
											t1198 &= t1198 - 1;
											let t1199 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
											t1197[j] = t1199;
										}
										t1195 = core::mem::transmute::<[u32; 16], R<1>>(t1197);
									} else {
										let t1200 = ia74b283322bfa4b0(l, lid0, t1194, 255u32, 255u32, 0u32);
										t1195 = splat(t1200);
									}
									x106 = R([vbslq_u32(t1194[0], t1195[0], x106[0])]);
								}
								let t1201: R<1> = R([vbicq_u32(t1191[0], t1193[0])]);
								{
									res = R([vbslq_u32(t1201[0], t1136[0], res[0])]);
									live = R([vbicq_u32(live[0], t1201[0])]);
								}
							}
							let t1202: R<1> = R([vandq_u32(t1148[0], live[0])]);
							if any(&t1202) {
								let t1203: R<1> = R([vmulq_u32(t165[0], x104[0])]);
								let t1204: R<1> = R([vaddq_u32(x4[0], t1203[0])]);
								let t1205 = words1(t1204);
								stj_u32(t1202, t149, |j| (x1 as *mut u8).add(t1205[j] as usize * 1));
								let t1206: R<1> = R([vaddq_u32(x104[0], t144[0])]);
								let t1207: R<1> = R([vmulq_u32(t165[0], t1206[0])]);
								let t1208: R<1> = R([vaddq_u32(x4[0], t1207[0])]);
								let t1209 = words1(t1208);
								stj_u32(t1202, x106, |j| (x1 as *mut u8).add(t1209[j] as usize * 1));
								let t1210: R<1> = R([x103[0]]);
								let t1211: R<1> = R([vaddq_u32(x104[0], t149[0])]);
								let t1212: R<1> = R([vmulq_u32(t165[0], t1211[0])]);
								let t1213: R<1> = R([vaddq_u32(x4[0], t1212[0])]);
								let t1214 = words1(t1213);
								stj_u32(t1202, t1210, |j| (x1 as *mut u8).add(t1214[j] as usize * 1));
								let t1215 = shr64(x103, 32u64 as u32);
								let t1216: R<1> = R([t1215[0]]);
								let t1217: R<1> = R([vaddq_u32(x104[0], t163[0])]);
								let t1218: R<1> = R([vmulq_u32(t165[0], t1217[0])]);
								let t1219: R<1> = R([vaddq_u32(x4[0], t1218[0])]);
								let t1220 = words1(t1219);
								stj_u32(t1202, t1216, |j| (x1 as *mut u8).add(t1220[j] as usize * 1));
							}
							let t1221: R<1> = R([vandq_u32(t1148[0], live[0])]);
							let t1222 = x101;
							x101 = x101.wrapping_add(1u32);
							t1148 = R([vandq_u32(t1148[0], live[0])]);
						}
						let t1223: R<1> = R([vandq_u32(t1059[0], live[0])]);
						if any(&t1223) {
							let t1224: R<1> = R([vmulq_u32(t165[0], x99[0])]);
							let t1225: R<1> = R([vaddq_u32(t181[0], t1224[0])]);
							let t1226: R<1> = R([vaddq_u32(x33[0], t1225[0])]);
							x33 = R([vbslq_u32(t1223[0], t1226[0], x33[0])]);
							x97 = R([vbslq_u32(t1223[0], x34[0], x97[0])]);
							let t1227 = x34;
							x34 = R([vsubq_u32(x34[0], t1223[0])]);
						}
					}
					if any(&live) {
						let t1228 = ix_on(live, t0);
						let t1229 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1228, 56);
						let t1230: R<1> = R([vceqq_u32(t1229[0], t144[0])]);
						let t1231: R<1> = R([vandq_u32(live[0], t1230[0])]);
						if any(&t1231) {
							let t1232 = ix_on(t1231, t0);
							let t1233 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1232, 56);
							let t1234: R<1>;
							let t1235 = bits(&t1231);
							if t1235.count_ones() <= 2 {
								let t1236 = core::mem::transmute::<R<1>, [u32; 16]>(t1233);
								let mut t1237 = [0u32; 16];
								let mut t1238 = t1235;
								while t1238 != 0 {
									let j = t1238.trailing_zeros() as usize;
									t1238 &= t1238 - 1;
									let t1239 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1236[j], 44u32);
									t1237[j] = t1239;
								}
								t1234 = core::mem::transmute::<[u32; 16], R<1>>(t1237);
							} else {
								let t1240 = splat64(x1 as usize as u64);
								t1234 = ie9dee7158312ecf0(l, lid0, t1231, t1240, t1233, 44u32);
							}
							x107 = t1234;
							let t1241 = ix_on(t1231, t0);
							let t1242 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1241, 56);
							let t1243: R<1>;
							let t1244 = bits(&t1231);
							if t1244.count_ones() <= 2 {
								let t1245 = core::mem::transmute::<R<1>, [u32; 16]>(t1242);
								let mut t1246 = [0u32; 16];
								let mut t1247 = t1244;
								while t1247 != 0 {
									let j = t1247.trailing_zeros() as usize;
									t1247 &= t1247 - 1;
									let t1248 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t1245[j], 12u32);
									t1246[j] = t1248;
								}
								t1243 = core::mem::transmute::<[u32; 16], R<1>>(t1246);
							} else {
								let t1249 = splat64(x1 as usize as u64);
								t1243 = ie9dee7158312ecf0(l, lid0, t1231, t1249, t1242, 12u32);
							}
							x108 = t1243;
							let t1250 = splat(31744u32);
							let t1251: R<1> = R([vandq_u32(x107[0], t1250[0])]);
							x109 = R([vshlq_u32(t1251[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
							x110 = t103;
							x111 = 0u32;
							let mut t1252 = t1231;
							loop {
								let t1253 = splat(x111);
								let t1254: R<1> = R([vcleq_u32(t1253[0], x108[0])]);
								t1252 = R([vandq_u32(t1252[0], t1254[0])]);
								if !any(&t1252) { break; }
								let mut t1255 = Z1;
								let t1256 = splat(x111);
								let t1257: R<1> = R([vceqq_u32(t1256[0], x109[0])]);
								let t1258: R<1> = R([vandq_u32(t1252[0], t1257[0])]);
								if any(&t1258) {
									t1255 = R([vorrq_u32(t1255[0], t1258[0])]);
								}
								let t1259: R<1> = R([vbicq_u32(vandq_u32(t1252[0], live[0]), t1255[0])]);
								if any(&t1259) {
									let t1260: R<1> = R([vaddq_u32(x33[0], t181[0])]);
									let t1261: R<1> = R([vmulq_u32(t165[0], x110[0])]);
									x112 = R([vaddq_u32(t1260[0], t1261[0])]);
									let t1262 = ix_on(t1259, t0);
									let t1263 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t1262, 56);
									let t1264: R<2>;
									let t1265 = bits(&t1259);
									if t1265.count_ones() <= 2 {
										let t1266 = core::mem::transmute::<R<1>, [u32; 16]>(t1263);
										let mut t1267 = [0u32; 32];
										let mut t1268 = t1265;
										while t1268 != 0 {
											let j = t1268.trailing_zeros() as usize;
											t1268 &= t1268 - 1;
											let t1269 = ic4ef5d8d53be0227(l, lid0, splat(u32::MAX), x1, t1266[j], x111);
											let t1270: u64 = t1269 as u64;
											t1267[j] = t1270 as u32;
											t1267[16 + j] = (t1270 >> 32) as u32;
										}
										t1264 = core::mem::transmute::<[u32; 32], R<2>>(t1267);
									} else {
										let t1271 = splat64(x1 as usize as u64);
										let t1272 = splat(x111);
										t1264 = i3fd641322d540b7c(l, lid0, t1259, t1271, t1263, t1272);
									}
									x113 = t1264;
									let t1273: R<1> = R([x113[0]]);
									let t1274: R<1> = R([vaddq_u32(x112[0], t149[0])]);
									let t1275: R<1> = R([vmulq_u32(t165[0], t1274[0])]);
									let t1276: R<1> = R([vaddq_u32(x4[0], t1275[0])]);
									let t1277 = words1(t1276);
									stj_u32(t1259, t1273, |j| (x1 as *mut u8).add(t1277[j] as usize * 1));
									let t1278 = shr64(x113, 32u64 as u32);
									let t1279: R<1> = R([t1278[0]]);
									let t1280: R<1> = R([vaddq_u32(x112[0], t163[0])]);
									let t1281: R<1> = R([vmulq_u32(t165[0], t1280[0])]);
									let t1282: R<1> = R([vaddq_u32(x4[0], t1281[0])]);
									let t1283 = words1(t1282);
									stj_u32(t1259, t1279, |j| (x1 as *mut u8).add(t1283[j] as usize * 1));
									let t1284 = x110;
									x110 = R([vsubq_u32(x110[0], t1259[0])]);
								}
								let t1285: R<1> = R([vandq_u32(t1252[0], live[0])]);
								let t1286 = x111;
								x111 = x111.wrapping_add(1u32);
							}
							x114 = t185;
							let mut t1287 = t1231;
							loop {
								let t1288: R<1> = R([vcltq_u32(x114[0], x33[0])]);
								t1287 = R([vandq_u32(t1287[0], t1288[0])]);
								if !any(&t1287) { break; }
								let mut t1289 = Z1;
								let t1290: R<1> = R([vaddq_u32(x114[0], t149[0])]);
								let t1291: R<1> = R([vmulq_u32(t165[0], t1290[0])]);
								let t1292: R<1> = R([vaddq_u32(x4[0], t1291[0])]);
								let t1293 = ix_on(t1287, t1292);
								x115 = ld_u32(x1 as *const u8, t1293, 1);
								x116 = 0u32;
								let mut t1294 = t1287;
								loop {
									let t1295 = splat(x116);
									let t1296: R<1> = R([vcltq_u32(t1295[0], x115[0])]);
									t1294 = R([vandq_u32(t1294[0], t1296[0])]);
									if !any(&t1294) { break; }
									let mut t1297 = Z1;
									let t1298: R<1> = R([vaddq_u32(x114[0], t181[0])]);
									let t1299 = splat(4u32.wrapping_mul(x116));
									x117 = R([vaddq_u32(t1298[0], t1299[0])]);
									let t1300: R<1> = R([vmulq_u32(t165[0], x117[0])]);
									let t1301: R<1> = R([vaddq_u32(x4[0], t1300[0])]);
									let t1302 = ix_on(t1294, t1301);
									let t1303 = ld_u32(x1 as *const u8, t1302, 1);
									let t1304: R<1> = R([vcneq_u32(t1303[0], t144[0])]);
									let t1305: R<1> = R([vandq_u32(t1294[0], t1304[0])]);
									if any(&t1305) {
										t1297 = R([vorrq_u32(t1297[0], t1305[0])]);
									}
									let t1306: R<1> = R([vbicq_u32(vandq_u32(t1294[0], live[0]), t1297[0])]);
									if any(&t1306) {
										let t1307: R<1> = R([vaddq_u32(x117[0], t149[0])]);
										let t1308: R<2>;
										let t1309 = bits(&t1306);
										if t1309.count_ones() <= 2 {
											let t1310 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t1311 = core::mem::transmute::<R<1>, [u32; 16]>(t1307);
											let mut t1312 = [0u32; 32];
											let mut t1313 = t1309;
											while t1313 != 0 {
												let j = t1313.trailing_zeros() as usize;
												t1313 &= t1313 - 1;
												let t1314 = i0adfd6447a528047(l, lid0, splat(u32::MAX), x1, t1310[j], t1311[j]);
												let t1315: u64 = t1314 as u64;
												t1312[j] = t1315 as u32;
												t1312[16 + j] = (t1315 >> 32) as u32;
											}
											t1308 = core::mem::transmute::<[u32; 32], R<2>>(t1312);
										} else {
											t1308 = i408024fafb680a6c(l, lid0, t1306, x1, x4, t1307);
										}
										x118 = t1308;
										x119 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										x120 = 0u32;
										let mut t1316 = t1306;
										loop {
											let t1317 = splat(x120);
											let t1318: R<1> = R([vcltq_u32(t1317[0], x110[0])]);
											let t1319: R<1> = R([vmvnq_u32(x119[0])]);
											let t1320: R<1> = R([vandq_u32(t1318[0], t1319[0])]);
											t1316 = R([vandq_u32(t1316[0], t1320[0])]);
											if !any(&t1316) { break; }
											let t1321: R<1> = R([vaddq_u32(x33[0], t181[0])]);
											let t1322 = splat(4u32.wrapping_mul(x120));
											let t1323: R<1> = R([vaddq_u32(t1321[0], t1322[0])]);
											let t1324: R<1> = R([vaddq_u32(t1323[0], t149[0])]);
											let t1325: R<2>;
											let t1326 = bits(&t1316);
											if t1326.count_ones() <= 2 {
												let t1327 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
												let t1328 = core::mem::transmute::<R<1>, [u32; 16]>(t1324);
												let mut t1329 = [0u32; 32];
												let mut t1330 = t1326;
												while t1330 != 0 {
													let j = t1330.trailing_zeros() as usize;
													t1330 &= t1330 - 1;
													let t1331 = i0adfd6447a528047(l, lid0, splat(u32::MAX), x1, t1327[j], t1328[j]);
													let t1332: u64 = t1331 as u64;
													t1329[j] = t1332 as u32;
													t1329[16 + j] = (t1332 >> 32) as u32;
												}
												t1325 = core::mem::transmute::<[u32; 32], R<2>>(t1329);
											} else {
												t1325 = i408024fafb680a6c(l, lid0, t1316, x1, x4, t1324);
											}
											let t1333 = eq64(t1325, x118);
											x119 = R([vbslq_u32(t1316[0], t1333[0], x119[0])]);
											let t1334: R<1> = R([vandq_u32(t1316[0], live[0])]);
											let t1335 = x120;
											x120 = x120.wrapping_add(1u32);
										}
										let t1336: R<1> = R([vandq_u32(t1306[0], x119[0])]);
										if any(&t1336) {
											t1297 = R([vorrq_u32(t1297[0], t1336[0])]);
										}
										let t1337: R<1> = R([vbicq_u32(vandq_u32(t1306[0], live[0]), t1297[0])]);
										if any(&t1337) {
											let t1338: R<1> = R([vceqq_u32(x110[0], t188[0])]);
											let t1339: R<1> = R([vandq_u32(t1337[0], t1338[0])]);
											{
												res = R([vbslq_u32(t1339[0], t149[0], res[0])]);
												live = R([vbicq_u32(live[0], t1339[0])]);
											}
											let t1340: R<1> = R([vbicq_u32(vandq_u32(t1337[0], live[0]), t1297[0])]);
											if any(&t1340) {
												let t1341: R<1> = R([vaddq_u32(x33[0], t181[0])]);
												let t1342: R<1> = R([vmulq_u32(t165[0], x110[0])]);
												x121 = R([vaddq_u32(t1341[0], t1342[0])]);
												let t1343: R<1> = R([x118[0]]);
												let t1344: R<1> = R([vaddq_u32(x121[0], t149[0])]);
												let t1345: R<1> = R([vmulq_u32(t165[0], t1344[0])]);
												let t1346: R<1> = R([vaddq_u32(x4[0], t1345[0])]);
												let t1347 = words1(t1346);
												stj_u32(t1340, t1343, |j| (x1 as *mut u8).add(t1347[j] as usize * 1));
												let t1348 = shr64(x118, 32u64 as u32);
												let t1349: R<1> = R([t1348[0]]);
												let t1350: R<1> = R([vaddq_u32(x121[0], t163[0])]);
												let t1351: R<1> = R([vmulq_u32(t165[0], t1350[0])]);
												let t1352: R<1> = R([vaddq_u32(x4[0], t1351[0])]);
												let t1353 = words1(t1352);
												stj_u32(t1340, t1349, |j| (x1 as *mut u8).add(t1353[j] as usize * 1));
												let t1354 = x110;
												x110 = R([vsubq_u32(x110[0], t1340[0])]);
											}
										}
									}
									let t1355: R<1> = R([vandq_u32(t1294[0], live[0])]);
									let t1356 = x116;
									x116 = x116.wrapping_add(1u32);
									t1294 = R([vandq_u32(t1294[0], live[0])]);
								}
								let t1357: R<1> = R([vbicq_u32(vandq_u32(t1287[0], live[0]), t1289[0])]);
								if any(&t1357) {
									let t1358: R<1> = R([vmulq_u32(t165[0], x115[0])]);
									let t1359: R<1> = R([vaddq_u32(t181[0], t1358[0])]);
									let t1360: R<1> = R([vaddq_u32(x114[0], t1359[0])]);
									x114 = R([vbslq_u32(t1357[0], t1360[0], x114[0])]);
								}
								let t1361: R<1> = R([vandq_u32(t1287[0], live[0])]);
								t1287 = R([vandq_u32(t1287[0], live[0])]);
							}
							let t1362: R<1> = R([vandq_u32(t1231[0], live[0])]);
							if any(&t1362) {
								x14 = R([vbslq_u32(t1362[0], x110[0], x14[0])]);
								let t1363: R<1> = R([vaddq_u32(x4[0], t250[0])]);
								let t1364 = words1(t1363);
								stj_u32(t1362, x110, |j| (x1 as *mut u8).add(t1364[j] as usize * 1));
							}
						}
						if any(&live) {
							let t1365: R<1> = R([vmulq_u32(t165[0], x33[0])]);
							let t1366: R<1> = R([vaddq_u32(x4[0], t1365[0])]);
							let t1367 = splat(6u32);
							let t1368 = words1(t1366);
							stj_u32(live, t1367, |j| (x1 as *mut u8).add(t1368[j] as usize * 1));
							let t1369: R<1> = R([x13[0]]);
							let t1370: R<1> = R([vaddq_u32(x33[0], t144[0])]);
							let t1371: R<1> = R([vmulq_u32(t165[0], t1370[0])]);
							let t1372: R<1> = R([vaddq_u32(x4[0], t1371[0])]);
							let t1373 = words1(t1372);
							stj_u32(live, t1369, |j| (x1 as *mut u8).add(t1373[j] as usize * 1));
							let t1374: R<1> = R([vaddq_u32(x33[0], t149[0])]);
							let t1375: R<1> = R([vmulq_u32(t165[0], t1374[0])]);
							let t1376: R<1> = R([vaddq_u32(x4[0], t1375[0])]);
							let t1377 = words1(t1376);
							stj_u32(live, x14, |j| (x1 as *mut u8).add(t1377[j] as usize * 1));
							let t1378 = splat(255u32);
							let t1379: R<1> = R([vorrq_u32(t1378[0], x15[0])]);
							let t1380: R<1> = R([vaddq_u32(x33[0], t163[0])]);
							let t1381: R<1> = R([vmulq_u32(t165[0], t1380[0])]);
							let t1382: R<1> = R([vaddq_u32(x4[0], t1381[0])]);
							let t1383 = words1(t1382);
							stj_u32(live, t1379, |j| (x1 as *mut u8).add(t1383[j] as usize * 1));
							let t1384: R<1> = R([vaddq_u32(x33[0], t165[0])]);
							let t1385: R<1> = R([vmulq_u32(t165[0], t1384[0])]);
							let t1386: R<1> = R([vaddq_u32(x4[0], t1385[0])]);
							let t1387 = words1(t1386);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1387[j] as usize * 1));
							let t1388 = splat(5u32);
							let t1389: R<1> = R([vaddq_u32(x33[0], t1388[0])]);
							let t1390: R<1> = R([vmulq_u32(t165[0], t1389[0])]);
							let t1391: R<1> = R([vaddq_u32(x4[0], t1390[0])]);
							let t1392 = words1(t1391);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1392[j] as usize * 1));
							let t1393: R<1> = R([vaddq_u32(x33[0], t1367[0])]);
							let t1394: R<1> = R([vmulq_u32(t165[0], t1393[0])]);
							let t1395: R<1> = R([vaddq_u32(x4[0], t1394[0])]);
							let t1396 = words1(t1395);
							stj_u32(live, t102, |j| (x1 as *mut u8).add(t1396[j] as usize * 1));
							x122 = R([vbslq_u32(live[0], t103[0], x122[0])]);
							x123 = 0u32;
							let mut t1397 = live;
							loop {
								let t1398 = splat(x123);
								let t1399: R<1> = R([vcltq_u32(t1398[0], x14[0])]);
								t1397 = R([vandq_u32(t1397[0], t1399[0])]);
								if !any(&t1397) { break; }
								let mut t1400 = Z1;
								let t1401: R<1> = R([vaddq_u32(x33[0], t181[0])]);
								let t1402 = splat(4u32.wrapping_mul(x123));
								x125 = R([vaddq_u32(t1401[0], t1402[0])]);
								let t1403 = ix_on(t1397, t0);
								let t1404 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1403, 56);
								let t1405: R<1> = R([vceqq_u32(t1404[0], t144[0])]);
								let mut t1406 = Z1;
								let t1407: R<1> = R([vandq_u32(t1397[0], t1405[0])]);
								let t1408: R<1> = R([vbicq_u32(t1397[0], t1405[0])]);
								{
									t1406 = R([vbslq_u32(t1407[0], t144[0], t1406[0])]);
								}
								if any(&t1408) {
									let t1409 = x8.as_mut_ptr() as *const u8;
									let t1410 = i54198acfb950196d(l, lid0, t1408, x0, x1, t1409, 0u32, x123, &mut x124);
									t1406 = R([vbslq_u32(t1408[0], t1410[0], t1406[0])]);
								}
								x126 = t1406;
								x127 = t103;
								let t1411 = ix_on(t1397, t0);
								let t1412 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t1411, 56);
								let t1413: R<1> = R([vceqq_u32(t1412[0], t144[0])]);
								let t1414: R<1> = R([vandq_u32(t1397[0], t1413[0])]);
								if any(&t1414) {
									let t1415: R<1> = R([vaddq_u32(x125[0], t149[0])]);
									let t1416: R<2>;
									let t1417 = bits(&t1414);
									if t1417.count_ones() <= 2 {
										let t1418 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
										let t1419 = core::mem::transmute::<R<1>, [u32; 16]>(t1415);
										let mut t1420 = [0u32; 32];
										let mut t1421 = t1417;
										while t1421 != 0 {
											let j = t1421.trailing_zeros() as usize;
											t1421 &= t1421 - 1;
											let t1422 = i0adfd6447a528047(l, lid0, splat(u32::MAX), x1, t1418[j], t1419[j]);
											let t1423: u64 = t1422 as u64;
											t1420[j] = t1423 as u32;
											t1420[16 + j] = (t1423 >> 32) as u32;
										}
										t1416 = core::mem::transmute::<[u32; 32], R<2>>(t1420);
									} else {
										t1416 = i408024fafb680a6c(l, lid0, t1414, x1, x4, t1415);
									}
									x124 = R(core::array::from_fn(|r| vbslq_u32(t1414[0], t1416[r], x124[r])));
								}
								let t1424 = splat(x123.wrapping_add(1u32));
								let t1425: R<1> = R([vceqq_u32(t1424[0], x14[0])]);
								let t1426: R<1> = R([vandq_u32(x32[0], t1425[0])]);
								let t1427: R<1> = R([vandq_u32(t1397[0], t1426[0])]);
								if any(&t1427) {
									let t1428 = splat(1u32.wrapping_shl(x123 as u32));
									let t1429: R<1> = R([vorrq_u32(x122[0], t1428[0])]);
									x122 = R([vbslq_u32(t1427[0], t1429[0], x122[0])]);
									let t1430: R<1> = R([vmulq_u32(t165[0], x125[0])]);
									let t1431: R<1> = R([vaddq_u32(x4[0], t1430[0])]);
									let t1432 = words1(t1431);
									stj_u32(t1427, t149, |j| (x1 as *mut u8).add(t1432[j] as usize * 1));
									let t1433: R<1>;
									let t1434 = bits(&t1427);
									if t1434.count_ones() <= 2 {
										let t1435 = core::mem::transmute::<R<1>, [u32; 16]>(x97);
										let mut t1436 = [0u32; 16];
										let mut t1437 = t1434;
										while t1437 != 0 {
											let j = t1437.trailing_zeros() as usize;
											t1437 &= t1437 - 1;
											let t1438 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t1435[j], 252u32, 0u32);
											t1436[j] = t1438;
										}
										t1433 = core::mem::transmute::<[u32; 16], R<1>>(t1436);
									} else {
										let t1439 = splat(252u32);
										t1433 = i0ccbb6aa19eaf48c(l, lid0, t1427, x97, t1439, 0u32);
									}
									let t1440: R<1> = R([vaddq_u32(x125[0], t144[0])]);
									let t1441: R<1> = R([vmulq_u32(t165[0], t1440[0])]);
									let t1442: R<1> = R([vaddq_u32(x4[0], t1441[0])]);
									let t1443 = words1(t1442);
									stj_u32(t1427, t1433, |j| (x1 as *mut u8).add(t1443[j] as usize * 1));
									let t1444: R<1> = R([x124[0]]);
									let t1445: R<1> = R([vaddq_u32(x125[0], t149[0])]);
									let t1446: R<1> = R([vmulq_u32(t165[0], t1445[0])]);
									let t1447: R<1> = R([vaddq_u32(x4[0], t1446[0])]);
									let t1448 = words1(t1447);
									stj_u32(t1427, t1444, |j| (x1 as *mut u8).add(t1448[j] as usize * 1));
									let t1449 = shr64(x124, 32u64 as u32);
									let t1450: R<1> = R([t1449[0]]);
									let t1451: R<1> = R([vaddq_u32(x125[0], t163[0])]);
									let t1452: R<1> = R([vmulq_u32(t165[0], t1451[0])]);
									let t1453: R<1> = R([vaddq_u32(x4[0], t1452[0])]);
									let t1454 = words1(t1453);
									stj_u32(t1427, t1450, |j| (x1 as *mut u8).add(t1454[j] as usize * 1));
									t1400 = R([vorrq_u32(t1400[0], t1427[0])]);
								}
								let t1455: R<1> = R([vbicq_u32(vandq_u32(t1397[0], live[0]), t1400[0])]);
								if any(&t1455) {
									let t1456: R<1> = R([vceqq_u32(x126[0], t144[0])]);
									let t1457: R<1> = R([vandq_u32(t1455[0], t1456[0])]);
									if any(&t1457) {
										let t1458: R<1>;
										let t1459 = bits(&t1457);
										if t1459.count_ones() <= 2 {
											let t1460 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
											let t1461 = core::mem::transmute::<R<1>, [u32; 16]>(x33);
											let t1462 = core::mem::transmute::<R<2>, [u32; 32]>(x124);
											let mut t1463 = [0u32; 16];
											let mut t1464 = t1459;
											while t1464 != 0 {
												let j = t1464.trailing_zeros() as usize;
												t1464 &= t1464 - 1;
												let t1465 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t1460[j], t1461[j], ((t1462[16 + j] as u64) << 32 | t1462[j] as u64) as i64);
												t1463[j] = t1465;
											}
											t1458 = core::mem::transmute::<[u32; 16], R<1>>(t1463);
										} else {
											t1458 = ib4ba6d4e10d9f135(l, lid0, t1457, x1, x4, x33, x124);
										}
										x128 = t1458;
										let t1466: R<1> = R([vceqq_u32(x128[0], t102[0])]);
										let t1467 = eq64(x124, x19);
										let t1468: R<1> = R([vandq_u32(x20[0], t1467[0])]);
										let t1469: R<1> = R([vmvnq_u32(t1468[0])]);
										let t1470: R<1> = R([vandq_u32(t1466[0], t1469[0])]);
										let t1471: R<1> = R([vandq_u32(t1457[0], t1470[0])]);
										{
											res = R([vbslq_u32(t1471[0], t1367[0], res[0])]);
											live = R([vbicq_u32(live[0], t1471[0])]);
										}
										let t1472: R<1> = R([vbicq_u32(vandq_u32(t1457[0], live[0]), t1400[0])]);
										if any(&t1472) {
											x126 = R([vbslq_u32(t1472[0], t149[0], x126[0])]);
											let t1473: R<1> = R([vcneq_u32(x128[0], t102[0])]);
											let mut t1474 = Z1;
											let t1475: R<1> = R([vandq_u32(t1472[0], t1473[0])]);
											let t1476: R<1> = R([vbicq_u32(t1472[0], t1473[0])]);
											if any(&t1475) {
												let t1477: R<1> = R([vaddq_u32(x128[0], t144[0])]);
												let t1478: R<1> = R([vmulq_u32(t165[0], t1477[0])]);
												let t1479: R<1> = R([vaddq_u32(x4[0], t1478[0])]);
												let t1480 = ix_on(t1475, t1479);
												let t1481 = ld_u32(x1 as *const u8, t1480, 1);
												t1474 = R([vbslq_u32(t1475[0], t1481[0], t1474[0])]);
											}
											if any(&t1476) {
												let t1482: R<1>;
												let t1483 = bits(&t1476);
												if t1483.count_ones() <= 2 {
													let mut t1484 = [0u32; 16];
													let mut t1485 = t1483;
													while t1485 != 0 {
														let j = t1485.trailing_zeros() as usize;
														t1485 &= t1485 - 1;
														let t1486 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t1484[j] = t1486;
													}
													t1482 = core::mem::transmute::<[u32; 16], R<1>>(t1484);
												} else {
													let t1487 = ia74b283322bfa4b0(l, lid0, t1476, 255u32, 255u32, 0u32);
													t1482 = splat(t1487);
												}
												t1474 = R([vbslq_u32(t1476[0], t1482[0], t1474[0])]);
											}
											x127 = R([vbslq_u32(t1472[0], t1474[0], x127[0])]);
										}
									}
									let t1488: R<1> = R([vbicq_u32(t1455[0], t1456[0])]);
									if any(&t1488) {
										let t1489: R<1> = R([vceqq_u32(x126[0], t1367[0])]);
										let t1490: R<1> = R([vandq_u32(t1488[0], t1489[0])]);
										{
											res = R([vbslq_u32(t1490[0], t1367[0], res[0])]);
											live = R([vbicq_u32(live[0], t1490[0])]);
										}
										let t1491: R<1> = R([vbicq_u32(t1488[0], t1489[0])]);
										if any(&t1491) {
											let t1492: R<1> = R([vceqq_u32(x126[0], t103[0])]);
											let t1493: R<1> = R([vandq_u32(t1491[0], t1492[0])]);
											{
												res = R([vbslq_u32(t1493[0], t181[0], res[0])]);
												live = R([vbicq_u32(live[0], t1493[0])]);
											}
										}
									}
									let t1494: R<1> = R([vbicq_u32(vandq_u32(t1455[0], live[0]), t1400[0])]);
									if any(&t1494) {
										let t1495 = splat(1u32.wrapping_shl(x123 as u32));
										let t1496: R<1> = R([vorrq_u32(x122[0], t1495[0])]);
										x122 = R([vbslq_u32(t1494[0], t1496[0], x122[0])]);
										let t1497: R<1> = R([vmulq_u32(t165[0], x125[0])]);
										let t1498: R<1> = R([vaddq_u32(x4[0], t1497[0])]);
										let t1499 = words1(t1498);
										stj_u32(t1494, x126, |j| (x1 as *mut u8).add(t1499[j] as usize * 1));
										let t1500: R<1> = R([vaddq_u32(x125[0], t144[0])]);
										let t1501: R<1> = R([vmulq_u32(t165[0], t1500[0])]);
										let t1502: R<1> = R([vaddq_u32(x4[0], t1501[0])]);
										let t1503 = words1(t1502);
										stj_u32(t1494, x127, |j| (x1 as *mut u8).add(t1503[j] as usize * 1));
										let t1504: R<1> = R([x124[0]]);
										let t1505: R<1> = R([vaddq_u32(x125[0], t149[0])]);
										let t1506: R<1> = R([vmulq_u32(t165[0], t1505[0])]);
										let t1507: R<1> = R([vaddq_u32(x4[0], t1506[0])]);
										let t1508 = words1(t1507);
										stj_u32(t1494, t1504, |j| (x1 as *mut u8).add(t1508[j] as usize * 1));
										let t1509 = shr64(x124, 32u64 as u32);
										let t1510: R<1> = R([t1509[0]]);
										let t1511: R<1> = R([vaddq_u32(x125[0], t163[0])]);
										let t1512: R<1> = R([vmulq_u32(t165[0], t1511[0])]);
										let t1513: R<1> = R([vaddq_u32(x4[0], t1512[0])]);
										let t1514 = words1(t1513);
										stj_u32(t1494, t1510, |j| (x1 as *mut u8).add(t1514[j] as usize * 1));
									}
								}
								let t1515: R<1> = R([vandq_u32(t1397[0], live[0])]);
								let t1516 = x123;
								x123 = x123.wrapping_add(1u32);
								t1397 = R([vandq_u32(t1397[0], live[0])]);
							}
							if any(&live) {
								let t1517 = splat(7u32);
								let t1518: R<1> = R([vaddq_u32(x33[0], t1517[0])]);
								let t1519: R<1> = R([vmulq_u32(t165[0], t1518[0])]);
								let t1520: R<1> = R([vaddq_u32(x4[0], t1519[0])]);
								let t1521 = words1(t1520);
								stj_u32(live, x122, |j| (x1 as *mut u8).add(t1521[j] as usize * 1));
								let t1522: R<1> = R([vaddq_u32(x4[0], t247[0])]);
								let t1523 = words1(t1522);
								stj_u32(live, x34, |j| (x1 as *mut u8).add(t1523[j] as usize * 1));
								res = R([vbslq_u32(live[0], t103[0], res[0])]);
								live = R([vbicq_u32(live[0], live[0])]);
							}
						}
					}
				}
			}
		}
	}
	res
}

