//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b9b270e9562338a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	x2 = i46ba30499d95dd4a(l, lid0, live, t2, x1);
	let t3 = addrs_w(x2, live);
	let t4 = x2 + splat64(432u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add(432u64 as u64 as usize));
	x3 = t4;
	let t6 = addrs_w(x3, live);
	x4 = 0u32;
	let t7 = x3 + splat64(24u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t8[j] as *const u8) as *const u8);
	let mut t9 = live;
	loop {
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x5[0])]);
		t9 = R([vandq_u32(t9[0], t11[0])]);
		if !any(&t9) { break; }
		let mut t12 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t13 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t14: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
		let t15 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t3[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t17 = x3 + splat64(x6 as u64);
		let t18: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6 as u64) as u64 as usize));
		let t19 = ldj_u32(|j| (t18[j] as *const u8) as *const u8);
		let t20 = splat(16u32);
		let t21: R<1> = R([vandq_u32(t19[0], t20[0])]);
		let t22 = Z1;
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t24, 208);
		let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t23[0], t26[0])]);
		let t28 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t27[0], t28[0])]);
		x10 = 0u32;
		let mut t29 = t9;
		loop {
			let t30 = splat(x10);
			let t31: R<1> = R([vcltq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], x9[0])]);
			t29 = R([vandq_u32(t29[0], t32[0])]);
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x10);
					t38[j] = t40;
				}
				t36 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				let t41: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t42: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t43 = cat_w(lo(t41), lo(t42));
				let t44 = splat64(x0b as usize as u64) + t43;
				let t45 = cat_w(lo(t44), hi(t44));
				let t46 = splat(x10);
				t36 = i046cb95311d890c8(l, lid0, t29, t45, t46);
			}
			let t47: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			x9 = R([vbslq_u32(t29[0], t47[0], x9[0])]);
			let t48: R<1> = R([vandq_u32(t29[0], live[0])]);
			let t49 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t50: R<1> = R([vmvnq_u32(x9[0])]);
		let t51: R<1> = R([vandq_u32(t9[0], t50[0])]);
		if any(&t51) {
			t12 = R([vorrq_u32(t12[0], t51[0])]);
		}
		let t52: R<1> = R([vbicq_u32(vandq_u32(t9[0], live[0]), t12[0])]);
		if any(&t52) {
			let t53: R<2>;
			let t54 = bits(&t52);
			if t54.count_ones() <= 2 {
				let mut t55 = [0u32; 16];
				let mut t56 = t54;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
					let t58: u64 = t57 as u64;
					t55[j] = t58 as u32;
					t55[8 + j] = (t58 >> 32) as u32;
				}
				t53 = core::mem::transmute::<[u32; 16], R<2>>(t55);
			} else {
				let t59: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
				let t60: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
				let t61 = cat_w(lo(t59), lo(t60));
				let t62 = splat64(x0b as usize as u64) + t61;
				let t63 = cat_w(lo(t62), hi(t62));
				t53 = ib450a0b110bca58b(l, lid0, t52, t63, 0u32);
			}
			x11 = t53;
			let t64 = ix_on(t52, t0);
			let t65 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t64, 208);
			let t66 = splat(1u32);
			let t67: R<1> = R([vcgtq_u32(t65[0], t66[0])]);
			let t68: R<1> = R([vandq_u32(t52[0], t67[0])]);
			if any(&t68) {
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t69 = t68;
				loop {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t70, 208);
					let t72 = splat(x13);
					let t73: R<1> = R([vcltq_u32(t72[0], t71[0])]);
					t69 = R([vandq_u32(t69[0], t73[0])]);
					if !any(&t69) { break; }
					let t74: R<2>;
					let t75 = bits(&t69);
					if t75.count_ones() <= 2 {
						let mut t76 = [0u32; 16];
						let mut t77 = t75;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x13);
							let t79: u64 = t78 as u64;
							t76[j] = t79 as u32;
							t76[8 + j] = (t79 >> 32) as u32;
						}
						t74 = core::mem::transmute::<[u32; 16], R<2>>(t76);
					} else {
						let t80: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t81: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t82 = cat_w(lo(t80), lo(t81));
						let t83 = splat64(x0b as usize as u64) + t82;
						let t84 = cat_w(lo(t83), hi(t83));
						t74 = ib450a0b110bca58b(l, lid0, t69, t84, x13);
					}
					let t85: R<2>;
					let t86 = bits(&t69);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t74);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t87[8 + j] as u64) << 32 | t87[j] as u64, (t88[8 + j] as u64) << 32 | t88[j] as u64);
							let t92: u64 = t91;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 16], R<2>>(t89);
					} else {
						let t93 = splat64(0u64);
						t85 = i9746db4fcee249a6(l, lid0, t69, t93, 0u32, x12, t74);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t85[r], x12[r])));
					let t94: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t95 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t96: R<2>;
				let t97 = bits(&t68);
				if t97.count_ones() <= 2 {
					let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x12);
					let mut t99 = [0u32; 16];
					let mut t100 = t97;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[8 + j] as u64) << 32 | t98[j] as u64, 24301u64);
						let t102: u64 = t101;
						t99[j] = t102 as u32;
						t99[8 + j] = (t102 >> 32) as u32;
					}
					t96 = core::mem::transmute::<[u32; 16], R<2>>(t99);
				} else {
					let t103 = splat64(0u64);
					let t104 = splat64(24301u64);
					t96 = i9746db4fcee249a6(l, lid0, t68, t103, 0u32, x12, t104);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t68[0], t96[r], x11[r])));
			}
			let t105: R<1> = R([x8[0]]);
			let t106: R<2>;
			let t107 = bits(&t52);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t109 = [0u32; 16];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t108[8 + j] as u64) << 32 | t108[j] as u64);
					let t112: u64 = t111;
					t109[j] = t112 as u32;
					t109[8 + j] = (t112 >> 32) as u32;
				}
				t106 = core::mem::transmute::<[u32; 16], R<2>>(t109);
			} else {
				t106 = i524dbc1ccc23b93c(l, lid0, t52, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t113: R<1>;
			let t114 = bits(&t52);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t105);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], (t117[8 + j] as u64) << 32 | t117[j] as u64);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i2254014b8aca3c04(l, lid0, t52, x2, t105, t106);
			}
			let t121: R<1> = R([vceqq_u32(t113[0], t22[0])]);
			let t122: R<1> = R([vandq_u32(t52[0], t121[0])]);
			{
				let t123 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t122[0], t123[0], res[0])]);
				live = R([vbicq_u32(live[0], t122[0])]);
			}
		}
		let t124: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t125 = x4;
		x4 = x4.wrapping_add(1u32);
		t9 = R([vandq_u32(t9[0], live[0])]);
	}
	if any(&live) {
		let t126 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t126[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `seq_b`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbb94840f076e1b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> [u8; 32] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(68usize) as *const u32).read_unaligned();
	let mut x3_0: u32 = 0;
	let mut x3_4: u32 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x3_16: u32 = 0;
	let mut x3_20: u32 = 0;
	let mut x3_24: u32 = 0;
	let mut x3_28: u32 = 0;
	let mut live = k;
	let mut res: [u8; 32] = [0u8; 32];
	if !any(&live) { return res; }
	let t0: u32;
	if ((x2) == (0u32)) {
		t0 = 3u32;
	} else {
		t0 = 4u32;
	}
	x3_0 = t0;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t1 = ie943971df8d11813(l, lid0, live, x0, a1.wrapping_add(x1), 0u32, 0u32);
	x3_20 = (a0.wrapping_add((t1.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2);
	x3_24 = i9be79de6207788fc(l, lid0, live, x0, x1, x2, 0u32);
	x3_28 = 64u32;
	let mut t2 = [0u8; 32];
	(t2.as_mut_ptr().add(0) as *mut u32).write_unaligned(x3_0);
	(t2.as_mut_ptr().add(4) as *mut u32).write_unaligned(x3_4);
	(t2.as_mut_ptr().add(8) as *mut u32).write_unaligned(x3_8);
	(t2.as_mut_ptr().add(12) as *mut u32).write_unaligned(x3_12);
	(t2.as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16);
	(t2.as_mut_ptr().add(20) as *mut u32).write_unaligned(x3_20);
	(t2.as_mut_ptr().add(24) as *mut u32).write_unaligned(x3_24);
	(t2.as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28);
	res = (t2.as_ptr() as *const [u8; 32]).read_unaligned();
	return res;
}

/// `wn_pow2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbf6b954fc208f1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut x1 = Z1;
	let mut live = k;
	let mut res = Z1;
	x1 = splat(16u32);
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
				let mut x0_j: u32 = t3[j];
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t4[j];
				loop {
					if !(x1_j < x0_j) { break; }
					x1_j = x1_j.wrapping_mul(2u32);
				}
				let mut t5 = words1(x1);
				t5[j] = x1_j as u32;
				x1 = regs1(t5);
			}
			break;
		}
		let t6: R<1> = R([vcltq_u32(x1[0], x0[0])]);
		t0 = R([vandq_u32(t0[0], t6[0])]);
		if !any(&t0) { break; }
		let t7 = splat(2u32);
		let t8: R<1> = R([vmulq_u32(x1[0], t7[0])]);
		x1 = R([vbslq_u32(t0[0], t8[0], x1[0])]);
	}
	res = x1;
	return res;
}

