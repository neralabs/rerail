//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_may`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id27b4dc403d27512(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x7, mut x9] = [Z1; 3];
	let [mut x2, mut x3, mut x8, mut x11, mut x12] = [Z2; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	let t1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	x2 = i24e21c856eda1733(l, lid0, live, t1, x1);
	let t2 = addrs_w(x2, live);
	let t3 = x2 + splat64(432u64);
	let t4: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add(432u64 as u64 as usize));
	x3 = t3;
	let t5 = addrs_w(x3, live);
	x4 = 0u32;
	let t6 = x3 + splat64(24u64);
	let t7: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add(24u64 as u64 as usize));
	x5 = ldj_u32(|j| (t7[j] as *const u8) as *const u8);
	let mut t8 = live;
	loop {
		let t9 = splat(x4);
		let t10: R<1> = R([vcltq_u32(t9[0], x5[0])]);
		t8 = R([vandq_u32(t8[0], t10[0])]);
		if !any(&t8) { break; }
		let mut t11 = Z1;
		x6 = 64u32.wrapping_add(x4.wrapping_mul(16u32));
		let t12 = x3 + splat64(x6.wrapping_add(4u32) as u64);
		let t13: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(4u32) as u64) as u64 as usize));
		x7 = ldj_u32(|j| (t13[j] as *const u8) as *const u8);
		let t14 = x2 + splat64(400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64);
		let t15: [usize; 16] = core::array::from_fn(|j| t2[j].wrapping_add((400u32.wrapping_add(8u32.wrapping_mul(x4)) as u64) as u64 as usize));
		x8 = ldj_u64(|j| (t15[j] as *const u8) as *const u8);
		let t16 = x3 + splat64(x6 as u64);
		let t17: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6 as u64) as u64 as usize));
		let t18 = ldj_u32(|j| (t17[j] as *const u8) as *const u8);
		let t19 = splat(16u32);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		let t21 = Z1;
		let t22: R<1> = R([vcneq_u32(t20[0], t21[0])]);
		let t23 = x0 + splat64(136u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26: R<1> = R([vceqq_u32(x7[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
		let t28 = ne64(x8, splat64(0u64));
		x9 = R([vandq_u32(t27[0], t28[0])]);
		x10 = 0u32;
		let mut t29 = t8;
		loop {
			let t30 = splat(x10);
			let t31: R<1> = R([vcltq_u32(t30[0], x7[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], x9[0])]);
			t29 = R([vandq_u32(t29[0], t32[0])]);
			if !any(&t29) { break; }
			let t33 = x3 + splat64(x6.wrapping_add(8u32).wrapping_add(x10) as u64);
			let t34: [usize; 16] = core::array::from_fn(|j| t5[j].wrapping_add((x6.wrapping_add(8u32).wrapping_add(x10) as u64) as u64 as usize));
			let t35 = ldj_u8(|j| (t34[j] as *const u8) as *const u8);
			let t36: R<1>;
			let t37 = bits(&t29);
			if t37.count_ones() <= 2 {
				let t38 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t39 = [0u32; 16];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, x10);
					t39[j] = t41;
				}
				t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
			} else {
				let t42 = splat(x10);
				t36 = i046cb95311d890c8(l, lid0, t29, x0, t42);
			}
			let t43: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			x9 = R([vbslq_u32(t29[0], t43[0], x9[0])]);
			let t44: R<1> = R([vandq_u32(t29[0], live[0])]);
			let t45 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t46: R<1> = R([vmvnq_u32(x9[0])]);
		let t47: R<1> = R([vandq_u32(t8[0], t46[0])]);
		if any(&t47) {
			t11 = R([vorrq_u32(t11[0], t47[0])]);
		}
		let t48: R<1> = R([vbicq_u32(vandq_u32(t8[0], live[0]), t11[0])]);
		if any(&t48) {
			let t49: R<2>;
			let t50 = bits(&t48);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t52 = [0u32; 32];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t51[16 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, 0u32);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[16 + j] = (t55 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 32], R<2>>(t52);
			} else {
				t49 = ib7ea59d01a9d09cb(l, lid0, t48, x0, 0u32);
			}
			x11 = t49;
			let t56 = x0 + splat64(136u64);
			let t57: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
			let t58 = ldj_u32(|j| (t57[j] as *const u8) as *const u8);
			let t59 = splat(1u32);
			let t60: R<1> = R([vcgtq_u32(t58[0], t59[0])]);
			let t61: R<1> = R([vandq_u32(t48[0], t60[0])]);
			{
				x12 = splat64(2611923443488327891u64);
				x13 = 0u32;
				let mut t62 = t61;
				loop {
					let t63 = x0 + splat64(136u64);
					let t64: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(136u64 as u64 as usize));
					let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
					let t66 = splat(x13);
					let t67: R<1> = R([vcltq_u32(t66[0], t65[0])]);
					t62 = R([vandq_u32(t62[0], t67[0])]);
					if !any(&t62) { break; }
					let t68: R<2>;
					let t69 = bits(&t62);
					if t69.count_ones() <= 2 {
						let t70 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let mut t71 = [0u32; 32];
						let mut t72 = t69;
						while t72 != 0 {
							let j = t72.trailing_zeros() as usize;
							t72 &= t72 - 1;
							let t73 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t70[16 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8, x13);
							let t74: u64 = t73 as u64;
							t71[j] = t74 as u32;
							t71[16 + j] = (t74 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 32], R<2>>(t71);
					} else {
						t68 = ib7ea59d01a9d09cb(l, lid0, t62, x0, x13);
					}
					let t75: R<2>;
					let t76 = bits(&t62);
					if t76.count_ones() <= 2 {
						let t77 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
						let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t68);
						let mut t79 = [0u32; 32];
						let mut t80 = t76;
						while t80 != 0 {
							let j = t80.trailing_zeros() as usize;
							t80 &= t80 - 1;
							let t81 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t77[16 + j] as u64) << 32 | t77[j] as u64, (t78[16 + j] as u64) << 32 | t78[j] as u64);
							let t82: u64 = t81;
							t79[j] = t82 as u32;
							t79[16 + j] = (t82 >> 32) as u32;
						}
						t75 = core::mem::transmute::<[u32; 32], R<2>>(t79);
					} else {
						let t83 = splat64(0u64);
						t75 = i9746db4fcee249a6(l, lid0, t62, t83, 0u32, x12, t68);
					}
					x12 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t75[r], x12[r])));
					let t84: R<1> = R([vandq_u32(t62[0], live[0])]);
					let t85 = x13;
					x13 = x13.wrapping_add(1u32);
				}
				let t86: R<2>;
				let t87 = bits(&t61);
				if t87.count_ones() <= 2 {
					let t88 = core::mem::transmute::<R<2>, [u32; 32]>(x12);
					let mut t89 = [0u32; 32];
					let mut t90 = t87;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t88[16 + j] as u64) << 32 | t88[j] as u64, 24301u64);
						let t92: u64 = t91;
						t89[j] = t92 as u32;
						t89[16 + j] = (t92 >> 32) as u32;
					}
					t86 = core::mem::transmute::<[u32; 32], R<2>>(t89);
				} else {
					let t93 = splat64(0u64);
					let t94 = splat64(24301u64);
					t86 = i9746db4fcee249a6(l, lid0, t61, t93, 0u32, x12, t94);
				}
				x11 = R(core::array::from_fn(|r| vbslq_u32(t61[0], t86[r], x11[r])));
			}
			let t95: R<1> = R([x8[0]]);
			let t96: R<2>;
			let t97 = bits(&t48);
			if t97.count_ones() <= 2 {
				let t98 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let mut t99 = [0u32; 32];
				let mut t100 = t97;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101 = i18bd3816eefd2f18(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t98[16 + j] as u64) << 32 | t98[j] as u64);
					let t102: u64 = t101;
					t99[j] = t102 as u32;
					t99[16 + j] = (t102 >> 32) as u32;
				}
				t96 = core::mem::transmute::<[u32; 32], R<2>>(t99);
			} else {
				t96 = i524dbc1ccc23b93c(l, lid0, t48, 0u64 as u64 as usize as *const u8, 0u32, x11);
			}
			let t103: R<1>;
			let t104 = bits(&t48);
			if t104.count_ones() <= 2 {
				let t105 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(t95);
				let t107 = core::mem::transmute::<R<2>, [u32; 32]>(t96);
				let mut t108 = [0u32; 16];
				let mut t109 = t104;
				while t109 != 0 {
					let j = t109.trailing_zeros() as usize;
					t109 &= t109 - 1;
					let t110 = i345e5da101564836(l, lid0, splat(u32::MAX), ((t105[16 + j] as u64) << 32 | t105[j] as u64) as usize as *const u8, t106[j], (t107[16 + j] as u64) << 32 | t107[j] as u64);
					t108[j] = t110;
				}
				t103 = core::mem::transmute::<[u32; 16], R<1>>(t108);
			} else {
				t103 = ia6a0434ca9039142(l, lid0, t48, x2, t95, t96);
			}
			let t111: R<1> = R([vceqq_u32(t103[0], t21[0])]);
			let t112: R<1> = R([vandq_u32(t48[0], t111[0])]);
			{
				let t113 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t112[0], t113[0], res[0])]);
				live = R([vbicq_u32(live[0], t112[0])]);
			}
		}
		let t114: R<1> = R([vandq_u32(t8[0], live[0])]);
		let t115 = x4;
		x4 = x4.wrapping_add(1u32);
		t8 = R([vandq_u32(t8[0], live[0])]);
	}
	if any(&live) {
		let t116 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t116[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_added`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2a885d1c1f1c9e6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i8ec19df3097561e0(l, lid0, live, a0, 65536u64);
	let t1 = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	let t2 = i1f49ad4760a86899(l, lid0, live, x2, t1);
	let t3 = ic48619a771d6bc6f(l, lid0, live, x1, t2);
	let t4 = i8ec19df3097561e0(l, lid0, live, a2, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t3, t4);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2f46adb4341d54c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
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
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i20f84c9e63179739(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = i9f1df5d194b99a0f(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if7768fbeb63abe7e(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id34d0f5b86bfe8ee(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ic34a0ae1053db426(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `fx_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id372fcee3b6545ed(l: &Launch, lid0: u32, k: R<1>, arg1: *const u8, x1: *const u8, x2: R<2>, x3: u32, x4: u32, x5: u32) -> [[u8; 48]; 16] {
	let mut x6_0: *const u8 = core::ptr::null();
	let mut x6_8: *const u8 = core::ptr::null();
	let mut x6_24: u32 = 0;
	let mut x6_28: u32 = 0;
	let mut x6_32: u32 = 0;
	let mut x6_36: u32 = 0;
	let mut x6_40: u32 = 0;
	let mut x6_44: u32 = 0;
	let mut x6_16 = Z2;
	let mut live = k;
	let mut res: [[u8; 48]; 16] = [[0u8; 48]; 16];
	if !any(&live) { return res; }
	x6_0 = arg1;
	x6_8 = x1;
	x6_16 = x2;
	let t0 = addrs_w(x6_16, live);
	x6_24 = x3;
	x6_28 = x4;
	x6_32 = (x1.wrapping_add(352usize) as *const u32).read_unaligned();
	x6_36 = (x1.wrapping_add(364usize) as *const u32).read_unaligned();
	x6_40 = (x1.wrapping_add(368usize) as *const u32).read_unaligned();
	x6_44 = x5;
	let mut t1 = [[0u8; 48]; 16];
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(x6_16);
	for j in 0..16 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x6_0); (t1[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(x6_8); (t1[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); (t1[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x6_24); (t1[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x6_28); (t1[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x6_32); (t1[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x6_36); (t1[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x6_40); (t1[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x6_44); }
	for j in 0..16 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
	return res;
}

/// `clif_f16_slot`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3957cb2441e3f89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i05d971dbe78ad06f(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `wv_settled`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3a2ffa85827d6bc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<1> {
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t4 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = splat64(x0 as usize as u64);
	x5 = i5fc9e3d704c246fd(l, lid0, live, t7, t0, 4u32);
	let t8: R<1>;
	if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
		let t9 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
		t8 = R(core::array::from_fn(|r| vld1q_u32((t9 as *const u32).add(16 * r))));
	} else {
		let mut t10 = Z1;
		if ((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t11 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			let t12 = (8u32.wrapping_mul(4u32) as usize) * 1;
			t10 = ldj_u32(|j| t11.add(j * t12) as *const u8);
		} else {
			let t13: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
			let t14 = ix_on(live, t13);
			t10 = ld_u32(x1 as *const u8, t14, 1);
		}
		t8 = t10;
	}
	x6 = t8;
	let t15 = splat(4294967295u32);
	let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
	let t17: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32(-3))]);
	let t18 = splat(x3);
	let t19: R<1> = R([vcneq_u32(t17[0], t18[0])]);
	let t20: R<1> = R([vorrq_u32(t16[0], t19[0])]);
	let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
	{
		res = R([vbslq_u32(t21[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t21[0])]);
	}
	if any(&live) {
		let t22: R<1>;
		if ((x4) == (4u32)) {
			let t23 = splat(5u32);
			let t24: R<1> = R([vceqq_u32(x6[0], t23[0])]);
			let t25 = splat(6u32);
			let t26: R<1> = R([vceqq_u32(x6[0], t25[0])]);
			let t27: R<1> = R([vorrq_u32(t24[0], t26[0])]);
			let t28 = splat(7u32);
			let t29: R<1> = R([vceqq_u32(x6[0], t28[0])]);
			let t30: R<1> = R([vorrq_u32(t27[0], t29[0])]);
			t22 = R([vshrq_n_u32::<31>(t30[0])]);
		} else {
			let t31 = Z1;
			let t32: R<1> = R([vceqq_u32(x6[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(vdupq_n_u32(if x4 == 3u32 { u32::MAX } else { 0 }), t32[0])]);
			let t34: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t35 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t34 = R(core::array::from_fn(|r| vld1q_u32((t35 as *const u32).add(16 * r))));
			} else {
				let mut t36 = Z1;
				if ((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t37 = (x1 as *const u8).add((x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t38 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t36 = ldj_u32(|j| t37.add(j * t38) as *const u8);
				} else {
					let t39: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t40 = ix_on(live, t39);
					t36 = ld_u32(x1 as *const u8, t40, 1);
				}
				t34 = t36;
			}
			let t41: R<1> = R([vceqq_u32(t34[0], t31[0])]);
			let t42: R<1> = R([vandq_u32(t33[0], t41[0])]);
			t22 = R([vshrq_n_u32::<31>(t42[0])]);
		}
		x7 = R([vtstq_u32(t22[0], t22[0])]);
		let mut t43 = Z1;
		let t44: R<1> = R([vandq_u32(live[0], x7[0])]);
		let t45: R<1> = R([vbicq_u32(live[0], x7[0])]);
		{
			let t46: R<1> = R([vandq_u32(x5[0], vdupq_n_u32(7u32))]);
			t43 = R([vbslq_u32(t44[0], t46[0], t43[0])]);
		}
		{
			t43 = R([vbslq_u32(t45[0], t15[0], t43[0])]);
		}
		res = R([vbslq_u32(live[0], t43[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `enc_join`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3ec1919cf2b71a3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) {
    let a0: *const u8 = (x0.wrapping_add(80usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 88];
	let mut x3: *const u8 = core::ptr::null();
	let mut x5: bool = false;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: i64 = 0;
	let mut x10: i64 = 0;
	let mut x13: u32 = 0;
	let mut x11_0: u64 = 0;
	let mut x12_0: u64 = 0;
	let mut x11_8: i64 = 0;
	let mut x12_8: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = a0;
	((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(9223372036854775807i64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned((-9223372036854775807i64).wrapping_sub(1i64));
	((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	let t0 = i657546445d0f8f16(l, lid0, live);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
	let t1 = i80c55c8148687ae7(l, lid0, live);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
	((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(0u64);
	((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(a1);
	x5 = 0i32 != 0;
	x6 = 0u32;
	loop {
		if !(x6.wrapping_mul(128u32) < a1) { break; }
		x7 = a2.wrapping_add(x6.wrapping_mul(a3));
		x8 = if2bb1c37882e3a77(l, lid0, live, 128u32, a1.wrapping_sub(x6.wrapping_mul(128u32)));
		x9 = (x3.wrapping_add((x7 as u64) as usize) as *const i64).read_unaligned();
		x10 = (x3.wrapping_add((x7.wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
		x11_0 = (x3.wrapping_add((x7.wrapping_add(16u32) as u64) as usize) as *const u64).read_unaligned();
		x11_8 = (x3.wrapping_add((x7.wrapping_add(24u32) as u64) as usize) as *const i64).read_unaligned();
		x12_0 = (x3.wrapping_add((x7.wrapping_add(32u32) as u64) as usize) as *const u64).read_unaligned();
		x12_8 = (x3.wrapping_add((x7.wrapping_add(40u32) as u64) as usize) as *const i64).read_unaligned();
		x13 = (x3.wrapping_add((x7.wrapping_add(56u32) as u64) as usize) as *const u32).read_unaligned();
		(x3.wrapping_add((x7.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
		(x3.wrapping_add((x7.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
		let t2: i64;
		if ((x9) < (((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned())) {
			t2 = x9;
		} else {
			t2 = ((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(t2);
		let t3: i64;
		if ((x10) > (((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned())) {
			t3 = x10;
		} else {
			t3 = ((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(t3);
		let t4: i64;
		if ((x9) > (((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned())) {
			t4 = x9;
		} else {
			t4 = ((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned();
		}
		((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(t4);
		let mut t5 = [0u8; 16];
		(t5.as_mut_ptr().add(0) as *mut u64).write_unaligned(x11_0);
		(t5.as_mut_ptr().add(8) as *mut i64).write_unaligned(x11_8);
		let t6 = i6da425032787ca5d(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(40usize), t5.as_ptr());
		if any(&live) { core::ptr::copy(t6.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 16); }
		let mut t7 = [0u8; 16];
		(t7.as_mut_ptr().add(0) as *mut u64).write_unaligned(x12_0);
		(t7.as_mut_ptr().add(8) as *mut i64).write_unaligned(x12_8);
		let t8 = i5ca1addfe31db917(l, lid0, live, (x4.as_mut_ptr() as *const u8).wrapping_add(56usize), t7.as_ptr());
		if any(&live) { core::ptr::copy(t8.as_ptr(), (x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u8, 16); }
		((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned().wrapping_add(x13 & 65535u32));
		let t9 = i8e8c8f05a0dfba13(l, lid0, live, (x10 as u64).wrapping_sub(x9 as u64));
		((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned().wrapping_add((x8 as u64).wrapping_mul(t9 as u64)));
		let mut t10: bool = x5;
		if !t10 {
			t10 = x13.wrapping_shr(16u32 as u32) != 0u32;
		}
		x5 = t10;
		let t11 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t12: i64;
	if ((a1) == (0u32)) {
		t12 = 0i64;
	} else {
		t12 = i1cea8727203d8313(l, lid0, live, x0, x1, 0u32);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(t12);
	let t13: i64;
	if ((a1) == (0u32)) {
		t13 = 0i64;
	} else {
		let t14 = i1cea8727203d8313(l, lid0, live, x0, x1, a1.wrapping_sub(1u32));
		t13 = i477b64830f37bf10(l, lid0, live, ((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned(), t14, a1);
	}
	((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(t13);
	(x3.wrapping_add((x2 as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(8u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(16u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(32u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(40u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(48u32) as u64) as usize) as *mut u64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(56u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(60u32) as u64) as usize) as *mut u32).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(84usize) as *const u32).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(64u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(16usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(72u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(24usize) as *const i64).read_unaligned());
	(x3.wrapping_add((x2.wrapping_add(80u32) as u64) as usize) as *mut i64).write_unaligned(((x4.as_mut_ptr() as *const u8).wrapping_add(32usize) as *const i64).read_unaligned());
	let t15: u32;
	if x5 {
		t15 = 1u32;
	} else {
		t15 = 0u32;
	}
	(x3.wrapping_add((x2.wrapping_add(88u32) as u64) as usize) as *mut u32).write_unaligned(t15);
}

/// `text_utf8`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3f687ad0e2f3038(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if ((x0) < (128u32)) {
		(x1 as *mut u32).write_unaligned(x0);
		res = 1u32;
		return res;
	}
	if ((x0) < (2048u32)) {
		(x1 as *mut u32).write_unaligned((192u32 | x0.wrapping_shr(6u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(8u32 as u32));
		res = 2u32;
		return res;
	}
	if ((x0) < (65536u32)) {
		(x1 as *mut u32).write_unaligned(((224u32 | x0.wrapping_shr(12u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(16u32 as u32));
		res = 3u32;
		return res;
	}
	(x1 as *mut u32).write_unaligned((((240u32 | x0.wrapping_shr(18u32 as u32)) | (128u32 | (x0.wrapping_shr(12u32 as u32) & 63u32)).wrapping_shl(8u32 as u32)) | (128u32 | (x0.wrapping_shr(6u32 as u32) & 63u32)).wrapping_shl(16u32 as u32)) | (128u32 | (x0 & 63u32)).wrapping_shl(24u32 as u32));
	res = 4u32;
	return res;
}

/// `probe_open_below`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id43da30d48e9b04f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z1; 15];
	let [mut x13, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = x0 + splat64(136u64);
		x2 = lda_u32(t6, live);
		let t7 = Z1;
		x3 = t7;
		let mut t8 = live;
		loop {
			let t9: R<1> = R([vcltq_u32(x3[0], x2[0])]);
			let t10 = iota(x1i);
			let t11 = ix_on(t8, t10);
			let t12 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t11, 80);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(t9[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t8[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = ix_on(t15, t10);
				let t18 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([x3[0]]);
				let t20 = t18 + cat_w(t19, Z1);
				let t21 = lda_u8(t20, t15);
				let t22: R<1>;
				let t23 = bits(&t15);
				if t23.count_ones() <= 2 {
					let t24 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
					let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut t26 = [0u32; 16];
					let mut t27 = t23;
					while t27 != 0 {
						let j = t27.trailing_zeros() as usize;
						t27 &= t27 - 1;
						let t28 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j]);
						t26[j] = t28;
					}
					t22 = core::mem::transmute::<[u32; 16], R<1>>(t26);
				} else {
					t22 = i046cb95311d890c8(l, lid0, t15, x0, x3);
				}
				let t29: R<1> = R([vceqq_u32(t21[0], t22[0])]);
				t16 = R([vbslq_u32(t15[0], t29[0], t16[0])]);
			}
			t8 = R([vandq_u32(t8[0], t16[0])]);
			if !any(&t8) { break; }
			let t30 = x3;
			x3 = R([vsubq_u32(x3[0], t8[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t32 = iota(x1i);
		let t33 = ix_on(live, t32);
		let t34 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t33, 80);
		let t35: R<1> = R([vcltq_u32(x2[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(t31[0], t35[0])]);
		let t37 = ix_on(live, t32);
		let t38 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t37, 80);
		let t39: R<1> = R([x2[0]]);
		let t40 = t38 + cat_w(t39, Z1);
		let t41 = lda_u8(t40, live);
		let t42 = x0 + splat64(184u64);
		let t43 = lda_u32(t42, live);
		let t44: R<1> = R([vceqq_u32(t41[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(t36[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		if any(&t46) {
			let t47 = ix_on(t46, t32);
			x4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t47, 80);
			let t48 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t48, 80);
			let mut t49 = t46;
			loop {
				let t50: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t49 = R([vandq_u32(t49[0], t50[0])]);
				if !any(&t49) { break; }
				let t51: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x6 = R([vshlq_u32(t51[0], vdupq_n_s32(-1))]);
				let t52 = i20874525e34f04d3(l, lid0, t49, x0, x1b, x1i, x6, x2);
				let t53 = splat(0i32 as u32);
				let t54: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t52[0]), vreinterpretq_s32_u32(t53[0]))]);
				let t55: R<1> = R([vandq_u32(t49[0], t54[0])]);
				{
					let t56 = splat(1u32);
					let t57: R<1> = R([vaddq_u32(x6[0], t56[0])]);
					x4 = R([vbslq_u32(t55[0], t57[0], x4[0])]);
				}
				let t58: R<1> = R([vbicq_u32(t49[0], t54[0])]);
				{
					x5 = R([vbslq_u32(t58[0], x6[0], x5[0])]);
				}
			}
			x7 = x4;
			let t59 = ix_on(t46, t32);
			x5 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t59, 80);
			let mut t60 = t46;
			loop {
				let t61: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t60 = R([vandq_u32(t60[0], t61[0])]);
				if !any(&t60) { break; }
				let t62: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x8 = R([vshlq_u32(t62[0], vdupq_n_s32(-1))]);
				let t63 = i20874525e34f04d3(l, lid0, t60, x0, x1b, x1i, x8, x2);
				let t64 = splat(0i32 as u32);
				let t65: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t63[0]), vreinterpretq_s32_u32(t64[0]))]);
				let t66: R<1> = R([vandq_u32(t60[0], t65[0])]);
				{
					let t67 = splat(1u32);
					let t68: R<1> = R([vaddq_u32(x8[0], t67[0])]);
					x4 = R([vbslq_u32(t66[0], t68[0], x4[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t60[0], t65[0])]);
				{
					x5 = R([vbslq_u32(t69[0], x8[0], x5[0])]);
				}
			}
			x9 = x4;
			x4 = x7;
			x5 = x9;
			let mut t70 = t46;
			loop {
				let t71: R<1> = R([vcltq_u32(x4[0], x5[0])]);
				t70 = R([vandq_u32(t70[0], t71[0])]);
				if !any(&t70) { break; }
				let t72: R<1> = R([vaddq_u32(x4[0], x5[0])]);
				x10 = R([vshlq_u32(t72[0], vdupq_n_s32(-1))]);
				let t73 = x0 + splat64(184u64);
				let t74 = lda_u32(t73, t70);
				let t75 = i034dcc8d62770ea2(l, lid0, t70, x1b, x1i, x10, t74);
				let t76 = x0 + splat64(192u64);
				let t77 = lda_u64(t76, t70);
				let t78 = lt64s(t75, t77);
				let t79: R<1> = R([vandq_u32(t70[0], t78[0])]);
				{
					let t80 = splat(1u32);
					let t81: R<1> = R([vaddq_u32(x10[0], t80[0])]);
					x4 = R([vbslq_u32(t79[0], t81[0], x4[0])]);
				}
				let t82: R<1> = R([vbicq_u32(t70[0], t78[0])]);
				{
					x5 = R([vbslq_u32(t82[0], x10[0], x5[0])]);
				}
			}
			let t83 = x0 + splat64(152u64);
			sta_u32(t83, t46, t7);
			let t84 = x0 + splat64(168u64);
			sta_u32(t84, t46, x2);
			let t85 = x0 + splat64(160u64);
			sta_u32(t85, t46, x7);
			let t86 = x0 + splat64(164u64);
			sta_u32(t86, t46, x4);
			let t87 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t46[0], t87[0], res[0])]);
			live = R([vbicq_u32(live[0], t46[0])]);
		}
		if any(&live) {
			x11 = 0u32;
			let t88: R<1>;
			let t89 = bits(&live);
			if t89.count_ones() <= 2 {
				let mut t90 = [0u32; 16];
				let mut t91 = t89;
				while t91 != 0 {
					let j = t91.trailing_zeros() as usize;
					t91 &= t91 - 1;
					let t92 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t90[j] = t92;
				}
				t88 = core::mem::transmute::<[u32; 16], R<1>>(t90);
			} else {
				t88 = i1d154bedb7f4de09(l, lid0, live, x1b, x1i);
			}
			x12 = t88;
			let mut t93 = live;
			loop {
				let t94 = splat(x11);
				let t95: R<1> = R([vcltq_u32(t94[0], x12[0])]);
				t93 = R([vandq_u32(t93[0], t95[0])]);
				if !any(&t93) { break; }
				let mut t96 = Z1;
				let t97: R<2>;
				let t98 = bits(&t93);
				if t98.count_ones() <= 2 {
					let mut t99 = [0u32; 32];
					let mut t100 = t98;
					while t100 != 0 {
						let j = t100.trailing_zeros() as usize;
						t100 &= t100 - 1;
						let t101 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x11);
						let t102: u64 = t101 as usize as u64;
						t99[j] = t102 as u32;
						t99[16 + j] = (t102 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 32], R<2>>(t99);
				} else {
					t97 = i8c672693af5a6bcf(l, lid0, t93, x1b, x1i, x11);
				}
				x13 = t97;
				let t103 = addrs_w(x13, t93);
				let t104 = x13 + splat64(4u64);
				let t105: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(4u64 as u64 as usize));
				let t106 = ldj_u32(|j| (t105[j] as *const u8) as *const u8);
				let t107 = splat(2u32);
				let t108: R<1> = R([vceqq_u32(t106[0], t107[0])]);
				let t109 = x13 + splat64(0u64);
				let t110: [usize; 16] = core::array::from_fn(|j| t103[j].wrapping_add(0u64 as u64 as usize));
				let t111 = ldj_u32(|j| (t110[j] as *const u8) as *const u8);
				let t112: R<1> = R([vcgtq_u32(t111[0], x2[0])]);
				let t113: R<1> = R([vandq_u32(t108[0], t112[0])]);
				let t114: R<1> = R([vandq_u32(t93[0], t113[0])]);
				let mut t115: R<1> = t113;
				if any(&t114) {
					let t116: R<1>;
					let t117 = bits(&t114);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let t119 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
						let mut t120 = [0u32; 16];
						let mut t121 = t117;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t118[16 + j] as u64) << 32 | t118[j] as u64) as usize as *const u8, t119[j]);
							t120[j] = t122;
						}
						t116 = core::mem::transmute::<[u32; 16], R<1>>(t120);
					} else {
						t116 = i71630803d8011a34(l, lid0, t114, x13, x2);
					}
					let t123 = x0 + splat64(184u64);
					let t124 = lda_u32(t123, t114);
					let t125: R<1> = R([vceqq_u32(t116[0], t124[0])]);
					t115 = R([vbslq_u32(t114[0], t125[0], t115[0])]);
				}
				x14 = t115;
				x15 = 0u32;
				let mut t126 = t93;
				loop {
					let t127 = splat(x15);
					let t128: R<1> = R([vcltq_u32(t127[0], x2[0])]);
					let t129: R<1> = R([vandq_u32(t128[0], x14[0])]);
					t126 = R([vandq_u32(t126[0], t129[0])]);
					if !any(&t126) { break; }
					let t130: R<1>;
					let t131 = bits(&t126);
					if t131.count_ones() <= 2 {
						let t132 = core::mem::transmute::<R<2>, [u32; 32]>(x13);
						let mut t133 = [0u32; 16];
						let mut t134 = t131;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t132[16 + j] as u64) << 32 | t132[j] as u64) as usize as *const u8, x15);
							t133[j] = t135;
						}
						t130 = core::mem::transmute::<[u32; 16], R<1>>(t133);
					} else {
						let t136 = splat(x15);
						t130 = i71630803d8011a34(l, lid0, t126, x13, t136);
					}
					let t137: R<1>;
					let t138 = bits(&t126);
					if t138.count_ones() <= 2 {
						let t139 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
						let mut t140 = [0u32; 16];
						let mut t141 = t138;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t139[16 + j] as u64) << 32 | t139[j] as u64) as usize as *const u8, x15);
							t140[j] = t142;
						}
						t137 = core::mem::transmute::<[u32; 16], R<1>>(t140);
					} else {
						let t143 = splat(x15);
						t137 = i046cb95311d890c8(l, lid0, t126, x0, t143);
					}
					let t144: R<1> = R([vceqq_u32(t130[0], t137[0])]);
					x14 = R([vbslq_u32(t126[0], t144[0], x14[0])]);
					let t145: R<1> = R([vandq_u32(t126[0], live[0])]);
					let t146 = x15;
					x15 = x15.wrapping_add(1u32);
				}
				let t147: R<1> = R([vmvnq_u32(x14[0])]);
				let t148: R<1> = R([vandq_u32(t93[0], t147[0])]);
				if any(&t148) {
					t96 = R([vorrq_u32(t96[0], t148[0])]);
				}
				let t149: R<1> = R([vbicq_u32(vandq_u32(t93[0], live[0]), t96[0])]);
				if any(&t149) {
					let t150 = x0 + splat64(152u64);
					let t151 = splat(4u32);
					sta_u32(t150, t149, t151);
					let t152: R<1> = R([vcneq_u32(x2[0], t7[0])]);
					let t153: R<1> = R([vandq_u32(t149[0], t152[0])]);
					{
						icd2ffb5d024fa7d7(l, lid0, t153, x0, x13);
					}
					let t154: R<1> = R([vbicq_u32(t149[0], t152[0])]);
					if any(&t154) {
						let t155 = ix_on(t154, t32);
						x16 = ld_u64(x1b as *const u8, t155, 80);
						let t156 = addrs_w(x16, t154);
						let t157 = x13 - x16;
						let t158: u64 = 1i64 as u64;
						let t159 = splat(t158 as u32);
						let t160 = splat((t158 >> 32) as u32);
						let (mut t161xl, mut t161xh, mut t161yl, mut t161yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t161xl.as_mut_ptr().add(0), t157[0]); vst1q_u32(t161xh.as_mut_ptr().add(0), t157[1]); vst1q_u32(t161yl.as_mut_ptr().add(0), t159[0]); vst1q_u32(t161yh.as_mut_ptr().add(0), t160[0]);
						for j in 0..16 { let q = (((t161xh[j] as u64) << 32 | t161xl[j] as u64) as i64).checked_div(((t161yh[j] as u64) << 32 | t161yl[j] as u64) as i64).unwrap_or(0) as u64; t161xl[j] = q as u32; t161xh[j] = (q >> 32) as u32; }
						let t162: R<1> = R([vld1q_u32(t161xl.as_ptr().add(0))]);
						let t163: R<1> = R([vld1q_u32(t161xh.as_ptr().add(0))]);
						let t164 = cat_w(t162, t163);
						x17 = R([t164[0]]);
						let t165 = splat(40u32);
						let t166: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t167: R<1>;
						let t168 = bits(&t154);
						if t168.count_ones() <= 2 {
							let t169 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t170 = core::mem::transmute::<R<1>, [u32; 16]>(t166);
							let mut t171 = [0u32; 16];
							let mut t172 = t168;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t169[16 + j] as u64) << 32 | t169[j] as u64) as usize as *const u8, t170[j], 4u32);
								t171[j] = t173;
							}
							t167 = core::mem::transmute::<[u32; 16], R<1>>(t171);
						} else {
							t167 = i9b1c3f4b861184ea(l, lid0, t154, x16, t166, 4u32);
						}
						let t174 = x0 + splat64(172u64);
						sta_u32(t174, t154, t167);
						let t175 = x0 + splat64(160u64);
						sta_u32(t175, t154, t7);
						let t176: R<1> = R([vaddq_u32(x17[0], t165[0])]);
						let t177: R<1>;
						let t178 = bits(&t154);
						if t178.count_ones() <= 2 {
							let t179 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
							let t180 = core::mem::transmute::<R<1>, [u32; 16]>(t176);
							let mut t181 = [0u32; 16];
							let mut t182 = t178;
							while t182 != 0 {
								let j = t182.trailing_zeros() as usize;
								t182 &= t182 - 1;
								let t183 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), ((t179[16 + j] as u64) << 32 | t179[j] as u64) as usize as *const u8, t180[j]);
								t181[j] = t183;
							}
							t177 = core::mem::transmute::<[u32; 16], R<1>>(t181);
						} else {
							t177 = ia794f45399d118eb(l, lid0, t154, x16, t176);
						}
						let t184 = x0 + splat64(164u64);
						sta_u32(t184, t154, t177);
					}
					let t185 = x0 + splat64(160u64);
					x18 = lda_u32(t185, t149);
					let t186 = x0 + splat64(164u64);
					x19 = lda_u32(t186, t149);
					let mut t187 = t149;
					loop {
						let t188: R<1> = R([vcltq_u32(x18[0], x19[0])]);
						t187 = R([vandq_u32(t187[0], t188[0])]);
						if !any(&t187) { break; }
						let t189: R<1> = R([vaddq_u32(x18[0], x19[0])]);
						x20 = R([vshlq_u32(t189[0], vdupq_n_s32(-1))]);
						let t190: R<1>;
						let t191 = bits(&t187);
						if t191.count_ones() <= 2 {
							let t192 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t194 = [0u32; 16];
							let mut t195 = t191;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), ((t192[16 + j] as u64) << 32 | t192[j] as u64) as usize as *const u8, t193[j]);
								t194[j] = t196;
							}
							t190 = core::mem::transmute::<[u32; 16], R<1>>(t194);
						} else {
							t190 = i6f93f05bd9060bb2(l, lid0, t187, x0, x20);
						}
						let t197 = x0 + splat64(184u64);
						let t198 = lda_u32(t197, t187);
						let t199 = i034dcc8d62770ea2(l, lid0, t187, x1b, x1i, t190, t198);
						let t200 = x0 + splat64(192u64);
						let t201 = lda_u64(t200, t187);
						let t202 = lt64s(t199, t201);
						let t203: R<1> = R([vandq_u32(t187[0], t202[0])]);
						{
							let t204 = splat(1u32);
							let t205: R<1> = R([vaddq_u32(x20[0], t204[0])]);
							x18 = R([vbslq_u32(t203[0], t205[0], x18[0])]);
						}
						let t206: R<1> = R([vbicq_u32(t187[0], t202[0])]);
						{
							x19 = R([vbslq_u32(t206[0], x20[0], x19[0])]);
						}
					}
					let t207 = x0 + splat64(164u64);
					sta_u32(t207, t149, x18);
					let t208 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t149[0], t208[0], res[0])]);
					live = R([vbicq_u32(live[0], t149[0])]);
				}
				let t209: R<1> = R([vandq_u32(t93[0], live[0])]);
				let t210 = x11;
				x11 = x11.wrapping_add(1u32);
				t93 = R([vandq_u32(t93[0], live[0])]);
			}
			if any(&live) {
				let t211 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t211[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `po_rel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id446f5aa694702f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 64);
	let t5 = i1f6f9faa6080ea1b(l, lid0, live, x0, t2, t4, x2);
	let t6 = splat64(a0 as usize as u64);
	let t7 = splat(a1);
	let t8 = splat(5u32);
	res = i35c2d45e0abb7129(l, lid0, live, t6, t7, t5, t8);
	return res;
}

/// `text_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4650edfb250ca89(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z1;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = ic32972c4114a8f9b(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5: R<1> = R([vcneq_u32(t4[0], t2[0])]);
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vcneq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t5[0], t7[0])]);
		t3 = R([vandq_u32(t3[0], t8[0])]);
		if !any(&t3) { break; }
		let t9: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t3[0], t9[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id46bae68a696b38f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (4u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (7u32)) {
			t1 = 1u32;
		} else {
			let t2: u32;
			if ((x0) == (8u32)) {
				t2 = 6u32;
			} else {
				t2 = x0;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `enc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id47e4bae4f3c2c62(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3b: *const u8, x3i: u32) -> [[u8; 192]; 16] {
	let mut x4 = [[0u8; 192]; 16];
	let mut live = k;
	let mut res: [[u8; 192]; 16] = [[0u8; 192]; 16];
	if !any(&live) { return res; }
	let t0 = ie3ca8e513f38f25e(l, lid0, live, x0b, x0i, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 80); } }
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t2[j] != 0 { core::ptr::copy((x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(104)), ((x4.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *mut u8, 104); } }
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 64);
	let t6 = iota(x3i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x3b.wrapping_add(24u64 as usize) as *const u8, t7, 104);
	let t9 = ix_on(live, t6);
	let t10 = ld_u32(x3b.wrapping_add(28u64 as usize) as *const u8, t9, 104);
	let t11 = i869658fcd4733343(l, lid0, live, t5, 32u32, t8, t10);
	let t12 = iota(0u32);
	let t13 = words1(t12);
	stj_u32(live, t11, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t13[j] as usize * 192));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(192)) as *const [u8; 192]).read_unaligned(); } }
	return res;
}

/// `rl_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id498eff907f92423(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(4294967295u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t4 = live;
		loop {
			let t5: R<1>;
			let t6 = bits(&t4);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = i7565f67111ae4a23(l, lid0, t4, x0);
			}
			let t11 = splat(x2);
			let t12: R<1> = R([vcltq_u32(t11[0], t5[0])]);
			t4 = R([vandq_u32(t4[0], t12[0])]);
			if !any(&t4) { break; }
			let t13: R<1>;
			let t14 = bits(&t4);
			if t14.count_ones() <= 2 {
				let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t16 = [0u32; 16];
				let mut t17 = t14;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8, x2, 0u32);
					t16[j] = t18;
				}
				t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
			} else {
				let t19 = splat(x2);
				t13 = i5fc9e3d704c246fd(l, lid0, t4, x0, t19, 0u32);
			}
			let t20: R<1> = R([vceqq_u32(t13[0], x1[0])]);
			let t21: R<1> = R([vandq_u32(t4[0], t20[0])]);
			{
				let t22 = splat(x2);
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vandq_u32(t4[0], live[0])]);
			let t24 = x2;
			x2 = x2.wrapping_add(1u32);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t25 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t25[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4b06221d51aeabb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_add(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f92de0a7d7b1fd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i0811a12302195364(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if83b8e17a12650f2(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `wv_held_in`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id511644f306e57bf(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x4[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		res = R([vbslq_u32(t2[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t3: R<1>;
		let t4 = bits(&live);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x1, t5[j]);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			t3 = ibd061457d81b382a(l, lid0, live, x1, x2);
		}
		let t9 = i05c227ecb452104f(l, lid0, live, arg0, x4, x1, t3, x3);
		let t10 = i7ecf56055cb2881c(l, lid0, live, t9.as_ptr() as *const u8, 0u32);
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id54911228c41f58f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i0ea53484ad1218db(l, lid0, t1, t2, t3);
	}
}

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id573b83278af7a5a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibdd5359f609cf162(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibdd5359f609cf162(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `layer_entries`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id58af15ebada9a13(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = 0u32;
	} else {
		t0 = (a1.wrapping_add(36usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id592e9fd1849dd25(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> [u8; 80] {
	let mut x3 = [0u8; 80];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	x2 = ic267aa2fe6fa075e(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i524ceb8a82eb5d04(l, lid0, live, x0);
	let t2 = core::mem::transmute::<R<2>, [u32; 32]>(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut *const u8).write_unaligned(((t2[16 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
	if any(&t5) {
		((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(1i32 != 0);
		let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t7 = bits(&live);
		if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t9 = bits(&live);
		if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); }
		let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x2);
		let t11 = bits(&live);
		if t11 != 0 { let j = 31 - t11.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t10[16 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8); }
		let t12 = i096028717b329210(l, lid0, live, x2);
		let t13 = bits(&live);
		if t13 != 0 {
		    let j = 31 - t13.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
		}
		let t14 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *const u32).read_unaligned());
		let t15 = i919ded468555fc39(l, lid0, live, x0, t14);
		let t16 = bits(&live);
		if t16 != 0 {
		    let j = 31 - t16.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t15)[j]);
		}
		let t17 = ifffd04008e69d207(l, lid0, live, x2);
		let t18 = splat(((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *const u32).read_unaligned());
		let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
		let t20 = bits(&live);
		if t20 != 0 {
		    let j = 31 - t20.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t19)[j]);
		}
		let t21 = x2 + splat64(344u64);
		let t22: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t23 = ldj_u32(|j| (t22[j] as *const u8) as *const u8);
		let t24 = bits(&live);
		if t24 != 0 {
		    let j = 31 - t24.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t23)[j]);
		}
		let t25 = x2 + splat64(348u64);
		let t26: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t27 = ldj_u32(|j| (t26[j] as *const u8) as *const u8);
		let t28 = bits(&live);
		if t28 != 0 {
		    let j = 31 - t28.leading_zeros() as usize;
		    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t27)[j]);
		}
		let t29 = x2 + splat64(344u64);
		let t30: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t31 = t29 + splat64(48u64);
		let t32: [usize; 16] = core::array::from_fn(|j| t30[j].wrapping_add(48u64 as u64 as usize));
		let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
		let t34 = bits(&live);
		if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t33[16 + j] as u64) << 32 | t33[j] as u64) as u64 as usize as *const u8); }
		((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
		((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(0u32);
		res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
		return res;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut bool).write_unaligned(0i32 != 0);
	let t35 = x2 + splat64(336u64);
	let t36: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38 = x2 + t37;
	let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t38);
	let t40 = bits(&live);
	if t40 != 0 { let j = 31 - t40.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t39[16 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8); }
	let t41 = x2 + splat64(344u64);
	let t42: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t43 = ldj_u64(|j| (t42[j] as *const u8) as *const u8);
	let t44 = x2 + t43;
	let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t44);
	let t46 = bits(&live);
	if t46 != 0 { let j = 31 - t46.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t45[16 + j] as u64) << 32 | t45[j] as u64) as u64 as usize as *const u8); }
	let t47 = x2 + splat64(352u64);
	let t48: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = core::mem::transmute::<R<2>, [u32; 32]>(t50);
	let t52 = bits(&live);
	if t52 != 0 { let j = 31 - t52.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t51[16 + j] as u64) << 32 | t51[j] as u64) as u64 as usize as *const u8); }
	let t53 = ie713fe6cb41d6eb5(l, lid0, live, ((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(t53);
	let t54 = x2 + splat64(444u64);
	let t55: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t56 = ldj_u32(|j| (t55[j] as *const u8) as *const u8);
	let t57 = bits(&live);
	if t57 != 0 {
	    let j = 31 - t57.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t56)[j]);
	}
	let mut t58 = splat(if ((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
	if (((((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *const u32).read_unaligned()) != (0u32))) {
		let t59 = x2 + splat64(392u64);
		let t60: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t61 = ldj_u64(|j| (t60[j] as *const u8) as *const u8);
		t58 = ne64(t61, splat64(0u64));
	}
	let mut t62 = Z2;
	let t63: R<1> = R([vandq_u32(live[0], t58[0])]);
	let t64: R<1> = R([vbicq_u32(live[0], t58[0])]);
	{
		let t65 = x2 + splat64(392u64);
		let t66: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t67 = ldj_u64(|j| (t66[j] as *const u8) as *const u8);
		let t68 = x2 + t67;
		t62 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t68[r], t62[r])));
	}
	{
		let t69 = splat64(0u64);
		t62 = R(core::array::from_fn(|r| vbslq_u32(t64[0], t69[r], t62[r])));
	}
	let t70 = core::mem::transmute::<R<2>, [u32; 32]>(t62);
	let t71 = bits(&live);
	if t71 != 0 { let j = 31 - t71.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(((t70[16 + j] as u64) << 32 | t70[j] as u64) as usize as *const u8); }
	let t72 = i26a900c89fcabc81(l, lid0, live, x2);
	let t73 = bits(&live);
	if t73 != 0 {
	    let j = 31 - t73.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t72)[j]);
	}
	let t74: u32;
	if (((((((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(4usize) as *const u32).read_unaligned()) & (64u32))) != (0u32)) {
		t74 = (((x3.as_mut_ptr() as *const u8) as *const *const u8).read_unaligned().wrapping_add(208usize) as *const u32).read_unaligned();
	} else {
		t74 = 4294967295u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(t74);
	let t75 = x2 + splat64(432u64);
	let t76: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t77 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
	let t78 = bits(&live);
	if t78 != 0 {
	    let j = 31 - t78.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t77)[j]);
	}
	let t79 = x2 + splat64(436u64);
	let t80: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
	let t82 = bits(&live);
	if t82 != 0 {
	    let j = 31 - t82.leading_zeros() as usize;
	    ((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t81)[j]);
	}
	let t83 = x2 + splat64(432u64);
	let t84: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t85 = t83 + splat64(48u64);
	let t86: [usize; 16] = core::array::from_fn(|j| t84[j].wrapping_add(48u64 as u64 as usize));
	let t87 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
	let t88 = bits(&live);
	if t88 != 0 { let j = 31 - t88.leading_zeros() as usize; ((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t87[16 + j] as u64) << 32 | t87[j] as u64) as u64 as usize as *const u8); }
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `choice_const`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5b56aa1e377c4f9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: i64) -> [u8; 64] {
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: i64 = 0;
	let mut x2_32: i64 = 0;
	let mut x2_40: i64 = 0;
	let mut x2_48: u64 = 0;
	let mut x2_56: u64 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	x2_0 = 0u32;
	x2_4 = 0u32;
	x2_8 = 0u32;
	x2_12 = 0u32;
	x2_16 = x0;
	x2_24 = x1;
	x2_32 = 0i64;
	x2_40 = 0i64;
	x2_48 = 1u64;
	x2_56 = 0u64;
	let mut t0 = [0u8; 64];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t0.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t0.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t0.as_mut_ptr().add(24) as *mut i64).write_unaligned(x2_24);
	(t0.as_mut_ptr().add(32) as *mut i64).write_unaligned(x2_32);
	(t0.as_mut_ptr().add(40) as *mut i64).write_unaligned(x2_40);
	(t0.as_mut_ptr().add(48) as *mut u64).write_unaligned(x2_48);
	(t0.as_mut_ptr().add(56) as *mut u64).write_unaligned(x2_56);
	res = (t0.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `clif_rel_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5c67ca45cac7360(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<1>, x3: R<1>, x4: u64) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x16: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z1; 27];
	let [mut x9, mut x13, mut x14, mut x25, mut x37, mut x38, mut x42, mut x43] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = 0u32;
	let t0 = Z1;
	x6 = t0;
	x7 = t0;
	x8 = 0u32;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	let t2 = x0 + splat64(x5.wrapping_add(144u32) as u64);
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R([vshrq_n_u32::<31>(t3[0])]);
	let t4 = splat(0i32 as u32);
	let t5: R<1> = R([vcneq_u32(x15[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		x16 = x5;
		x10 = splat(x16);
		let mut t7 = live;
		let mut t8 = Z1;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R([vandq_u32(vbicq_u32(t7[0], t8[0]), t9[0])]);
			if !any(&t7) { break; }
			let mut t10 = Z1;
			let t11 = splat(8u32);
			let t12: R<1> = R([vaddq_u32(x10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = x0 + cat_w(t13, Z1);
			x17 = lda_u32(t14, t7);
			let t15 = splat(144u32);
			let t16: R<1> = R([vaddq_u32(x10[0], t15[0])]);
			let t17: R<1> = R([t16[0]]);
			let t18 = x0 + cat_w(t17, Z1);
			x13 = lda_u64(t18, t7);
			let t19: R<1> = R([vcltq_u32(x6[0], x17[0])]);
			x18 = R([vshrq_n_u32::<31>(t19[0])]);
			let t20 = ne64(x13, splat64(0u64));
			x19 = R([vshrq_n_u32::<31>(t20[0])]);
			let t21: R<1> = R([vandq_u32(x18[0], x19[0])]);
			x20 = R([vandq_u32(t21[0], vdupq_n_u32(255))]);
			let t22: R<1> = R([vcneq_u32(x20[0], t4[0])]);
			let t23: R<1> = R([vandq_u32(t7[0], t22[0])]);
			if any(&t23) {
				let t24 = splat(4u32);
				let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
				let t26: R<1> = R([t25[0]]);
				let t27 = x0 + cat_w(t26, Z1);
				x21 = lda_u32(t27, t23);
				let t28 = splat(64u32);
				x22 = R([vandq_u32(x21[0], t28[0])]);
				let t29: R<1> = R([vcneq_u32(x22[0], t0[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t23[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t23[0], t29[0])]);
				{
					let t33 = splat(x8);
					t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
				}
				{
					t30 = R([vbslq_u32(t32[0], x10[0], t30[0])]);
				}
				x23 = t30;
				let t34: R<1> = R([x13[0]]);
				x24 = R([vaddq_u32(x23[0], t34[0])]);
				let t35 = splat(152u32);
				let t36: R<1> = R([vaddq_u32(x10[0], t35[0])]);
				let t37: R<1> = R([t36[0]]);
				let t38 = x0 + cat_w(t37, Z1);
				x25 = lda_u64(t38, t23);
				let t39 = splat(160u32);
				let t40: R<1> = R([vaddq_u32(x10[0], t39[0])]);
				let t41: R<1> = R([t40[0]]);
				let t42 = x0 + cat_w(t41, Z1);
				x26 = lda_u32(t42, t23);
				let t43 = ne64(x25, splat64(0u64));
				x27 = R([vshrq_n_u32::<31>(t43[0])]);
				let t44: R<1> = R([vcltq_u32(x6[0], x26[0])]);
				x28 = R([vshrq_n_u32::<31>(t44[0])]);
				let t45: R<1> = R([vandq_u32(x27[0], x28[0])]);
				x29 = R([vandq_u32(t45[0], vdupq_n_u32(255))]);
				let t46: R<1> = R([x25[0]]);
				x30 = R([vaddq_u32(x10[0], t46[0])]);
				let t47: R<1> = R([vcneq_u32(x29[0], t4[0])]);
				let mut t48 = Z1;
				let t49: R<1> = R([vandq_u32(t23[0], t47[0])]);
				let t50: R<1> = R([vbicq_u32(t23[0], t47[0])]);
				{
					t48 = R([vbslq_u32(t49[0], x30[0], t48[0])]);
				}
				{
					t48 = R([vbslq_u32(t50[0], x24[0], t48[0])]);
				}
				x31 = t48;
				x32 = x31;
				x10 = R([vbslq_u32(t23[0], x32[0], x10[0])]);
				t10 = R([vorrq_u32(t10[0], t23[0])]);
			}
			let t51: R<1> = R([vbicq_u32(t7[0], t22[0])]);
			if any(&t51) {
				x33 = x10;
				x34 = x17;
				x11 = R([vbslq_u32(t51[0], x33[0], x11[0])]);
				x12 = R([vbslq_u32(t51[0], x34[0], x12[0])]);
				t8 = R([vorrq_u32(t8[0], t51[0])]);
			}
		}
		x35 = R([vsubq_u32(x6[0], x12[0])]);
		let t52 = splat(40u32);
		x36 = R([vaddq_u32(x11[0], t52[0])]);
		x37 = if8d8ed746820873a(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		let t53 = x0 + splat64(x5.wrapping_add(8u32) as u64);
		x39 = lda_u32(t53, live);
		x40 = R([vsubq_u32(x6[0], x39[0])]);
		x41 = x5.wrapping_add(40u32);
		let t54 = splat(x41);
		x42 = if8d8ed746820873a(l, lid0, live, x0, t54, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `clif_t_ld`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5de6e8fea7fc899(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: u32) -> R<2> {
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x2[0]]);
	let t2 = cat_w(t0, Z1) + cat_w(t1, Z1);
	x4 = i18532676ed254490(l, lid0, live, x0, t2, x3);
	let t3: R<2>;
	if ((x3) >= (8u32)) {
		t3 = x4;
	} else {
		let t4 = iff8cac079a8055fb(l, lid0, live, 8u32.wrapping_mul(x3));
		t3 = x4 & splat64(t4);
	}
	res = t3;
	return res;
}

/// `clif_f16_column`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fca817e27ac488(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = ibec2856a1e328437(l, lid0, live, x0, x1, 40u32);
	let t1: R<1> = R([vmulq_u32(x3[0], t0[0])]);
	let t2 = ib498fee022009f6d(l, lid0, live, x0, x1, 0u32);
	x4 = R([vaddq_u32(t1[0], t2[0])]);
	if ((x2) == (0u32)) {
		res = x4;
		return res;
	}
	let t3 = ibec2856a1e328437(l, lid0, live, x0, x1, 4u32);
	let t4: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((10u32 & 31) as i32))]);
	let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
	let t6 = splat(1024u32);
	x5 = idac1e0f63776b4cc(l, lid0, live, t5, t6);
	let t7 = ib498fee022009f6d(l, lid0, live, x0, x1, x2);
	let t8: R<1> = R([vmulq_u32(x5[0], t7[0])]);
	res = R([vaddq_u32(x4[0], t8[0])]);
	return res;
}

/// `plan_order_patterns_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5fcf8ed9112f9b0(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `cache_index_one`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6889acb74cad66e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i80d297bd6c8e7a1c(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	loop {
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], x7[0])]);
		let t9 = splat(x3);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = R([vandq_u32(t17[0], t18[0])]);
	}
	let t19 = splat(4u32);
	let t20: R<1> = R([vmulq_u32(t19[0], x7[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(t21[0], t20[0])]);
	let t23 = splat(x1);
	let t24 = words1(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `sk_group_add_own_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68efc90281138bb(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut live = k;
	x5 = x3;
	loop {
		if !(x5 < x4) { break; }
		let t0 = iff1080a8c3cf3c10(l, lid0, live, x1, x5, x2);
		i101fc97853361543(l, lid0, live, x0, t0, 1u64);
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id697704cb70d890c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i571888d7679090a2(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `sk_ranks_made`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69a61805849c379(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) {
	let mut x1: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x1 = 0u32;
	loop {
		if !(x1 < 256u32) { break; }
		let t0 = i2f6b5b8a9d68cfaf(l, lid0, live, x0, x1);
		(x0.wrapping_add(80usize).wrapping_add((x1 as u64) as usize) as *mut u8).write_unaligned(t0);
		let t1 = x1;
		x1 = x1.wrapping_add(1u32);
	}
	(x0.wrapping_add(8usize) as *mut u64).write_unaligned(3u64);
	(x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64);
}

/// `kill_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c3322b79c14b0c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat(4u32);
	let t6: R<1> = R([vmulq_u32(t5[0], x1[0])]);
	let t7: R<1> = R([vaddq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = t2 + cat_w(t8, Z1);
	x3 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 16);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 16);
	let t14: R<1> = R([vmulq_u32(t5[0], x2[0])]);
	let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
	let t16: R<1> = R([t15[0]]);
	let t17 = t11 + cat_w(t16, Z1);
	x4 = lda_u32(t17, live);
	let t18: R<1> = R([vcneq_u32(x3[0], x4[0])]);
	let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
	{
		let t20: R<1> = R([vcltq_u32(x3[0], x4[0])]);
		res = R([vbslq_u32(t19[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], t19[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b as *const u8, t21, 16);
		let t23 = ix_on(live, t0);
		let t24 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t23, 16);
		let t25: R<1> = R([vmulq_u32(t5[0], x1[0])]);
		let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([t26[0]]);
		let t28 = t22 + cat_w(t27, Z1);
		x5 = lda_u32(t28, live);
		let t29 = ix_on(live, t0);
		let t30 = ld_u64(x0b as *const u8, t29, 16);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t31, 16);
		let t33: R<1> = R([vmulq_u32(t5[0], x2[0])]);
		let t34: R<1> = R([vaddq_u32(t32[0], t33[0])]);
		let t35: R<1> = R([t34[0]]);
		let t36 = t30 + cat_w(t35, Z1);
		x6 = lda_u32(t36, live);
		let t37: R<1> = R([vcneq_u32(x5[0], x6[0])]);
		let t38: R<1> = R([vandq_u32(live[0], t37[0])]);
		{
			let t39: R<1> = R([vcltq_u32(x5[0], x6[0])]);
			res = R([vbslq_u32(t38[0], t39[0], res[0])]);
			live = R([vbicq_u32(live[0], t38[0])]);
		}
		if any(&live) {
			let t40: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			res = R([vbslq_u32(live[0], t40[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `house_places`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6cb6480bc2e3961(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg0: *const u8, x2: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x0.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = t0.wrapping_add((x2 as *const u64).read_unaligned() as usize);
	return res;
}

/// `fx_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6d9d7f177de3d35(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = splat(8u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = splat(4u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t2 + cat_w(t9, Z1);
	res = lda_u32(t10, live);
	return res;
}

/// `wave_seed_open_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6ed5cdb6623b172(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6f1e83777cd4bf5(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i6033fd1f2df56c71(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	x5 = i7ecf56055cb2881c(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i35c2d45e0abb7129(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i35c2d45e0abb7129(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = i7ecf56055cb2881c(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id715e510f5acaaa3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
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
	x7 = iec8b658c75863f83(l, lid0, live, t4, x6, t5);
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
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t15);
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
				let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t27 = [0u32; 16];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
			} else {
				t24 = ie87b9e27d1fb4d24(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
					let mut t35 = [0u32; 16];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 16], R<1>>(t35);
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
					let t46 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t47 = [0u32; 16];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 16], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t44);
					let mut t54 = [0u32; 16];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id498eff907f92423(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t64 = [0u32; 16];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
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
						let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t75 = [0u32; 16];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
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
							let t90 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
							let mut t91 = [0u32; 16];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 16], R<1>>(t91);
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
							let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let mut t99 = [0u32; 16];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 16], R<1>>(t99);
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
								let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
								let mut t110 = [0u32; 16];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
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

/// `enc_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7694b18c1ef7a03(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) -> [u8; 192] {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x3.wrapping_add(24usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x4 = [0u8; 192];
	let mut live = k;
	let mut res: [u8; 192] = [0u8; 192];
	if !any(&live) { return res; }
	let t0 = ide03f4a4ce2de1df(l, lid0, live, x0, x2);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 80); }
	if any(&live) { core::ptr::copy(x3, (x4.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u8, 104); }
	let t1 = ied48224a11c59d7f(l, lid0, live, a0, 32u32, a1, a2);
	((x4.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(t1);
	res = ((x4.as_mut_ptr() as *const u8) as *const [u8; 192]).read_unaligned();
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7cf5ced22079a49(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = id5c67ca45cac7360(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `ch_before`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7d7f69100d8cba3(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wave_gate_lowest_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7e016bdbfaafa44(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibb1353e84546f949(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibb1353e84546f949(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_sym_text`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ff4ee21ded30b0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(16u64);
	let t1 = lda_u64(t0, live);
	let t2 = ie94bf0d23aeb4259(l, lid0, live, x0, x1);
	let t3 = t1 + t2;
	res = lda_u32(t3, live);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id81b0da1aaf04284(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x0i);
	let t1 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t0, 80);
	i08f10f040bc01b3c(l, lid0, live, t1, 1u32);
	let t2 = ix_on(live, x0i);
	let t3 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t2, 80);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = ix_on(t5, x0i);
		let t7 = ld_u64(x0b as *const u8, t6, 80);
		let t8 = ix_on(t5, x0i);
		let t9 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t8, 80);
		let t10: R<1> = R([vsubq_u32(x1[0], t9[0])]);
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t14 = core::mem::transmute::<R<1>, [u32; 16]>(t10);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t16 = [0u32; 32];
			let mut t17 = t12;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t13[16 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j], t15[j]);
				let t19: u64 = t18 as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			t11 = ida10d64194e4ab8c(l, lid0, t5, t7, t10, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t20 = ix_on(live, x0i);
		let t21 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t20, 80);
		let t22 = eq64(t21, splat64(0u64));
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		if any(&t23) {
			let t24 = ix_on(t23, x0i);
			let t25 = ld_u64(x0b as *const u8, t24, 80);
			let t26: R<2>;
			let t27 = bits(&t23);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t23, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t23[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t34 = ix_on(live, x0i);
			let t35 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t34, 80);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = ix_on(t39, x0i);
				let t42 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t41, 80);
				let t43 = ix_on(t39, x0i);
				let t44 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t43, 80);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = ix_on(t40, x0i);
				let t56 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t55, 80);
				let t57 = ix_on(t40, x0i);
				let t58 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t57, 80);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