/// `bloom_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bed1daace9e24c3(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let [mut x1, mut x2] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(10u32);
	let t1: R<1> = R([vmulq_u32(x0[0], t0[0])]);
	let t2 = splat(63u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	x1 = R([vshlq_u32(t3[0], vdupq_n_s32(-6))]);
	x2 = splat(1u32);
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut x1_j: u32 = t7[j];
				let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t8[j];
				loop {
					if !(x2_j < x1_j) { break; }
					x2_j = x2_j.wrapping_mul(2u32);
				}
				let mut t9 = words1(x2);
				t9[j] = x2_j as u32;
				x2 = regs1(t9);
			}
			break;
		}
		let t10: R<1> = R([vcltq_u32(x2[0], x1[0])]);
		t4 = R([vandq_u32(t4[0], t10[0])]);
		if !any(&t4) { break; }
		let t11 = splat(2u32);
		let t12: R<1> = R([vmulq_u32(x2[0], t11[0])]);
		x2 = R([vbslq_u32(t4[0], t12[0], x2[0])]);
	}
	res = x2;
	return res;
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bff8852ccb1ac8f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_44: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_44);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `clif_col_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c06cd8fdc5c23b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u64 = 0;
	let mut x15: u64 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u64 = 0;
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
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned();
	x8 = x5;
	x9 = x6 as u64;
	x10 = x9.wrapping_shr(((x8 & 63u32) as u64) as u32);
	x11 = x10.wrapping_add(1u64);
	x12 = i5923df5ac12442c6(l, lid0, live, x11);
	x13 = 63u32.wrapping_sub(x12);
	x14 = 1u64;
	x15 = x14.wrapping_shl(((x13 & 63u32) as u64) as u32);
	x16 = x15.wrapping_add(18446744073709551615u64);
	x17 = x16.wrapping_shl(((x8 & 63u32) as u64) as u32);
	x18 = x9.wrapping_sub(x17);
	x19 = x8.wrapping_add(x13);
	x20 = x19.wrapping_add(18446744073709551614u64 as u32);
	x21 = x18.wrapping_shr(((x20 & 63u32) as u64) as u32) as u32;
	let t0: u32;
	if ((2u32) < (32u32)) {
		t0 = x13.wrapping_shl(2u32 as u32);
	} else {
		t0 = 0u32;
	}
	x22 = t0;
	x23 = x22.wrapping_add(x21);
	let t1: u32;
	if ((((x20) & (63u32))) < (32u32)) {
		t1 = (x14 as u32).wrapping_shl((x20 & 31u32) as u32);
	} else {
		t1 = 0u32;
	}
	x24 = t1;
	x25 = x24.wrapping_add(18446744073709551615u64 as u32);
	x26 = (x18 as u32) & x25;
	let t2: u32;
	if ((3u32) < (32u32)) {
		t2 = x23.wrapping_shl(3u32 as u32);
	} else {
		t2 = 0u32;
	}
	x27 = t2;
	x28 = x4.wrapping_add(x27);
	x29 = (x0.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x30 = x4.wrapping_add(x29);
	x31 = x7;
	x32 = x26.wrapping_mul(x31);
	x33 = x30.wrapping_add(x32);
	res = x33;
	return res;
}

/// `wv_xsame`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c08aceadf90fa9b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>, x12: u32, x13: u32) -> R<1> {
	let mut x14: [R<1>; 6] = [Z1; 6];
	let mut x17: u32 = 0;
	let [mut x15, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8931cccbac3f4874(l, lid0, live, x1, x4, x6, x11, x12, x13, &mut x14);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vcneq_u32(x14[4][0], x10[0])]);
	let t3: R<1> = R([vorrq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vcneq_u32(x14[1][0], x9[0])]);
	let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t10[j], 0u32);
				t11[j] = t13;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			let t14 = splat64(x6 as usize as u64);
			let t15 = Z1;
			t8 = i5eb6b67aede8ef98(l, lid0, live, t14, x11, t15);
		}
		let t16 = ix_on(live, t8);
		let t17 = ld_u32(x6 as *const u8, t16, 1);
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t20[j], x12);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 8], R<1>>(t21);
		} else {
			let t24 = splat64(x1 as usize as u64);
			let t25 = splat(x12);
			t18 = ibc0c30cbf3bd0e8e(l, lid0, live, t24, t17, t25);
		}
		x15 = t18;
		x16 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x17 = 0u32;
		let mut t26 = live;
		loop {
			let t27 = splat(x17);
			let t28: R<1> = R([vcltq_u32(t27[0], x9[0])]);
			let t29: R<1> = R([vandq_u32(t28[0], x16[0])]);
			t26 = R([vandq_u32(t26[0], t29[0])]);
			if !any(&t26) { break; }
			let t30 = splat(x17);
			let t31 = i1a185f4cbea31686(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t30);
			let t32 = splat(x17);
			let t33 = i1a185f4cbea31686(l, lid0, t26, arg0, x1, x2, x3, x4, x5, x6, x11, x15, t32);
			let t34 = eq64(t31, t33);
			x16 = R([vbslq_u32(t26[0], t34[0], x16[0])]);
			let t35: R<1> = R([vandq_u32(t26[0], live[0])]);
			let t36 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		res = R([vbslq_u32(live[0], x16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rg_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c19617aed58d7aa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], t4[0])]);
	let t7: R<1> = R([vaddq_u32(t0[0], t6[0])]);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	res = R([vaddq_u32(x1[0], t8[0])]);
	return res;
}

/// `po_term`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c39d9e35b4534f8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: u32, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i2402dc71617e3cf6(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t6 = splat(x3);
	let t7 = x1b.wrapping_add(72u64 as usize);
	res = i6b498fcb3f70d57f(l, lid0, live, x0, t2, t7, x1i, t5, t6, &mut (*x4));
	return res;
}

/// `k0_pass_docs_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c7365b86accaac8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x22, mut x24, mut x26, mut x28] = [Z1; 4];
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x16);
	let t15 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x18);
	let t16 = ia847df80af381a4b(l, lid0, splat(u32::MAX), arg5, 2u32, t15 as u64);
	if !(t16) {
		return;
	}
	let t17 = iota(x9);
	let t18 = Z1;
	let t19: R<1> = R([vceqq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vandq_u32(vdupq_n_u32(if x13 == 0u32 { u32::MAX } else { 0 }), t19[0])]);
	if any(&t20) {
		let t21: R<2>;
		let t22 = bits(&t20);
		let mut t23 = [0u32; 16];
		let mut t24 = t22;
		while t24 != 0 {
			let j = t24.trailing_zeros() as usize;
			t24 &= t24 - 1;
			let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t26: u64 = t25 as usize as u64;
			t23[j] = t26 as u32;
			t23[8 + j] = (t26 >> 32) as u32;
		}
		t21 = core::mem::transmute::<[u32; 16], R<2>>(t23);
		let t27 = i29dfa8ef7b602867(l, lid0, t20, t21);
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t28: R<1>;
			let t29 = bits(&t20);
			let mut t30 = [0u32; 8];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
				t30[j] = t32;
			}
			t28 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			let t33 = splat(4u32);
			let t34: R<1> = R([vsubq_u32(t28[0], t33[0])]);
			let t35 = splat(8u32);
			let t36: R<1> = R([vsubq_u32(t34[0], t35[0])]);
			let t37 = splat(x20);
			let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
			let t39 = ia6b5768d1d484c62(l, lid0, t20, x17, t38);
			let t40: R<2>;
			let t41 = bits(&t20);
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t45 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t44);
				t42[j] = vgetq_lane_u32::<0>(t45[0]);
				t42[8 + j] = vgetq_lane_u32::<0>(t45[1]);
			}
			t40 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			let t46: R<1>;
			let t47 = bits(&t20);
			let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let mut t49 = [0u32; 8];
			let mut t50 = t47;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
				let t52: *const u8 = ((t39.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t53 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t51, t52, (t48[8 + j] as u64) << 32 | t48[j] as u64);
				t49[j] = vgetq_lane_u32::<0>(t53[0]);
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t49);
			x22 = t46;
			let t54 = splat(4294967295u32);
			let t55: R<1> = R([vceqq_u32(x22[0], t54[0])]);
			let mut t56 = Z1;
			let t57: R<1> = R([vandq_u32(t20[0], t55[0])]);
			let t58: R<1> = R([vbicq_u32(t20[0], t55[0])]);
			{
				t56 = R([vbslq_u32(t57[0], t18[0], t56[0])]);
			}
			{
				t56 = R([vbslq_u32(t58[0], x22[0], t56[0])]);
			}
			let t59: u32;
			if ((x20) == (7u32)) {
				t59 = 8u32;
			} else {
				let t60: u32;
				if ((x20) == (6u32)) {
					t60 = 6u32;
				} else {
					t60 = x20.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
				}
				t59 = t60;
			}
			let t61 = bits(&t20);
			if t61 != 0 {
			    let j = 31 - t61.leading_zeros() as usize;
			    (x15.wrapping_add((388u32.wrapping_add(4u32.wrapping_mul(t59)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t56)[j]);
			}
			let t62 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t63 = i7a65648a5ac5d0ec(l, lid0, t20, x17, 104u32);
		let t64: R<2>;
		let t65 = bits(&t20);
		let mut t66 = [0u32; 16];
		let mut t67 = t65;
		while t67 != 0 {
			let j = t67.trailing_zeros() as usize;
			t67 &= t67 - 1;
			let t68 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t63.as_ptr());
			t66[j] = vgetq_lane_u32::<0>(t68[0]);
			t66[8 + j] = vgetq_lane_u32::<0>(t68[1]);
		}
		t64 = core::mem::transmute::<[u32; 16], R<2>>(t66);
		let t69: R<1>;
		let t70 = bits(&t20);
		let t71 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
		let mut t72 = [0u32; 8];
		let mut t73 = t70;
		while t73 != 0 {
			let j = t73.trailing_zeros() as usize;
			t73 &= t73 - 1;
			let t74: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t75 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t74, t63.as_ptr(), (t71[8 + j] as u64) << 32 | t71[j] as u64);
			t72[j] = vgetq_lane_u32::<0>(t75[0]);
		}
		t69 = core::mem::transmute::<[u32; 8], R<1>>(t72);
		x24 = t69;
		let t76 = splat(4294967295u32);
		let t77: R<1> = R([vceqq_u32(x24[0], t76[0])]);
		let mut t78 = Z1;
		let t79: R<1> = R([vandq_u32(t20[0], t77[0])]);
		let t80: R<1> = R([vbicq_u32(t20[0], t77[0])]);
		{
			t78 = R([vbslq_u32(t79[0], t18[0], t78[0])]);
		}
		{
			t78 = R([vbslq_u32(t80[0], x24[0], t78[0])]);
		}
		let t81 = bits(&t20);
		if t81 != 0 {
		    let j = 31 - t81.leading_zeros() as usize;
		    (x15.wrapping_add(424usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t78)[j]);
		}
		let t82: R<1>;
		let t83 = bits(&t20);
		let mut t84 = [0u32; 8];
		let mut t85 = t83;
		while t85 != 0 {
			let j = t85.trailing_zeros() as usize;
			t85 &= t85 - 1;
			let t86 = ic639b04a99bb38ef(l, lid0, splat(u32::MAX), x17);
			t84[j] = t86;
		}
		t82 = core::mem::transmute::<[u32; 8], R<1>>(t84);
		let t87 = splat(33u32);
		let t88: R<1> = R([vsubq_u32(t82[0], t87[0])]);
		let t89 = splat(7u32);
		let t90: R<1> = R([vaddq_u32(t88[0], t89[0])]);
		let t91 = ia6b5768d1d484c62(l, lid0, t20, x17, t90);
		let t92: R<2>;
		let t93 = bits(&t20);
		let mut t94 = [0u32; 16];
		let mut t95 = t93;
		while t95 != 0 {
			let j = t95.trailing_zeros() as usize;
			t95 &= t95 - 1;
			let t96: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t97 = ic3d8fb38c4db8bb7(l, lid0, splat(u32::MAX), t96);
			t94[j] = vgetq_lane_u32::<0>(t97[0]);
			t94[8 + j] = vgetq_lane_u32::<0>(t97[1]);
		}
		t92 = core::mem::transmute::<[u32; 16], R<2>>(t94);
		let t98: R<1>;
		let t99 = bits(&t20);
		let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t92);
		let mut t101 = [0u32; 8];
		let mut t102 = t99;
		while t102 != 0 {
			let j = t102.trailing_zeros() as usize;
			t102 &= t102 - 1;
			let t103: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
			let t104: *const u8 = ((t91.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
			let t105 = i6c876f4786e0a0f8(l, lid0, splat(u32::MAX), t103, t104, (t100[8 + j] as u64) << 32 | t100[j] as u64);
			t101[j] = vgetq_lane_u32::<0>(t105[0]);
		}
		t98 = core::mem::transmute::<[u32; 8], R<1>>(t101);
		x26 = t98;
		let t106: R<1> = R([vceqq_u32(x26[0], t76[0])]);
		let mut t107 = Z1;
		let t108: R<1> = R([vandq_u32(t20[0], t106[0])]);
		let t109: R<1> = R([vbicq_u32(t20[0], t106[0])]);
		{
			t107 = R([vbslq_u32(t108[0], t18[0], t107[0])]);
		}
		{
			t107 = R([vbslq_u32(t109[0], x26[0], t107[0])]);
		}
		let t110 = bits(&t20);
		if t110 != 0 {
		    let j = 31 - t110.leading_zeros() as usize;
		    (x15.wrapping_add(416usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t107)[j]);
		}
	}
	let t111 = i6ff23ecfa78ca21a(l, lid0, arg0, x16, x17, x13);
	x28 = t18;
	x29 = i8c2e34f872a36041(l, lid0, arg0, x16, x13);
	x30 = x9;
	loop {
		let t112 = iota(x30);
		let t113 = splat(x29);
		let t114: R<1> = R([vcltq_u32(t112[0], t113[0])]);
		if !all(&t114) { break; }
		let t115 = i7eaf2568c14935ad(l, lid0, splat(u32::MAX), t111.as_ptr(), x30);
		let mut t116 = Z1;
		let t117: R<1> = R([vmvnq_u32(t115[0])]);
		{
			let t118 = splat(1u32);
			t116 = R([vbslq_u32(t115[0], t118[0], t116[0])]);
		}
		{
			t116 = R([vbslq_u32(t117[0], t18[0], t116[0])]);
		}
		x28 = R([vaddq_u32(x28[0], t116[0])]);
		x30 = x30.wrapping_add(x10);
	}
	let mut t119 = live;
	loop {
		let t120 = iota(x30);
		let t121 = splat(x29);
		let t122: R<1> = R([vcltq_u32(t120[0], t121[0])]);
		t119 = R([vandq_u32(t119[0], t122[0])]);
		if !any(&t119) { break; }
		let t123: R<1>;
		let t124 = bits(&t119);
		if t124.count_ones() <= 2 {
			let mut t125 = [0u32; 8];
			let mut t126 = t124;
			while t126 != 0 {
				let j = t126.trailing_zeros() as usize;
				t126 &= t126 - 1;
				let t127 = id9b4969f93a71fd3(l, lid0, t111.as_ptr(), x30.wrapping_add(j as u32));
				t125[j] = vgetq_lane_u32::<0>(t127[0]);
			}
			t123 = core::mem::transmute::<[u32; 8], R<1>>(t125);
		} else {
			t123 = i7eaf2568c14935ad(l, lid0, t119, t111.as_ptr(), x30);
		}
		let mut t128 = Z1;
		let t129: R<1> = R([vandq_u32(t119[0], t123[0])]);
		let t130: R<1> = R([vbicq_u32(t119[0], t123[0])]);
		{
			let t131 = splat(1u32);
			t128 = R([vbslq_u32(t129[0], t131[0], t128[0])]);
		}
		{
			t128 = R([vbslq_u32(t130[0], t18[0], t128[0])]);
		}
		let t132: R<1> = R([vaddq_u32(x28[0], t128[0])]);
		x28 = R([vbslq_u32(t119[0], t132[0], x28[0])]);
		let t133: R<1> = R([vandq_u32(t119[0], live[0])]);
		x30 = x30.wrapping_add(x10);
	}
	let t134 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x28, x9, x10, arg8);
	x28 = splat(t134);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t135: R<1> = R([vceqq_u32(t17[0], t18[0])]);
		let t136: R<1> = R([vandq_u32(live[0], t135[0])]);
		{
			let t137 = bits(&t136);
			if t137 != 0 {
			    let j = 31 - t137.leading_zeros() as usize;
			    (x15.wrapping_add((428u32.wrapping_add(4u32.wrapping_mul(x13)) as u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x28)[j]);
			}
		}
	}
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ca1addfe31db917(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i51f172e069326144(l, lid0, live, x0, x1);
	let t1 = i39424e0107048d74(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wv_run_bucket`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cbe82f826aec154(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x4, mut x6, mut x7, mut x9, mut x10] = [Z1; 5];
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t3 = t2 + splat64(360u64);
	x4 = lda_u32(t3, live);
	let t4 = Z1;
	let t5: R<1> = R([vceqq_u32(x4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		x5 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 144);
		let t9 = addrs_w(x5, live);
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			t12 = i520f3b4e29864296(l, lid0, live, t11, x1);
		}
		x6 = t12;
		let t19 = splat(4294967295u32);
		x7 = t19;
		x8 = 0u32;
		let t20: R<1>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t22[j]);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i6014be497089977a(l, lid0, live, x4);
		}
		let t26: R<1> = R([t20[0]]);
		let t27 = x5 + cat_w(t26, Z1);
		x9 = lda_u32(t27, live);
		let mut t28 = live;
		loop {
			let t29 = splat(x8);
			let t30: R<1> = R([vcltq_u32(t29[0], x9[0])]);
			let t31: R<1> = R([vceqq_u32(x7[0], t19[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			t28 = R([vandq_u32(t28[0], t32[0])]);
			if !any(&t28) { break; }
			let t33: R<1>;
			let t34 = bits(&t28);
			if t34.count_ones() <= 2 {
				let t35 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t37 = [0u32; 8];
				let mut t38 = t34;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t35[8 + j] as u64) << 32 | t35[j] as u64) as usize as *const u8, t36[j], x8, 0u32);
					t37[j] = t39;
				}
				t33 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(x8);
				t33 = i7eaadaf05cc83777(l, lid0, t28, x5, x4, t40, 0u32);
			}
			let t41: R<1> = R([vceqq_u32(t33[0], x2[0])]);
			let t42: R<1> = R([vandq_u32(t28[0], t41[0])]);
			let mut t43: R<1> = t41;
			if any(&t42) {
				let t44: R<1>;
				let t45 = bits(&t42);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
					let t47 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t48 = [0u32; 8];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t46[8 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], x8, 1u32);
						t48[j] = t50;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t48);
				} else {
					let t51 = splat(x8);
					t44 = i7eaadaf05cc83777(l, lid0, t42, x5, x4, t51, 1u32);
				}
				let t52: R<1> = R([vceqq_u32(t44[0], x6[0])]);
				t43 = R([vbslq_u32(t42[0], t52[0], t43[0])]);
			}
			let t53: R<1> = R([vandq_u32(t28[0], t43[0])]);
			{
				let t54 = splat(x8);
				x7 = R([vbslq_u32(t53[0], t54[0], x7[0])]);
			}
			let t55: R<1> = R([vandq_u32(t28[0], live[0])]);
			let t56 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t57: R<1> = R([vceqq_u32(x7[0], t19[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			res = R([vbslq_u32(t58[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let t59: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t60: R<1> = R([vorrq_u32(x2[0], t59[0])]);
			let t61 = splat(2654435769u32);
			x10 = R([veorq_u32(t61[0], t60[0])]);
			x11 = 0u32;
			let mut t62 = live;
			loop {
				let t63 = ix_on(t62, t0);
				let t64 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t63, 144);
				let t65: R<1>;
				let t66 = bits(&t62);
				if t66.count_ones() <= 2 {
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(t64);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t69 = [0u32; 8];
					let mut t70 = t66;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, t68[j]);
						t69[j] = t71;
					}
					t65 = core::mem::transmute::<[u32; 8], R<1>>(t69);
				} else {
					t65 = i6b371e870e33c626(l, lid0, t62, t64, x1);
				}
				let t72 = splat(x11);
				let t73: R<1> = R([vcltq_u32(t72[0], t65[0])]);
				t62 = R([vandq_u32(t62[0], t73[0])]);
				if !any(&t62) { break; }
				let t74: R<1> = R([vshlq_u32(x6[0], vnegq_s32(vdupq_n_s32((x11 & 31) as i32)))]);
				let t75 = splat(1u32);
				let t76: R<1> = R([vandq_u32(t74[0], t75[0])]);
				let t77: R<1> = R([vcneq_u32(t76[0], t4[0])]);
				let t78: R<1> = R([vandq_u32(t62[0], t77[0])]);
				if any(&t78) {
					let t79: R<1>;
					let t80 = bits(&t78);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], x11);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = splat(x11);
						t79 = i76407ef7fb0397e1(l, lid0, t78, x1, t85);
					}
					let t86 = i10d413978a115913(l, lid0, t78, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t78);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let mut t91 = [0u32; 8];
						let mut t92 = t88;
						while t92 != 0 {
							let j = t92.trailing_zeros() as usize;
							t92 &= t92 - 1;
							let t93 = i2051413a3e6cf3cc(l, lid0, splat(u32::MAX), t89[j], ((t90[8 + j] as u64) << 32 | t90[j] as u64) as i64);
							t91[j] = t93;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t91);
					} else {
						t87 = i6a7b18f3f38f0fb7(l, lid0, t78, x10, t86);
					}
					x10 = R([vbslq_u32(t78[0], t87[0], x10[0])]);
				}
				let t94: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t95 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t96: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
			x10 = R([veorq_u32(x10[0], t96[0])]);
			let t97: R<1>;
			let t98 = bits(&live);
			if t98.count_ones() <= 2 {
				let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t102 = [0u32; 8];
				let mut t103 = t98;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t99[8 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, t100[j], t101[j], 4u32);
					t102[j] = t104;
				}
				t97 = core::mem::transmute::<[u32; 8], R<1>>(t102);
			} else {
				t97 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 4u32);
			}
			(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t97[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
			let t105: R<1>;
			let t106 = bits(&live);
			if t106.count_ones() <= 2 {
				let t107 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t110 = [0u32; 8];
				let mut t111 = t106;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t107[8 + j] as u64) << 32 | t107[j] as u64) as usize as *const u8, t108[j], t109[j], 3u32);
					t110[j] = t112;
				}
				t105 = core::mem::transmute::<[u32; 8], R<1>>(t110);
			} else {
				t105 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 3u32);
			}
			let t113: R<1>;
			let t114 = bits(&live);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t117 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t118 = [0u32; 8];
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					let t120 = ic5c4b77ac9088e54(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], t117[j], 2u32);
					t118[j] = t120;
				}
				t113 = core::mem::transmute::<[u32; 8], R<1>>(t118);
			} else {
				t113 = i7eaadaf05cc83777(l, lid0, live, x5, x4, x7, 2u32);
			}
			let t121 = splat(1u32);
			let t122: R<1> = R([vsubq_u32(t113[0], t121[0])]);
			let t123: R<1> = R([vandq_u32(x10[0], t122[0])]);
			let t124 = splat(4u32);
			let t125: R<1> = R([vmulq_u32(t124[0], t123[0])]);
			let t126: R<1> = R([vaddq_u32(t105[0], t125[0])]);
			res = R([vbslq_u32(live[0], t126[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_ctz64`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cdd584c9bcaa26f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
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

/// `hp_up_near`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cfa47ceb118f54b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, mut x2: u32) {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	't0: loop {
		if !(x2.checked_div(2u32).unwrap_or(0) > 0u32) { break; }
		x3 = 2u32.wrapping_mul(x2.checked_div(2u32).unwrap_or(0).wrapping_sub(1u32).checked_div(2u32).unwrap_or(0));
		let t1: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
		let t2: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *const i64).read_unaligned();
		let t3 = i683642ad3f58906b(l, lid0, live, a0, t1, t2);
		if !(t3) {
			break 't0;
		}
		i0fddecb4ff05f357(l, lid0, live, x0, x1, x2, x3);
		x2 = x3;
	}
}

/// `rows_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d1e6755a9f85b05(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
	return res;
}

/// `rel_own`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d27fc58b0be2896(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(40u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	res = ib3a71fb5f5be7744(l, lid0, live, x0, t1, x2, x3);
	return res;
}

/// `pl_seen`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d2c3ac378cf3c07(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((x2) < (64u32)) {
		t0 = (x0.wrapping_add((x1.wrapping_add(424u32).wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned() as u64;
	} else {
		t0 = 0u64;
	}
	res = t0;
	return res;
}

/// `wv_end_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d4b6f6fcc7c03a8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x5 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x6 = ibc0c30cbf3bd0e8e(l, lid0, live, t4, x5, t5);
	let t6 = icd90e39e546fe129(l, lid0, live, x0, x5);
	let t7: R<1> = R([vceqq_u32(t6[0], t1[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	{
		let t9 = splat(4294967295u32);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t10 = id37f2151bf82602a(l, lid0, live, x0, x6);
		}
		let mut t16 = Z1;
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let t18: R<1> = R([vbicq_u32(live[0], t10[0])]);
		if any(&t17) {
			let t19: R<1>;
			let t20 = bits(&t17);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t22 = [0u32; 8];
				let mut t23 = t20;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t21[j]);
					t22[j] = t24;
				}
				t19 = core::mem::transmute::<[u32; 8], R<1>>(t22);
			} else {
				let t25 = splat64(x0 as usize as u64);
				t19 = i7c06c1558ed043dc(l, lid0, t17, t25, x6);
			}
			let t26 = splat(1u32);
			let t27: R<1> = R([vsubq_u32(t19[0], t26[0])]);
			let t28: R<1> = R([vaddq_u32(t27[0], t1[0])]);
			t16 = R([vbslq_u32(t17[0], t28[0], t16[0])]);
		}
		if any(&t18) {
			let t29: R<1>;
			let t30 = bits(&t18);
			if t30.count_ones() <= 2 {
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t32 = [0u32; 8];
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t31[j]);
					t32[j] = t34;
				}
				t29 = core::mem::transmute::<[u32; 8], R<1>>(t32);
			} else {
				let t35 = splat64(x0 as usize as u64);
				t29 = i7c06c1558ed043dc(l, lid0, t18, t35, x6);
			}
			t16 = R([vbslq_u32(t18[0], t29[0], t16[0])]);
		}
		let t36: R<1>;
		let t37 = bits(&live);
		if t37.count_ones() <= 2 {
			let t38 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
			let mut t39 = [0u32; 8];
			let mut t40 = t37;
			while t40 != 0 {
				let j = t40.trailing_zeros() as usize;
				t40 &= t40 - 1;
				let t41 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t38[j]);
				t39[j] = vgetq_lane_u32::<0>(t41[0]);
			}
			t36 = core::mem::transmute::<[u32; 8], R<1>>(t39);
		} else {
			let t42 = splat64(x1 as usize as u64);
			t36 = id5731f759ce68c43(l, lid0, live, t42, t16);
		}
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_step_arg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d79743b52ef3971(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = Z1;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i28f2cc2fe7408237(l, lid0, live, x0, x4);
	x7 = ia88efc4e3f2d8073(l, lid0, live, x0, x4);
	let t0 = splat(1u32);
	let t1: R<1> = R([vaddq_u32(x5[0], t0[0])]);
	let t2 = ie8e949bf2fc88d66(l, lid0, live, x0, x2, x3, x6, x7);
	x8 = R([vceqq_u32(t1[0], t2[0])]);
	let t3: R<1> = R([vandq_u32(live[0], x8[0])]);
	let mut t4: R<1> = x8;
	if any(&t3) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ie66e47c31f67939d(l, lid0, t3, t5, t6, x4, t7);
		let t9: R<2>;
		let t10 = bits(&t3);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 27u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t9 = i3101405974d17494(l, lid0, t3, x1, 27u32);
		}
		let t16 = eq64(t8, t9);
		t4 = R([vbslq_u32(t3[0], t16[0], t4[0])]);
	}
	let mut t17 = Z2;
	let t18: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t19: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t20 = splat64(((-1i32) as i64) as u64);
		t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
	}
	{
		let t21 = cat_w(lo(x5), Z1);
		t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
	}
	res = i8879e90130c64060(l, lid0, live, x0, x2, x3, x6, x7, t17);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d7f94ac7aa9952b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	if7e9bece56f26c96(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 8] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t31 = [0u32; 16];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[8 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t31);
			} else {
				t26 = i8662c43f4e55a1aa(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 16]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t51 = [0u32; 16];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 16], R<2>>(t51);
				} else {
					t46 = i22e1dc45614ecf98(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t65 = [0u32; 16];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[8 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 16], R<2>>(t65);
				} else {
					t60 = i87ee83fcd475e0d9(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_sketch_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d9598925ef083d8(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = icc6aaa53443cdadb(l, lid0, live, t0.as_ptr());
	}
	res = t4;
	return res;
}

/// `drop_parts_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5db2720792726622(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i1258c1a83ec70fba(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1258c1a83ec70fba(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `xt_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e07648aeeef717e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> [u8; 144] {
	let mut live = k;
	let mut res: [u8; 144] = [0u8; 144];
	let t0 = i030a048a7f345e47(l, lid0, live, arg0, x1, x2, x3, x4, x5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	res = (t0.as_ptr() as *const [u8; 144]).read_unaligned();
	return res;
}

/// `intern_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e0ae8cd6d6e8ce2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6_16: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6_16 = (x2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0d692dfd4793cfb8(l, lid0, live, t0.wrapping_add(x6_16 as usize), 24u64);
	return res;
}

