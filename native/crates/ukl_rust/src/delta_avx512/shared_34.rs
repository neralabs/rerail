//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `enc_open`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9245b2e305742275(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, arg5: *const u8) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x8, mut x9, mut x11, mut x12, mut x15, mut x16, mut x17] = [Z1; 7];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = icc6aaa53443cdadb(l, lid0, live, x0);
	let t0: u32;
	if ((x4) > (1u32)) {
		t0 = x4;
	} else {
		t0 = 1u32;
	}
	x5 = t0;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (2u32)) {
		x6 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
		let t1: u32;
		if ((x6) > (1u32)) {
			t1 = x6;
		} else {
			t1 = 1u32;
		}
		x7 = t1;
		x8 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 16u32, 4u32);
		x9 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 24u32.wrapping_mul(x5), 4u32);
		let t2 = splat(4294967295u32);
		let t3: R<1> = R([vceqq_u32(x8[0], t2[0])]);
		let t4: R<1> = R([vceqq_u32(x9[0], t2[0])]);
		let t5: R<1> = R([vorrq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], t2[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		if any(&live) {
			let t7 = bits(&live);
			if t7.count_ones() <= 2 {
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t8[j], 16u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x8, 16u32);
			}
			let t10 = bits(&live);
			if t10.count_ones() <= 2 {
				let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
				let mut t12 = t10;
				while t12 != 0 {
					let j = t12.trailing_zeros() as usize;
					t12 &= t12 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t11[j], 24u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x9, 24u32.wrapping_mul(x5));
			}
			let t13 = Z1;
			let t14: R<1> = R([vaddq_u32(x8[0], t13[0])]);
			let t15 = splat(x4);
			let t16 = words1(t14);
			stj_u32(live, t15, |j| (x1 as *mut u8).add(t16[j] as usize * 1));
			let t17 = splat(4u32);
			let t18: R<1> = R([vaddq_u32(x8[0], t17[0])]);
			let t19 = splat(x2);
			let t20 = words1(t18);
			stj_u32(live, t19, |j| (x1 as *mut u8).add(t20[j] as usize * 1));
			x10 = 0u32;
			let mut t21 = live;
			loop {
				let t22 = splat(if x10 < x4 { u32::MAX } else { 0 });
				t21 = R([vandq_u32(t21[0], t22[0])]);
				if !any(&t21) { break; }
				let t23 = splat(x10.wrapping_mul(24u32));
				x11 = R([vaddq_u32(x9[0], t23[0])]);
				x12 = i13aaad50c5777d28(l, lid0, t21, arg5, 1u32, 64u32.wrapping_mul(x7), 8u32);
				let t24: R<1> = R([vceqq_u32(x12[0], t2[0])]);
				let t25: R<1> = R([vandq_u32(t21[0], t24[0])]);
				{
					res = R([vbslq_u32(t25[0], t2[0], res[0])]);
					live = R([vbicq_u32(live[0], t25[0])]);
				}
				let t26: R<1> = R([vandq_u32(t21[0], live[0])]);
				if any(&t26) {
					let t27 = bits(&t26);
					if t27.count_ones() <= 2 {
						let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t29 = t27;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t28[j], 64u32.wrapping_mul(x7));
						}
					} else {
						i8f08f289654886fb(l, lid0, t26, x1, x12, 64u32.wrapping_mul(x7));
					}
					let t30: R<1> = R([vaddq_u32(x11[0], t13[0])]);
					let t31 = splat(x2);
					let t32 = words1(t30);
					stj_u32(t26, t31, |j| (x1 as *mut u8).add(t32[j] as usize * 1));
					let t33 = splat(8u32);
					let t34: R<1> = R([vaddq_u32(x11[0], t33[0])]);
					let t35 = splat(1u32);
					let t36 = words1(t34);
					stj_u32(t26, t35, |j| (x1 as *mut u8).add(t36[j] as usize * 1));
					let t37 = splat(16u32);
					let t38: R<1> = R([vaddq_u32(x11[0], t37[0])]);
					let t39 = bits(&t26);
					if t39.count_ones() <= 2 {
						let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
						let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t42 = t39;
						while t42 != 0 {
							let j = t42.trailing_zeros() as usize;
							t42 &= t42 - 1;
							i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t40[j], t41[j], x6, 8u32);
						}
					} else {
						let t43 = splat(x6);
						ie9bd61efa50485c8(l, lid0, t26, x1, t38, x12, t43, 8u32);
					}
				}
				let t44: R<1> = R([vandq_u32(t21[0], live[0])]);
				let t45 = x10;
				x10 = x10.wrapping_add(1u32);
				t21 = R([vandq_u32(t21[0], live[0])]);
			}
			if any(&live) {
				let t46 = splat(8u32);
				let t47: R<1> = R([vaddq_u32(x8[0], t46[0])]);
				let t48 = bits(&live);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t47);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t49[j], t50[j], x4, 4u32);
					}
				} else {
					let t52 = splat(x4);
					ie9bd61efa50485c8(l, lid0, live, x1, t47, x9, t52, 4u32);
				}
				res = R([vbslq_u32(live[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	if any(&live) {
		let t53 = i7e18a80d14e51ea7(l, lid0, live, x0);
		x13 = (t53.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
		let t54: u32;
		if ((x13) > (1u32)) {
			t54 = x13;
		} else {
			t54 = 1u32;
		}
		x14 = t54;
		x15 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 112u32, 8u32);
		x16 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 136u32.wrapping_mul(x5), 8u32);
		x17 = i13aaad50c5777d28(l, lid0, live, arg5, 1u32, 200u32.wrapping_mul(x14), 8u32);
		let t55 = splat(4294967295u32);
		let t56: R<1> = R([vceqq_u32(x15[0], t55[0])]);
		let t57: R<1> = R([vceqq_u32(x16[0], t55[0])]);
		let t58: R<1> = R([vorrq_u32(t56[0], t57[0])]);
		let t59: R<1> = R([vceqq_u32(x17[0], t55[0])]);
		let t60: R<1> = R([vorrq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
		{
			res = R([vbslq_u32(t61[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], t61[0])]);
		}
		if any(&live) {
			let t62 = bits(&live);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t64 = t62;
				while t64 != 0 {
					let j = t64.trailing_zeros() as usize;
					t64 &= t64 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t63[j], 112u32);
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x15, 112u32);
			}
			let t65 = bits(&live);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let mut t67 = t65;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t66[j], 136u32.wrapping_mul(x5));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x16, 136u32.wrapping_mul(x5));
			}
			let t68 = bits(&live);
			if t68.count_ones() <= 2 {
				let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					i0fe257a76abe5928(l, lid0, splat(u32::MAX), x1, t69[j], 200u32.wrapping_mul(x14));
				}
			} else {
				i8f08f289654886fb(l, lid0, live, x1, x17, 200u32.wrapping_mul(x14));
			}
			let t71: u32;
			if ((x4) < (8u32)) {
				t71 = x4;
			} else {
				t71 = 8u32;
			}
			x18 = t71;
			let t72 = Z1;
			let t73: R<1> = R([vaddq_u32(x15[0], t72[0])]);
			let t74 = splat(x4);
			let t75 = words1(t73);
			stj_u32(live, t74, |j| (x1 as *mut u8).add(t75[j] as usize * 1));
			let t76 = splat(4u32);
			let t77: R<1> = R([vaddq_u32(x15[0], t76[0])]);
			let t78 = splat(x2);
			let t79 = words1(t77);
			stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
			let t80 = splat(8u32);
			let t81: R<1> = R([vaddq_u32(x15[0], t80[0])]);
			let t82 = splat(x18);
			let t83 = words1(t81);
			stj_u32(live, t82, |j| (x1 as *mut u8).add(t83[j] as usize * 1));
			x19 = 0u32;
			loop {
				if !(x19 < x18) { break; }
				let t84 = splat(((a0.wrapping_add((48u32.wrapping_add(x19) as u64) as usize) as *const u8).read_unaligned() as u16) as u32);
				let t85 = words1(x15);
				stj_u16(live, t84, |j| (x1.wrapping_add(16u64 as usize).wrapping_add((2u32.wrapping_mul(x19) as u64) as usize) as *mut u8).add(t85[j] as usize * 1));
				let t86 = x19;
				x19 = x19.wrapping_add(1u32);
			}
			x20 = 0u32;
			loop {
				if !(x20 < x13) { break; }
				let t87: R<1>;
				let t88 = bits(&live);
				if t88.count_ones() <= 2 {
					let mut t89 = [0u32; 16];
					let mut t90 = t88;
					while t90 != 0 {
						let j = t90.trailing_zeros() as usize;
						t90 &= t90 - 1;
						let t91 = i45ced1c6e7bab206(l, lid0, splat(u32::MAX), a0, x20);
						t89[j] = t91;
					}
					t87 = core::mem::transmute::<[u32; 16], R<1>>(t89);
				} else {
					let t92 = i45ced1c6e7bab206(l, lid0, live, a0, x20);
					t87 = splat(t92);
				}
				let t93 = splat(x20.wrapping_mul(200u32));
				let t94: R<1> = R([vaddq_u32(x17[0], t93[0])]);
				let t95: R<1> = R([vaddq_u32(t94[0], t72[0])]);
				let t96 = words1(t95);
				stj_u32(live, t87, |j| (x1 as *mut u8).add(t96[j] as usize * 1));
				let t97 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t98 = splat(12u32);
			let t99: R<1> = R([vaddq_u32(x15[0], t98[0])]);
			let t100 = splat(x13);
			let t101 = words1(t99);
			stj_u32(live, t100, |j| (x1 as *mut u8).add(t101[j] as usize * 1));
			let t102 = splat(32u32);
			let t103: R<1> = R([vaddq_u32(x15[0], t102[0])]);
			let t104 = bits(&live);
			if t104.count_ones() <= 2 {
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(t103);
				let t106 = core::mem::transmute::<R<1>, [u32; 16]>(x16);
				let mut t107 = t104;
				while t107 != 0 {
					let j = t107.trailing_zeros() as usize;
					t107 &= t107 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t105[j], t106[j], x4, 8u32);
				}
			} else {
				let t108 = splat(x4);
				ie9bd61efa50485c8(l, lid0, live, x1, t103, x16, t108, 8u32);
			}
			let t109 = splat(40u32);
			let t110: R<1> = R([vaddq_u32(x15[0], t109[0])]);
			let t111 = bits(&live);
			if t111.count_ones() <= 2 {
				let t112 = core::mem::transmute::<R<1>, [u32; 16]>(t110);
				let t113 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
				let mut t114 = t111;
				while t114 != 0 {
					let j = t114.trailing_zeros() as usize;
					t114 &= t114 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t112[j], t113[j], x13, 8u32);
				}
			} else {
				let t115 = splat(x13);
				ie9bd61efa50485c8(l, lid0, live, x1, t110, x17, t115, 8u32);
			}
			res = R([vbslq_u32(live[0], x15[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `tr_spec`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9275b3101f096f32(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: bool = false;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: bool = false;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 0u32;
	loop {
		if !(x4 < 128u32) { break; }
		(x3.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((x4 as u64) as usize) as *const u32).read_unaligned());
		x4 = x4.wrapping_add(4u32);
	}
	if ((x2) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	x5 = 0u32;
	x6 = (x0.wrapping_add(24usize) as *const u32).read_unaligned();
	x7 = 0u32;
	't0: loop {
		if !(x7 < x6) { break; }
		't1: {
			if (((((x0.wrapping_add((((64u32).wrapping_add((x7).wrapping_mul(16u32))) as u64) as usize) as *const u32).read_unaligned()) & (1u32))) != (0u32)) {
				break 't1;
			}
			x8 = 0u32;
			loop {
				if !(x8 < 16u32) { break; }
				(x3.wrapping_add((64u32.wrapping_add(x5.wrapping_mul(16u32)).wrapping_add(x8) as u64) as usize) as *mut u32).write_unaligned((x0.wrapping_add((64u32.wrapping_add(x7.wrapping_mul(16u32)).wrapping_add(x8) as u64) as usize) as *const u32).read_unaligned());
				x8 = x8.wrapping_add(4u32);
			}
			let t2 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		let t3 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x9 = (x1.wrapping_add(516usize) as *const u32).read_unaligned();
	x10 = (x1.wrapping_add(512usize) as *const u32).read_unaligned();
	x11 = (x0.wrapping_add(0usize) as *const u32).read_unaligned();
	let t4: u32;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) != (0u32)) {
		t4 = 1u32;
	} else {
		t4 = 0u32;
	}
	x12 = t4;
	x13 = 1i32 != 0;
	x14 = 16u32;
	't5: loop {
		if !(x14 >= 1u32) { break; }
		x15 = 0u32;
		x16 = 0u32;
		't6: loop {
			if !true { break; }
			't7: {
				x17 = 4294967295u32;
				x18 = 0u32;
				't8: loop {
					if !(x18 < x10) { break; }
					't9: {
						if (((x1.wrapping_add((((x9).wrapping_add((8u32).wrapping_mul(x18))) as u64) as usize) as *const u32).read_unaligned()) != (x2)) {
							break 't9;
						}
						x19 = (x1.wrapping_add((x9.wrapping_add(8u32.wrapping_mul(x18)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32);
						let t10 = i0bd5379b4be2d611(l, lid0, live, x19.wrapping_shr(8u32 as u32));
						let t11: u32;
						if ((((x19) & (255u32))) != (0u32)) {
							t11 = 1u32;
						} else {
							t11 = 0u32;
						}
						let mut t12: bool = t10.wrapping_add(t11) == x14;
						if t12 {
							let mut t13: bool = x16 == 0u32;
							if !t13 {
								t13 = x19 > x15;
							}
							t12 = t13;
						}
						let mut t14: bool = t12;
						if t14 {
							let mut t15: bool = x17 == 4294967295u32;
							if !t15 {
								t15 = x19 < x17;
							}
							t14 = t15;
						}
						if t14 {
							x17 = x19;
						}
					}
					let t16 = x18;
					x18 = x18.wrapping_add(1u32);
				}
				if ((x17) == (4294967295u32)) {
					break 't6;
				}
				x16 = 1u32;
				x15 = x17;
				let t17: u32;
				if ((((x17) & (255u32))) != (0u32)) {
					t17 = 1u32;
				} else {
					t17 = 0u32;
				}
				x20 = x12.wrapping_add(t17);
				x21 = 0u32;
				loop {
					if !(x21.wrapping_add(x12) < x11) { break; }
					x20 = x20.wrapping_add(x17.wrapping_shr(8u32.wrapping_add(x21) as u32) & 1u32);
					let t18 = x21;
					x21 = x21.wrapping_add(1u32);
				}
				x22 = x20 <= x11;
				x23 = 0u32;
				loop {
					let mut t19: bool = x23 < x20;
					if t19 {
						t19 = x22;
					}
					if !t19 { break; }
					let t20 = ifc0f394f048a7536(l, lid0, live, x17, x23, x12, x11);
					x22 = ((x3.wrapping_add((48u32.wrapping_add(x23) as u64) as usize) as *const u8).read_unaligned() as u32) == t20;
					let t21 = x23;
					x23 = x23.wrapping_add(1u32);
				}
				x24 = 0u32;
				loop {
					let mut t22: bool = x24 < x5;
					if t22 {
						t22 = !x22;
					}
					if !t22 { break; }
					x25 = 64u32.wrapping_add(x24.wrapping_mul(16u32));
					let mut t23: bool = ((x3.wrapping_add((x25 as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
					if t23 {
						t23 = (x3.wrapping_add((x25.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() >= x20;
					}
					x26 = t23;
					x27 = 0u32;
					loop {
						let mut t24: bool = x27 < x20;
						if t24 {
							t24 = x26;
						}
						if !t24 { break; }
						let t25 = ifc0f394f048a7536(l, lid0, live, x17, x27, x12, x11);
						x26 = ((x3.wrapping_add((x25.wrapping_add(8u32).wrapping_add(x27) as u64) as usize) as *const u8).read_unaligned() as u32) == t25;
						let t26 = x27;
						x27 = x27.wrapping_add(1u32);
					}
					x22 = x26;
					let t27 = x24;
					x24 = x24.wrapping_add(1u32);
				}
				if x22 {
					break 't7;
				}
				let mut t28: bool = x5 == 4u32;
				if !t28 {
					t28 = x20 > 8u32;
				}
				if t28 {
					x13 = 0i32 != 0;
					break 't7;
				}
				x28 = 64u32.wrapping_add(x5.wrapping_mul(16u32));
				(x3.wrapping_add((x28 as u64) as usize) as *mut u32).write_unaligned(1u32);
				(x3.wrapping_add((x28.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x20);
				(x3.wrapping_add((x28.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
				(x3.wrapping_add((x28.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
				x29 = 0u32;
				loop {
					if !(x29 < x20) { break; }
					let t29 = ifc0f394f048a7536(l, lid0, live, x17, x29, x12, x11);
					(x3.wrapping_add((x28.wrapping_add(8u32).wrapping_add(x29) as u64) as usize) as *mut u8).write_unaligned(t29 as u8);
					let t30 = x29;
					x29 = x29.wrapping_add(1u32);
				}
				let t31 = x5;
				x5 = x5.wrapping_add(1u32);
			}
		}
		let t32 = x14;
		x14 = x14.wrapping_sub(1u32);
	}
	x30 = x5;
	loop {
		if !(x30 < 4u32) { break; }
		x31 = 0u32;
		loop {
			if !(x31 < 16u32) { break; }
			(x3.wrapping_add((64u32.wrapping_add(x30.wrapping_mul(16u32)).wrapping_add(x31) as u64) as usize) as *mut u32).write_unaligned(0u32);
			x31 = x31.wrapping_add(4u32);
		}
		let t33 = x30;
		x30 = x30.wrapping_add(1u32);
	}
	(x3.wrapping_add(24usize) as *mut u32).write_unaligned(x5);
	res = x13;
	return res;
}

/// `house_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9289edb44abadcb5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(40u32.wrapping_mul(x1)).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `pl_fold`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i929dbddae216f212(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x38: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x26, mut x27, mut x28, mut x29, mut x30, mut x37] = [Z1; 15];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x23, mut x24, mut x32, mut x33, mut x34, mut x35, mut x36, mut x39, mut x40] = [Z2; 15];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(1704u32))]);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(16 * r))));
	} else {
		let mut t2 = Z1;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(520usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8: R<1> = R([vaddq_u32(x5[0], t7[0])]);
	let t9 = Z1;
	let t10 = words1(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12: R<1> = R([vaddq_u32(x6[0], t11[0])]);
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15: R<1> = R([vaddq_u32(x6[0], t14[0])]);
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18: R<1> = R([vaddq_u32(x6[0], t17[0])]);
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21: R<1> = R([vaddq_u32(x6[0], t20[0])]);
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23: R<1> = R([vceqq_u32(x8[0], t9[0])]);
	let t24: R<1> = R([vmulq_u32(t20[0], x9[0])]);
	let t25 = splat(2560u32);
	let t26: R<1> = R([vaddq_u32(t25[0], t24[0])]);
	let t27 = splat(12u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = ix_on(live, t28);
	let t30 = ld_u32(x1 as *const u8, t29, 1);
	let t31: R<1> = R([vcneq_u32(t30[0], t9[0])]);
	let t32: R<1> = R([vorrq_u32(t23[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = iota(x4);
		let t35 = id07e087bcfebc88e(l, lid0, live, x0, x1, x2, x3, t34, x6);
		let t36 = iota(0u32);
		let t37 = ix_on(live, t36);
		let t38 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t37, 128);
		let t39: R<1> = R([vceqq_u32(t38[0], t9[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		{
			live = R([vbicq_u32(live[0], t40[0])]);
		}
		if any(&live) {
			let t41 = i7891e1f8175390e0(l, lid0, live, x3, x5, 0u32);
			x12 = ne64(t41, splat64(0u64));
			x13 = i7891e1f8175390e0(l, lid0, live, x3, x5, 1u32);
			x14 = splat64(0u64);
			let t42 = splat(48u32);
			x15 = R([vaddq_u32(x6[0], t42[0])]);
			x16 = 0u32;
			let mut t43 = live;
			loop {
				let t44 = splat(x16);
				let t45: R<1> = R([vcltq_u32(t44[0], x10[0])]);
				let t46 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
				let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
				t43 = R([vandq_u32(t43[0], t47[0])]);
				if !any(&t43) { break; }
				let t48: R<2>;
				let t49 = bits(&t43);
				if t49.count_ones() <= 2 {
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
					let mut t51 = [0u32; 32];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t50[j], x16);
						let t54: u64 = t53;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t48 = i7891e1f8175390e0(l, lid0, t43, x3, x5, x16);
				}
				x17 = t48;
				let t55 = splat(680u32);
				let t56: R<1> = R([vaddq_u32(x5[0], t55[0])]);
				let t57 = splat(4u32.wrapping_mul(x16));
				let t58: R<1> = R([vaddq_u32(t56[0], t57[0])]);
				let t59 = ix_on(t43, t58);
				let t60 = ld_u32(x3 as *const u8, t59, 1);
				x18 = cat_w(lo(t60), Z1);
				let t61 = lt64(splat64(0u64), x17);
				let t62: R<1> = R([vandq_u32(t43[0], t61[0])]);
				if any(&t62) {
					let t63 = x17 + x18;
					let t64: R<2>;
					let t65 = bits(&t62);
					if t65.count_ones() <= 2 {
						let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x14);
						let t67 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
						let mut t68 = [0u32; 32];
						let mut t69 = t65;
						while t69 != 0 {
							let j = t69.trailing_zeros() as usize;
							t69 &= t69 - 1;
							let t70 = ic48619a771d6bc6f(l, lid0, splat(u32::MAX), (t66[16 + j] as u64) << 32 | t66[j] as u64, (t67[16 + j] as u64) << 32 | t67[j] as u64);
							let t71: u64 = t70;
							t68[j] = t71 as u32;
							t68[16 + j] = (t71 >> 32) as u32;
						}
						t64 = core::mem::transmute::<[u32; 32], R<2>>(t68);
					} else {
						t64 = ifb0ed58d024ed8fa(l, lid0, t62, x14, t63);
					}
					x14 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t64[r], x14[r])));
					let t72: R<1> = R([vaddq_u32(x15[0], t11[0])]);
					let t73 = ix_on(t62, t72);
					let t74 = ld_u32(x1 as *const u8, t73, 1);
					x19 = sx64(t74);
					let t75: R<1> = R([vaddq_u32(x15[0], t14[0])]);
					let t76 = ix_on(t62, t75);
					let t77 = ld_u32(x1 as *const u8, t76, 1);
					x20 = sx64(t77);
					let t78 = splat(4294967295u32);
					x21 = t78;
					x22 = 0u32;
					let mut t79 = t62;
					loop {
						let t80 = ix_on(t79, t36);
						let t81 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t80, 128);
						let t82 = splat(x22);
						let t83: R<1> = R([vcltq_u32(t82[0], t81[0])]);
						let t84: R<1> = R([vceqq_u32(x21[0], t78[0])]);
						let t85: R<1> = R([vandq_u32(t83[0], t84[0])]);
						t79 = R([vandq_u32(t79[0], t85[0])]);
						if !any(&t79) { break; }
						let t86 = splat64(x1 as usize as u64);
						let t87 = splat(x22);
						let t88 = i0b67c01057cb769c(l, lid0, t79, x0, t86, (t35.as_ptr() as *const u8).wrapping_add(72u64 as usize), 0u32, t87);
						let t89 = splat64(x1 as usize as u64);
						let t90 = (t35.as_ptr() as *const u8).wrapping_add(72u64 as usize);
						i6362f46329d0855e(l, lid0, t79, x0, t89, t90, 0u32, t88, &mut x23, &mut x24);
						let t91 = eq64(x23, x19);
						let t92 = eq64(x24, x20);
						let t93: R<1> = R([vandq_u32(t91[0], t92[0])]);
						let t94: R<1> = R([vandq_u32(t79[0], t93[0])]);
						{
							let t95 = splat(x22);
							x21 = R([vbslq_u32(t94[0], t95[0], x21[0])]);
						}
						let t96: R<1> = R([vandq_u32(t79[0], live[0])]);
						let t97 = x22;
						x22 = x22.wrapping_add(1u32);
					}
					let t98: R<1> = R([vcneq_u32(x21[0], t78[0])]);
					let t99: R<1> = R([vandq_u32(t62[0], t98[0])]);
					if any(&t99) {
						let t100: R<2>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let t102 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
							let mut t103 = [0u32; 32];
							let mut t104 = t101;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i5d2c3ac378cf3c07(l, lid0, splat(u32::MAX), x3, t102[j], x16.wrapping_add(1u32));
								let t106: u64 = t105;
								t103[j] = t106 as u32;
								t103[16 + j] = (t106 >> 32) as u32;
							}
							t100 = core::mem::transmute::<[u32; 32], R<2>>(t103);
						} else {
							t100 = i7891e1f8175390e0(l, lid0, t99, x3, x5, x16.wrapping_add(1u32));
						}
						let t107: R<2>;
						let t108 = bits(&t99);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<2>, [u32; 32]>(t100);
							let mut t110 = [0u32; 32];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t109[16 + j] as u64) << 32 | t109[j] as u64, 65536u64);
								let t113: u64 = t112;
								t110[j] = t113 as u32;
								t110[16 + j] = (t113 >> 32) as u32;
							}
							t107 = core::mem::transmute::<[u32; 32], R<2>>(t110);
						} else {
							let t114 = splat64(65536u64);
							t107 = i10d091c8a05d7d02(l, lid0, t99, t100, t114);
						}
						let (mut t115xl, mut t115xh, mut t115yl, mut t115yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
						vst1q_u32(t115xl.as_mut_ptr().add(0), t107[0]); vst1q_u32(t115xh.as_mut_ptr().add(0), t107[1]); vst1q_u32(t115yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t115yh.as_mut_ptr().add(0), x17[1]);
						for j in 0..16 { let q = (((t115xh[j] as u64) << 32 | t115xl[j] as u64) as u64).checked_div(((t115yh[j] as u64) << 32 | t115yl[j] as u64) as u64).unwrap_or(0) as u64; t115xl[j] = q as u32; t115xh[j] = (q >> 32) as u32; }
						let t116: R<1> = R([vld1q_u32(t115xl.as_ptr().add(0))]);
						let t117: R<1> = R([vld1q_u32(t115xh.as_ptr().add(0))]);
						let t118 = cat_w(t116, t117);
						let t119 = splat(936u32);
						let t120: R<1> = R([vaddq_u32(x5[0], t119[0])]);
						let t121 = splat(8u32);
						let t122: R<1> = R([vmulq_u32(t121[0], x21[0])]);
						let t123: R<1> = R([vaddq_u32(t120[0], t122[0])]);
						let t124 = words1(t123);
						stj_u64(t99, t118, |j| (x3 as *mut u8).add(t124[j] as usize * 1));
						let t125 = splat(28u32);
						let t126: R<1> = R([vaddq_u32(x15[0], t125[0])]);
						let t127 = ix_on(t99, t126);
						let t128 = ld_u32(x1 as *const u8, t127, 1);
						let t129: R<1> = R([vaddq_u32(x15[0], t27[0])]);
						let t130 = ix_on(t99, t129);
						let t131 = ld_u32(x1 as *const u8, t130, 1);
						let t132 = splat(234881024u32);
						let t133: R<1> = R([vandq_u32(t131[0], t132[0])]);
						let t134: R<1> = R([vcneq_u32(t133[0], t9[0])]);
						let mut t135 = Z1;
						let t136: R<1> = R([vandq_u32(t99[0], t134[0])]);
						let t137: R<1> = R([vbicq_u32(t99[0], t134[0])]);
						{
							let t138 = splat(2147483648u32);
							t135 = R([vbslq_u32(t136[0], t138[0], t135[0])]);
						}
						{
							t135 = R([vbslq_u32(t137[0], t9[0], t135[0])]);
						}
						let t139: R<1> = R([vorrq_u32(t128[0], t135[0])]);
						let t140 = splat(1448u32);
						let t141: R<1> = R([vaddq_u32(x5[0], t140[0])]);
						let t142 = splat(4u32);
						let t143: R<1> = R([vmulq_u32(t142[0], x21[0])]);
						let t144: R<1> = R([vaddq_u32(t141[0], t143[0])]);
						let t145 = words1(t144);
						stj_u32(t99, t139, |j| (x3 as *mut u8).add(t145[j] as usize * 1));
					}
				}
				let t146 = splat(8u32);
				let t147: R<1> = R([vaddq_u32(x15[0], t146[0])]);
				let t148 = ix_on(t43, t147);
				let t149 = ld_u32(x1 as *const u8, t148, 1);
				let t150 = splat(4u32);
				let t151: R<1> = R([vmulq_u32(t150[0], t149[0])]);
				let t152: R<1> = R([vaddq_u32(t146[0], t151[0])]);
				let t153: R<1> = R([vmulq_u32(t150[0], t152[0])]);
				x15 = R([vaddq_u32(x15[0], t153[0])]);
				let t154: R<1> = R([vandq_u32(t43[0], live[0])]);
				let t155 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			x25 = 0u32;
			let mut t156 = live;
			loop {
				let t157 = splat(1u32);
				let t158: R<1> = R([vaddq_u32(x10[0], t157[0])]);
				let t159 = splat(x25);
				let t160: R<1> = R([vcltq_u32(t159[0], t158[0])]);
				let t161 = splat(if x25 < 64u32 { u32::MAX } else { 0 });
				let t162: R<1> = R([vandq_u32(t160[0], t161[0])]);
				t156 = R([vandq_u32(t156[0], t162[0])]);
				if !any(&t156) { break; }
				let t163 = splat(424u32);
				let t164: R<1> = R([vaddq_u32(x5[0], t163[0])]);
				let t165 = splat(4u32.wrapping_mul(x25));
				let t166: R<1> = R([vaddq_u32(t164[0], t165[0])]);
				let t167 = words1(t166);
				stj_u32(t156, t9, |j| (x3 as *mut u8).add(t167[j] as usize * 1));
				let t168 = splat(680u32);
				let t169: R<1> = R([vaddq_u32(x5[0], t168[0])]);
				let t170 = splat(4u32.wrapping_mul(x25));
				let t171: R<1> = R([vaddq_u32(t169[0], t170[0])]);
				let t172 = words1(t171);
				stj_u32(t156, t9, |j| (x3 as *mut u8).add(t172[j] as usize * 1));
				let t173: R<1> = R([vandq_u32(t156[0], live[0])]);
				let t174 = x25;
				x25 = x25.wrapping_add(1u32);
			}
			let t175: R<1> = R([vandq_u32(live[0], x12[0])]);
			{
				let t176: R<1> = R([x13[0]]);
				let t177 = splat(420u32);
				let t178: R<1> = R([vaddq_u32(x5[0], t177[0])]);
				let t179 = words1(t178);
				stj_u32(t175, t176, |j| (x3 as *mut u8).add(t179[j] as usize * 1));
				let t180 = splat(408u32);
				let t181: R<1> = R([vaddq_u32(x5[0], t180[0])]);
				let t182 = words1(t181);
				stj_u64(t175, x14, |j| (x3 as *mut u8).add(t182[j] as usize * 1));
			}
			let t183: R<1> = R([vaddq_u32(x5[0], t11[0])]);
			let t184 = ix_on(live, t183);
			x26 = ld_u32(x3 as *const u8, t184, 1);
			x27 = t9;
			let t185: R<1> = R([vceqq_u32(x26[0], t9[0])]);
			let t186: R<1> = R([vandq_u32(live[0], t185[0])]);
			if any(&t186) {
				x28 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				let t187 = splat(4294967295u32);
				let t188: R<1> = R([vcneq_u32(x7[0], t187[0])]);
				let t189: R<1> = R([vandq_u32(t186[0], t188[0])]);
				if any(&t189) {
					let t190 = t35.as_ptr() as *const u8;
					let t191 = i37f017faddf8f8bd(l, lid0, t189, x0, t190, 0u32, x7, &mut x29, &mut x30);
					let t192: R<1> = R([vcneq_u32(t191[0], t187[0])]);
					let t193: R<1> = R([vcneq_u32(x30[0], t187[0])]);
					let t194: R<1> = R([vandq_u32(t192[0], t193[0])]);
					let t195: R<1> = R([vcneq_u32(x30[0], x29[0])]);
					let t196: R<1> = R([vandq_u32(t194[0], t195[0])]);
					x28 = R([vbslq_u32(t189[0], t196[0], x28[0])]);
				}
				x31 = 0u32;
				let mut t197 = t186;
				loop {
					let t198 = ix_on(t197, t36);
					let t199 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t198, 128);
					let t200 = splat(x31);
					let t201: R<1> = R([vcltq_u32(t200[0], t199[0])]);
					let t202: R<1> = R([vmvnq_u32(x28[0])]);
					let t203: R<1> = R([vandq_u32(t201[0], t202[0])]);
					t197 = R([vandq_u32(t197[0], t203[0])]);
					if !any(&t197) { break; }
					let t204 = splat(x31);
					let t205: R<1> = R([vcneq_u32(t204[0], x7[0])]);
					let t206: R<1> = R([vandq_u32(t197[0], t205[0])]);
					let mut t207: R<1> = t205;
					if any(&t206) {
						let t208 = splat(x31);
						let t209 = ide5853d11682a661(l, lid0, t206, x0, t35.as_ptr() as *const u8, 0u32, t208);
						t207 = R([vbslq_u32(t206[0], t209[0], t207[0])]);
					}
					let t210: R<1> = R([vandq_u32(t197[0], t207[0])]);
					let mut t211: R<1> = t207;
					if any(&t210) {
						let t212 = i06c9c1d4cfd3a424(l, lid0, t210, x0, t35.as_ptr() as *const u8, 0u32, x31);
						let t213 = lt64(splat64(0u64), t212);
						t211 = R([vbslq_u32(t210[0], t213[0], t211[0])]);
					}
					x28 = R([vbslq_u32(t197[0], t211[0], x28[0])]);
					let t214: R<1> = R([vandq_u32(t197[0], live[0])]);
					let t215 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				let t216: R<1> = R([vandq_u32(t186[0], x28[0])]);
				{
					let t217 = splat(1u32);
					x27 = R([vbslq_u32(t216[0], t217[0], x27[0])]);
				}
			}
			let t218: R<1> = R([vbicq_u32(live[0], t185[0])]);
			if any(&t218) {
				let t219 = splat(4u32);
				let t220: R<1> = R([vcneq_u32(x26[0], t219[0])]);
				let t221: R<1> = R([vandq_u32(t218[0], t220[0])]);
				if any(&t221) {
					let t222 = splat(408u32);
					let t223: R<1> = R([vaddq_u32(x5[0], t222[0])]);
					let t224 = ix_on(t221, t223);
					x32 = ld_u64(x3 as *const u8, t224, 1);
					let t225: R<1> = R([vaddq_u32(x5[0], t9[0])]);
					let t226 = ix_on(t221, t225);
					x33 = ld_u64(x3 as *const u8, t226, 1);
					let t227 = splat(420u32);
					let t228: R<1> = R([vaddq_u32(x5[0], t227[0])]);
					let t229 = ix_on(t221, t228);
					let t230 = ld_u32(x3 as *const u8, t229, 1);
					x34 = cat_w(lo(t230), Z1);
					let t231 = lt64(splat64(1u64), x34);
					let mut t232 = Z2;
					let t233: R<1> = R([vandq_u32(t221[0], t231[0])]);
					let t234: R<1> = R([vbicq_u32(t221[0], t231[0])]);
					{
						t232 = R(core::array::from_fn(|r| vbslq_u32(t233[0], x34[r], t232[r])));
					}
					{
						let t235 = splat64(1u64);
						t232 = R(core::array::from_fn(|r| vbslq_u32(t234[0], t235[r], t232[r])));
					}
					let t236: R<2>;
					let t237 = bits(&t221);
					if t237.count_ones() <= 2 {
						let t238 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
						let t239 = core::mem::transmute::<R<2>, [u32; 32]>(t232);
						let mut t240 = [0u32; 32];
						let mut t241 = t237;
						while t241 != 0 {
							let j = t241.trailing_zeros() as usize;
							t241 &= t241 - 1;
							let t242 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t238[16 + j] as u64) << 32 | t238[j] as u64, (t239[16 + j] as u64) << 32 | t239[j] as u64);
							let t243: u64 = t242;
							t240[j] = t243 as u32;
							t240[16 + j] = (t243 >> 32) as u32;
						}
						t236 = core::mem::transmute::<[u32; 32], R<2>>(t240);
					} else {
						t236 = i10d091c8a05d7d02(l, lid0, t221, x33, t232);
					}
					x35 = t236;
					let t244 = lt64(splat64(1u64), x32);
					let mut t245 = Z2;
					let t246: R<1> = R([vandq_u32(t221[0], t244[0])]);
					let t247: R<1> = R([vbicq_u32(t221[0], t244[0])]);
					{
						t245 = R(core::array::from_fn(|r| vbslq_u32(t246[0], x32[r], t245[r])));
					}
					{
						let t248 = splat64(1u64);
						t245 = R(core::array::from_fn(|r| vbslq_u32(t247[0], t248[r], t245[r])));
					}
					x36 = t245;
					x37 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x38 = 0u32;
					let mut t249 = t221;
					loop {
						let t250 = ix_on(t249, t36);
						let t251 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t250, 128);
						let t252 = splat(x38);
						let t253: R<1> = R([vcltq_u32(t252[0], t251[0])]);
						t249 = R([vandq_u32(t249[0], t253[0])]);
						if !any(&t249) { break; }
						let mut t254 = Z1;
						let t255 = splat(x38);
						let t256 = ide5853d11682a661(l, lid0, t249, x0, t35.as_ptr() as *const u8, 0u32, t255);
						let t257: R<1> = R([vmvnq_u32(t256[0])]);
						let t258: R<1> = R([vandq_u32(t249[0], t257[0])]);
						if any(&t258) {
							t254 = R([vorrq_u32(t254[0], t258[0])]);
						}
						let t259: R<1> = R([vbicq_u32(vandq_u32(t249[0], live[0]), t254[0])]);
						if any(&t259) {
							let t260 = splat(152u32);
							let t261: R<1> = R([vaddq_u32(x5[0], t260[0])]);
							let t262 = splat(4u32.wrapping_mul(x38));
							let t263: R<1> = R([vaddq_u32(t261[0], t262[0])]);
							let t264 = ix_on(t259, t263);
							let t265 = ld_u32(x3 as *const u8, t264, 1);
							x39 = cat_w(lo(t265), Z1);
							x40 = i06c9c1d4cfd3a424(l, lid0, t259, x0, t35.as_ptr() as *const u8, 0u32, x38);
							let t266 = lt64(splat64(0u64), x39);
							let t267 = lt64(x39, x40);
							let t268: R<1> = R([vandq_u32(t266[0], t267[0])]);
							let t269: R<1> = R([vandq_u32(t259[0], t268[0])]);
							{
								let t270: R<2>;
								let t271 = bits(&t269);
								if t271.count_ones() <= 2 {
									let t272 = core::mem::transmute::<R<2>, [u32; 32]>(x36);
									let t273 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t274 = [0u32; 32];
									let mut t275 = t271;
									while t275 != 0 {
										let j = t275.trailing_zeros() as usize;
										t275 &= t275 - 1;
										let t276 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), (t272[16 + j] as u64) << 32 | t272[j] as u64, (t273[16 + j] as u64) << 32 | t273[j] as u64);
										let t277: u64 = t276;
										t274[j] = t277 as u32;
										t274[16 + j] = (t277 >> 32) as u32;
									}
									t270 = core::mem::transmute::<[u32; 32], R<2>>(t274);
								} else {
									t270 = i10d091c8a05d7d02(l, lid0, t269, x36, x40);
								}
								let (mut t278xl, mut t278xh, mut t278yl, mut t278yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
								vst1q_u32(t278xl.as_mut_ptr().add(0), t270[0]); vst1q_u32(t278xh.as_mut_ptr().add(0), t270[1]); vst1q_u32(t278yl.as_mut_ptr().add(0), x39[0]); vst1q_u32(t278yh.as_mut_ptr().add(0), x39[1]);
								for j in 0..16 { let q = (((t278xh[j] as u64) << 32 | t278xl[j] as u64) as u64).checked_div(((t278yh[j] as u64) << 32 | t278yl[j] as u64) as u64).unwrap_or(0) as u64; t278xl[j] = q as u32; t278xh[j] = (q >> 32) as u32; }
								let t279: R<1> = R([vld1q_u32(t278xl.as_ptr().add(0))]);
								let t280: R<1> = R([vld1q_u32(t278xh.as_ptr().add(0))]);
								let t281 = cat_w(t279, t280);
								x36 = R(core::array::from_fn(|r| vbslq_u32(t269[0], t281[r], x36[r])));
							}
							let t282 = eq64(x32, splat64(0u64));
							let t283 = splat(88u32);
							let t284: R<1> = R([vaddq_u32(x5[0], t283[0])]);
							let t285 = splat(x38);
							let t286: R<1> = R([vaddq_u32(t284[0], t285[0])]);
							let t287 = ix_on(t259, t286);
							let t288 = ld_u8(x3 as *const u8, t287, 1);
							let t289: R<1> = R([vcneq_u32(t288[0], t9[0])]);
							let t290: R<1> = R([vandq_u32(t282[0], t289[0])]);
							let t291 = lt64(splat64(1u64), x39);
							let mut t292 = Z2;
							let t293: R<1> = R([vandq_u32(t259[0], t291[0])]);
							let t294: R<1> = R([vbicq_u32(t259[0], t291[0])]);
							{
								t292 = R(core::array::from_fn(|r| vbslq_u32(t293[0], x39[r], t292[r])));
							}
							{
								let t295 = splat64(1u64);
								t292 = R(core::array::from_fn(|r| vbslq_u32(t294[0], t295[r], t292[r])));
							}
							let t296 = splat64(2u64) * t292;
							let t297 = ge64(x40, t296);
							let t298: R<1> = R([vandq_u32(t290[0], t297[0])]);
							let t299: R<1> = R([vandq_u32(t259[0], t298[0])]);
							{
								let t300 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x37 = R([vbslq_u32(t299[0], t300[0], x37[0])]);
							}
						}
						let t301: R<1> = R([vandq_u32(t249[0], live[0])]);
						let t302 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t303: R<1> = R([vandq_u32(t221[0], x12[0])]);
					let mut t304: R<1> = x12;
					if any(&t303) {
						let t305 = lt64(x35, splat64(250u64));
						let t306 = ge64(x32, splat64(250u64));
						let t307: R<1> = R([vandq_u32(t305[0], t306[0])]);
						let t308: R<1> = R([vbicq_u32(t303[0], t307[0])]);
						let mut t309: R<1> = t307;
						if any(&t308) {
							let t310: R<2>;
							let t311 = bits(&t308);
							if t311.count_ones() <= 2 {
								let t312 = core::mem::transmute::<R<2>, [u32; 32]>(x35);
								let mut t313 = [0u32; 32];
								let mut t314 = t311;
								while t314 != 0 {
									let j = t314.trailing_zeros() as usize;
									t314 &= t314 - 1;
									let t315 = i656208bb0ca58c3e(l, lid0, splat(u32::MAX), 8u64, (t312[16 + j] as u64) << 32 | t312[j] as u64);
									let t316: u64 = t315;
									t313[j] = t316 as u32;
									t313[16 + j] = (t316 >> 32) as u32;
								}
								t310 = core::mem::transmute::<[u32; 32], R<2>>(t313);
							} else {
								let t317 = splat64(8u64);
								t310 = i10d091c8a05d7d02(l, lid0, t308, t317, x35);
							}
							let t318 = lt64(t310, x32);
							t309 = R([vbslq_u32(t308[0], t318[0], t309[0])]);
						}
						t304 = R([vbslq_u32(t303[0], t309[0], t304[0])]);
					}
					let t319: R<1> = R([vandq_u32(t221[0], t304[0])]);
					{
						let t320 = splat(2u32);
						x27 = R([vbslq_u32(t319[0], t320[0], x27[0])]);
					}
					let t321: R<1> = R([vbicq_u32(t221[0], t304[0])]);
					{
						let t322 = ge64(x36, splat64(250u64));
						let t323: R<1> = R([vorrq_u32(t322[0], x37[0])]);
						let t324: R<1> = R([vandq_u32(t321[0], t323[0])]);
						{
							let t325 = splat(1u32);
							x27 = R([vbslq_u32(t324[0], t325[0], x27[0])]);
						}
					}
				}
			}
			let t326: R<1> = R([vaddq_u32(x5[0], t7[0])]);
			let t327 = words1(t326);
			stj_u32(live, x27, |j| (x3 as *mut u8).add(t327[j] as usize * 1));
		}
	}
}

/// `fx_wants`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92f50a85705ca457(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 120);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t7, 120);
		let t9 = splat(1u32);
		let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12: R<1> = R([vmvnq_u32(x2[0])]);
			let t13 = ix_on(t11, t0);
			let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 120);
			let t15: R<1> = R([vcneq_u32(t14[0], t9[0])]);
			let t16: R<1> = R([vorrq_u32(t12[0], t15[0])]);
			let t17 = splat(0i32 as u32);
			let t18: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t17[0]))]);
			let t19: R<1> = R([vorrq_u32(t16[0], t18[0])]);
			res = R([vbslq_u32(t11[0], t19[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t20 = ix_on(live, t0);
			let t21 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t20, 120);
			let t22 = splat(2u32);
			let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(x2[0], t23[0])]);
			let t25 = splat(0i32 as u32);
			let t26: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x1[0]), vreinterpretq_s32_u32(t25[0]))]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_head_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93e6e66ddb1d1c48(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = icd90e39e546fe129(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = splat64(x4 as usize as u64);
		let t9 = ia5cf6af0419e359e(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<1>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			let t16 = splat(x9);
			t10 = i76407ef7fb0397e1(l, lid0, t7, x8, t16);
		}
		let t17 = i9b006be3f46dd7b7(l, lid0, t7, t9.as_ptr() as *const u8, 0u32, t10);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t18: R<1>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t21 = [0u32; 16];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = core::mem::transmute::<[u32; 16], R<1>>(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i5eb6b67aede8ef98(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = ib8681efe2f9a178c(l, lid0, live, arg0, x2, x10, x3, a0);
		let t28: R<2>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x10);
			let mut t31 = [0u32; 32];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[16 + j] = (t34 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t31);
		} else {
			t28 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t35: R<1>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t37[j], x9);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			let t41 = splat(x9);
			t35 = i76407ef7fb0397e1(l, lid0, live, x8, t41);
		}
		let t42: R<2>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t28);
			let t45 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let t46 = core::mem::transmute::<R<1>, [u32; 16]>(t35);
			let mut t47 = [0u32; 32];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
				let t50 = id7b4707d6e466f21(l, lid0, splat(u32::MAX), x1, t49, ((t44[16 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t50[0]);
				t47[16 + j] = vgetq_lane_u32::<0>(t50[1]);
			}
			t42 = core::mem::transmute::<[u32; 32], R<2>>(t47);
		} else {
			let t51 = iota(0u32);
			let t52: R<1> = R([vmulq_u32(t51[0], vdupq_n_u32(176))]);
			let t53: R<1> = R([vmulhiq_u32(t51[0], vdupq_n_u32(176))]);
			let t54 = cat_w(lo(t52), lo(t53));
			let t55 = splat64((t27.as_ptr() as *const u8) as usize as u64) + t54;
			let t56 = cat_w(lo(t55), hi(t55));
			t42 = ief1e9cfecdeff0d7(l, lid0, live, x1, t56, t28, x6, x7, t35);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93ebbfe5044e7562(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i4f183bad7316eb74(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = if23720b491c3b6c1(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z2;
	let t4: R<1> = R([vandq_u32(live[0], x4[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], x4[0])]);
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = if5bd2c2d1f477fb0(l, lid0, t4, t6, t7, x3, t8);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t9[r], t3[r])));
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i4ff44ea4aa15ba8e(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t3[r])));
	}
	res = t3;
	return res;
}

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93f04288dc6d66b8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x36 = [[0u8; 128]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z1; 14];
	let mut x29 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = i73b3c3bf38c5e66f(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = i3268e3e4b94dcb0a(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t30 = ie9b6294900e29a40(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32, t29);
			let t31 = splat64(x15 as usize as u64);
			let t32 = splat(2u32);
			let t33 = i5eb6b67aede8ef98(l, lid0, live, t31, t0, t32);
			let t34 = ix_on(live, t33);
			x23 = ld_u32(x15 as *const u8, t34, 1);
			let t35 = if01a47ed04c9e4ca(l, lid0, live, x11, x14, x15, t0, x17);
			let t36 = splat(4294967295u32);
			x24 = R([vcneq_u32(t35[0], t36[0])]);
			x25 = iac01ae7372c8b8ba(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t37 = i321545c9932b4732(l, lid0, live, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25);
			let t38 = splat(x21);
			x26 = R([vandq_u32(t37[0], t38[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t39 = live;
			let mut t40 = Z1;
			loop {
				let t41 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t39 = R([vandq_u32(vbicq_u32(t39[0], t40[0]), t41[0])]);
				if !any(&t39) { break; }
				let t42 = splat(16u32);
				let t43: R<1> = R([vmulq_u32(t42[0], x26[0])]);
				let t44: R<1> = R([t43[0]]);
				let t45 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t44, Z1);
				x29 = cat_w(lo(t45), hi(t45));
				let t46 = addrs_w(x29, t39);
				let t47: R<1>;
				let t48 = bits(&t39);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
					let mut t50 = [0u32; 16];
					let mut t51 = t48;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t49[16 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8);
						t50[j] = t52;
					}
					t47 = core::mem::transmute::<[u32; 16], R<1>>(t50);
				} else {
					t47 = i37864869d0862691(l, lid0, t39, x29);
				}
				x30 = t47;
				let t53: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t54: R<1> = R([vandq_u32(t39[0], t53[0])]);
				{
					let t55 = iota(x10.wrapping_add(1u32));
					let t56 = i7de927e637aaac8c(l, lid0, t54, x29, t21, t55);
					x30 = R([vbslq_u32(t54[0], t56[0], x30[0])]);
				}
				let t57: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t58: R<1> = R([vandq_u32(t39[0], t57[0])]);
				if any(&t58) {
					let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t58[0], t59[0], x27[0])]);
					let t60: R<1>;
					let t61 = bits(&t58);
					if t61.count_ones() <= 2 {
						let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let mut t63 = [0u32; 16];
						let mut t64 = t61;
						while t64 != 0 {
							let j = t64.trailing_zeros() as usize;
							t64 &= t64 - 1;
							let t65 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t62[j]);
							t63[j] = t65;
						}
						t60 = core::mem::transmute::<[u32; 16], R<1>>(t63);
					} else {
						t60 = ibd061457d81b382a(l, lid0, t58, x16, x26);
					}
					x31 = t60;
					x32 = 0u32;
					let mut t66 = t58;
					loop {
						let t67: R<1>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t70 = [0u32; 16];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t69[j]);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
						} else {
							let t73 = splat64(x11 as usize as u64);
							t67 = i6b371e870e33c626(l, lid0, t66, t73, x20);
						}
						let t74 = splat(x32);
						let t75: R<1> = R([vcltq_u32(t74[0], t67[0])]);
						t66 = R([vandq_u32(t66[0], t75[0])]);
						if !any(&t66) { break; }
						let t76 = iafbd296582c260c2(l, lid0, t66, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x32);
						let t77 = splat(8u32.wrapping_mul(x32));
						let t78: R<1> = R([vaddq_u32(x31[0], t77[0])]);
						let t79 = words1(t78);
						stj_u64(t66, t76, |j| (x16 as *mut u8).add(t79[j] as usize * 1));
						let t80: R<1> = R([vandq_u32(t66[0], live[0])]);
						let t81 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t40 = R([vorrq_u32(t40[0], t58[0])]);
				}
				let t82: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				if any(&t82) {
					let t83 = splat(1u32);
					let t84: R<1> = R([vsubq_u32(x30[0], t83[0])]);
					let t85 = if1664d7d5a0a00eb(l, lid0, t82, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x25, t84, x17, x18);
					let t86: R<1> = R([vandq_u32(t82[0], t85[0])]);
					if any(&t86) {
						t40 = R([vorrq_u32(t40[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t82[0], live[0]), t40[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x26[0], t83[0])]);
						let t89 = splat(x21);
						let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
						x26 = R([vbslq_u32(t87[0], t90[0], x26[0])]);
					}
				}
				let t91: R<1> = R([vbicq_u32(vandq_u32(t39[0], live[0]), t40[0])]);
				let t92 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t93: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t94 = splat(4u32);
				let t95: R<1> = R([vmulq_u32(t94[0], x26[0])]);
				let t96 = splat(1u32);
				let t97: R<1> = R([vaddq_u32(t95[0], t96[0])]);
				let t98: R<1> = R([vmulq_u32(t94[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t99, Z1);
				let t101 = cat_w(lo(t100), hi(t100));
				let t102 = id4b06221d51aeabb(l, lid0, t93, t101, x23);
				x33 = R([vbslq_u32(t93[0], x27[0], x33[0])]);
			}
			let t103: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t103) {
				let t104 = splat(2147483647u32);
				x34 = R([vandq_u32(x25[0], t104[0])]);
				let t105 = splat(x18.wrapping_mul(8u32));
				let t106: R<1> = R([vaddq_u32(t105[0], x34[0])]);
				let t107: R<1>;
				let t108 = bits(&t103);
				if t108.count_ones() <= 2 {
					let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t106);
					let mut t110 = [0u32; 16];
					let mut t111 = t108;
					while t111 != 0 {
						let j = t111.trailing_zeros() as usize;
						t111 &= t111 - 1;
						let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t109[j]);
						t110[j] = if t112 { u32::MAX } else { 0 };
					}
					t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
				} else {
					let t113 = splat64(x14 as usize as u64);
					t107 = i34384edc517d1117(l, lid0, t103, t113, t106);
				}
				x35 = t107;
				let t114: R<1> = R([vandq_u32(t103[0], x35[0])]);
				if any(&t114) {
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], x26[0])]);
					let t117: R<1> = R([vaddq_u32(t116[0], t32[0])]);
					let t118: R<1> = R([vmulq_u32(t115[0], t117[0])]);
					let t119 = i02387bf2e69e57f8(l, lid0, t114, arg0, x11, x14, t30.as_ptr(), x15, x10);
					let t120: R<1> = R([t119[0]]);
					let t121: R<1> = R([vsubq_u32(t36[0], t120[0])]);
					let t122: R<1> = R([t118[0]]);
					let t123 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t122, Z1);
					let t124 = cat_w(lo(t123), hi(t123));
					let t125 = if5155aa0a9a14fc5(l, lid0, t114, t124, t121);
				}
				let t126: R<1> = R([vmvnq_u32(x27[0])]);
				let t127: R<1> = R([vandq_u32(t103[0], t126[0])]);
				{
					let t128 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x33 = R([vbslq_u32(t127[0], t128[0], x33[0])]);
				}
				let t129: R<1> = R([vbicq_u32(t103[0], t126[0])]);
				if any(&t129) {
					let t130 = splat(if (t30.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t131: R<1> = R([vandq_u32(x35[0], t130[0])]);
					let t132: R<1> = R([vandq_u32(t129[0], t131[0])]);
					if any(&t132) {
						x37 = i1c37aaa4f9eefb96(l, lid0, t132, arg0, x11, x12, x13, x14, t30.as_ptr(), x15, t0, x20, x36.as_mut_ptr() as *const u8, 0u32);
						let t133 = splat64(arg0 as usize as u64);
						let t134 = splat64(x14 as usize as u64);
						x38 = idb0c9aed0e57a182(l, lid0, t132, t133, t134, t30.as_ptr(), x34, x36.as_mut_ptr() as *const u8, 0u32, x37);
						let t135 = splat(0i32 as u32);
						let t136: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t135[0]))]);
						let t137: R<1> = R([vandq_u32(t132[0], t136[0])]);
						{
							let t138: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							x33 = R([vbslq_u32(t137[0], t138[0], x33[0])]);
						}
						let t139: R<1> = R([vbicq_u32(t132[0], t136[0])]);
						if any(&t139) {
							let t140: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							let t141: R<1> = R([vandq_u32(t139[0], t140[0])]);
							if any(&t141) {
								let t142: R<1> = R([vceqq_u32(x19[0], t36[0])]);
								let t143: R<1> = R([vbicq_u32(t141[0], t142[0])]);
								let mut t144: R<1> = t142;
								if any(&t143) {
									let t145 = i3e55c1767a9e4508(l, lid0, t143, arg0, x14, x16, x26, x37, x19);
									let t146: R<1> = R([vceqq_u32(t145[0], t36[0])]);
									t144 = R([vbslq_u32(t143[0], t146[0], t144[0])]);
								}
								x33 = R([vbslq_u32(t141[0], t144[0], x33[0])]);
							}
							let t147: R<1> = R([vbicq_u32(t139[0], t140[0])]);
							if any(&t147) {
								let t148 = splat(2147483648u32);
								let t149: R<1> = R([vandq_u32(x38[0], t148[0])]);
								let t150: R<1> = R([vceqq_u32(t149[0], t21[0])]);
								let t151: R<1> = R([vandq_u32(t147[0], t150[0])]);
								let mut t152: R<1> = t150;
								if any(&t151) {
									let t153: R<2>;
									let t154 = bits(&t151);
									if t154.count_ones() <= 2 {
										let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
										let mut t156 = [0u32; 32];
										let mut t157 = t154;
										while t157 != 0 {
											let j = t157.trailing_zeros() as usize;
											t157 &= t157 - 1;
											let t158 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, t30.as_ptr(), t155[j]);
											let t159: u64 = t158 as usize as u64;
											t156[j] = t159 as u32;
											t156[16 + j] = (t159 >> 32) as u32;
										}
										t153 = core::mem::transmute::<[u32; 32], R<2>>(t156);
									} else {
										let t160 = splat64(arg0 as usize as u64);
										t153 = ia11c67cc13ec0d66(l, lid0, t151, t160, t30.as_ptr(), x34);
									}
									let t161 = splat(268435455u32);
									let t162: R<1> = R([vandq_u32(x38[0], t161[0])]);
									let t163 = splat(1u32);
									let t164: R<1> = R([vsubq_u32(t162[0], t163[0])]);
									let t165: R<1>;
									let t166 = bits(&t151);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 32]>(t153);
										let t168 = core::mem::transmute::<R<1>, [u32; 16]>(t164);
										let mut t169 = [0u32; 16];
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											let t171 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t167[16 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j]);
											t169[j] = t171 as u32;
										}
										t165 = core::mem::transmute::<[u32; 16], R<1>>(t169);
									} else {
										t165 = i1c16358baa90b734(l, lid0, t151, t153, t164);
									}
									let t172: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t165[0]), vreinterpretq_s32_u32(t135[0]))]);
									t152 = R([vbslq_u32(t151[0], t172[0], t152[0])]);
								}
								x33 = R([vbslq_u32(t147[0], t152[0], x33[0])]);
							}
						}
					}
					let t173: R<1> = R([vbicq_u32(t129[0], t131[0])]);
					if any(&t173) {
						let t174: R<1> = R([vceqq_u32(x19[0], t36[0])]);
						let t175: R<1> = R([vbicq_u32(t173[0], t174[0])]);
						let mut t176: R<1> = t174;
						if any(&t175) {
							let t177: R<1>;
							let t178 = bits(&t175);
							if t178.count_ones() <= 2 {
								let t179 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t180 = [0u32; 16];
								let mut t181 = t178;
								while t181 != 0 {
									let j = t181.trailing_zeros() as usize;
									t181 &= t181 - 1;
									let t182 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t179[j]);
									t180[j] = t182;
								}
								t177 = core::mem::transmute::<[u32; 16], R<1>>(t180);
							} else {
								let t183 = splat64(x11 as usize as u64);
								t177 = i6b371e870e33c626(l, lid0, t175, t183, x20);
							}
							let t184 = i3e55c1767a9e4508(l, lid0, t175, arg0, x14, x16, x26, t177, x19);
							let t185: R<1> = R([vcneq_u32(t184[0], t36[0])]);
							let t186 = splat(0i32 as u32);
							let t187: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t186[0]))]);
							let t188: R<1> = R([vshrq_n_u32::<31>(t185[0])]);
							let t189: R<1> = R([vshrq_n_u32::<31>(t187[0])]);
							let t190: R<1> = R([vceqq_u32(t188[0], t189[0])]);
							t176 = R([vbslq_u32(t175[0], t190[0], t176[0])]);
						}
						x33 = R([vbslq_u32(t173[0], t176[0], x33[0])]);
					}
				}
			}
			let t191: R<1> = R([vmvnq_u32(x33[0])]);
			let t192: R<1> = R([vandq_u32(live[0], t191[0])]);
			{
				let t193: R<1>;
				let t194 = bits(&t192);
				if t194.count_ones() <= 2 {
					let mut t195 = [0u32; 16];
					let mut t196 = t194;
					while t196 != 0 {
						let j = t196.trailing_zeros() as usize;
						t196 &= t196 - 1;
						let t197 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t195[j] = t197;
					}
					t193 = core::mem::transmute::<[u32; 16], R<1>>(t195);
				} else {
					let t198 = splat64(x15 as usize as u64);
					t193 = i5eb6b67aede8ef98(l, lid0, t192, t198, t0, t12);
				}
				let t199 = splat(1879048191u32);
				let t200 = words1(t193);
				stj_u32(t192, t199, |j| (x15 as *mut u8).add(t200[j] as usize * 1));
			}
		}
	}
}

/// `merge_encruns_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i943fad2b84313349(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i5b8e940c3e463458(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5b8e940c3e463458(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `order_seal_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i945306a10887187f(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = 1u32;
	}
	res = t1;
	return res;
}

/// `po_term`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94764b1c7976f3d1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: u32, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 128);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 128);
	let t5 = i0b67c01057cb769c(l, lid0, live, x0, t4, x1b.wrapping_add(72u64 as usize), x1i, x2);
	let t6 = splat(x3);
	let t7 = x1b.wrapping_add(72u64 as usize);
	res = i7955e83de4aa8d16(l, lid0, live, x0, t2, t7, x1i, t5, t6, &mut (*x4));
	return res;
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i947fab59faa27d02(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i675c70e02f16f571(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = idac1e0f63776b4cc(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 1) as *mut R<1>));
	return res;
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9485cf7ab08bfcc9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i096e30986a79374c(l, lid0, live, x0, x2, 4u32);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = x3.checked_div(8u32).unwrap_or(0) == a0;
	}
	let t1: u32;
	if t0 {
		t1 = x3.checked_rem(8u32).unwrap_or(0);
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `ch_pv_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94b091a4b31f8c70(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ibb1f684c5def415d(l, lid0, t5, x0, x1, x3);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t9[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x2i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x2b.wrapping_add(36u64 as usize) as *const u8, t11, 56);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t13, 56);
		let t15 = i7d19448374910ed6(l, lid0, live, x0, x3);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 16]>(t12);
			let t20 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let t21 = core::mem::transmute::<R<2>, [u32; 32]>(t15);
			let mut t22 = [0u32; 16];
			let mut t23 = t17;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i71ccc3968c3258ec(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t16 = i8a6b70fdfd1d45aa(l, lid0, live, x1, t12, t14, t15);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `chains_aggs_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94c23c7e6c958720(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x13 = 0u32;
		x14 = 0u32;
		loop {
			if !(x14 < x12) { break; }
			x13 = x13.wrapping_add((x11.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x14)).wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned());
			let t11 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		x15 = 2560u32.wrapping_add(24u32.wrapping_mul(x12)).wrapping_add(7u32) & (!7u32);
		let t12 = i13d2d51d43a9d28e(l, lid0, live, arg5, 11u32, x15.wrapping_add(168u32.wrapping_mul(x13)) as u64);
		if !(t12) {
			return;
		}
		x16 = 0u32;
		x17 = 0u32;
		loop {
			if !(x17 < x12) { break; }
			x18 = 2560u32.wrapping_add(24u32.wrapping_mul(x17));
			(x11.wrapping_add((x18.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x16);
			x16 = x16.wrapping_add((x11.wrapping_add((x18.wrapping_add(16u32) as u64) as usize) as *const u32).read_unaligned());
			let t13 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		(x11.wrapping_add(584usize) as *mut u32).write_unaligned(x15);
		(x11.wrapping_add(588usize) as *mut u32).write_unaligned(x13);
	}
}

/// `cache_commit_commit_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94de0586fcc07480(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `kctx`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i951cd31b1ec4a04a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 16] {
	let [mut x1_8, mut x1_12] = [Z1; 2];
	let mut x1_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 16];
	let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x1_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x1_12);
	for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `cd_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95883d5f5c3defea(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(320usize) as *const u32).read_unaligned();
	return res;
}

/// `same_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95d89a4100d122b8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x5);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = shr64(x1, (4u32.wrapping_mul(x5) as u64) as u32);
		let t4: R<1> = R([t3[0]]);
		let t5 = splat(15u32);
		x6 = R([vandq_u32(t4[0], t5[0])]);
		let t6 = ib63875a79549801d(l, lid0, t0, x0b, x0i, x3, x6);
		let t7 = ib63875a79549801d(l, lid0, t0, x0b, x0i, x4, x6);
		let t8 = ne64(t6, t7);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t9[0], t10[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t11: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t12 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t13[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f18288042307b3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 312);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 312);
	let t5 = i134db8613b1ab0de(l, lid0, live, t2, t4);
	let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = R([vsubq_u32(t11[0], t13[0])]);
		let t14: R<1>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 16];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t14 = i80798cef8da89bec(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
		let t22 = ix_on(t7, t0);
		let t23 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t22, 312);
		let t24 = splat(x5.wrapping_add(1u32));
		let t25: R<1> = R([vceqq_u32(t24[0], t23[0])]);
		let t26: R<1> = R([vorrq_u32(t21[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t7[0], t26[0])]);
		if any(&t27) {
			let t28: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t27[0], t28[0], (*x3)[0])]);
			let mut t29 = Z1;
			let t30: R<1> = R([vandq_u32(t27[0], (*x3)[0])]);
			let t31: R<1> = R([vbicq_u32(t27[0], (*x3)[0])]);
			if any(&t30) {
				let t32 = ix_on(t30, t9);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34 = ix_on(t30, t9);
				let t35 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t34, 80);
				let t36: R<1>;
				let t37 = bits(&t30);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 32]>(t35);
					let mut t39 = [0u32; 16];
					let mut t40 = t37;
					while t40 != 0 {
						let j = t40.trailing_zeros() as usize;
						t40 &= t40 - 1;
						let t41 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t38[16 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8);
						t39[j] = t41;
					}
					t36 = core::mem::transmute::<[u32; 16], R<1>>(t39);
				} else {
					t36 = i802454d4e888592b(l, lid0, t30, t35);
				}
				let t42: R<1> = R([vaddq_u32(t36[0], x1[0])]);
				let t43: R<1> = R([vsubq_u32(t42[0], x6[0])]);
				let t44: R<2>;
				let t45 = bits(&t30);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let t47 = core::mem::transmute::<R<1>, [u32; 16]>(t43);
					let mut t48 = [0u32; 32];
					let mut t49 = t45;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						let t50 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t46[16 + j] as u64) << 32 | t46[j] as u64) as usize as *const u8, t47[j], 1u32);
						t48[j] = vgetq_lane_u32::<0>(t50[0]);
						t48[16 + j] = vgetq_lane_u32::<0>(t50[1]);
					}
					t44 = core::mem::transmute::<[u32; 32], R<2>>(t48);
				} else {
					let t51 = splat(1u32);
					t44 = ifcc406ae282bdf4e(l, lid0, t30, t33, t43, t51);
				}
				let t52: R<1> = R([t44[0]]);
				t29 = R([vbslq_u32(t30[0], t52[0], t29[0])]);
			}
			if any(&t31) {
				let t53 = ix_on(t31, t9);
				let t54 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t53, 80);
				let t55: R<1> = R([vaddq_u32(t54[0], x1[0])]);
				t29 = R([vbslq_u32(t31[0], t55[0], t29[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t27[0], t29[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t56 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
			for j in 0..16 { if t56[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t27[0])]);
		}
		let t57: R<1> = R([vandq_u32(t7[0], live[0])]);
		if any(&t57) {
			let t58: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t58[0])]);
			let t59 = ix_on(t57, t0);
			let t60 = ld_u64(x0b as *const u8, t59, 312);
			let t61 = ix_on(t57, t9);
			let t62 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t61, 80);
			let t63 = i134db8613b1ab0de(l, lid0, t57, t60, t62);
			let t64 = core::mem::transmute::<R<1>, [u32; 16]>(t57);
			for j in 0..16 { if t64[j] != 0 { core::ptr::copy(((t63.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t65: R<1> = R([vandq_u32(t7[0], live[0])]);
		let t66 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9606ad75b7d862fb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i81f5ffec6deb2dde(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `text_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96a065eac6d2496d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<1>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 16];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i20314e11e3ac2a15(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
		} else {
			t7 = i66030a5aa182462d(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words1(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z1;
		let t16 = words1(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19: R<1> = R([vceqq_u32(t18[0], t15[0])]);
		let t20: R<1> = R([vandq_u32(t6[0], t19[0])]);
		{
			let t21 = splat((-1i32) as u32);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t22: R<1> = R([vandq_u32(t6[0], live[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
			{
				let t28 = splat((-2i32) as u32);
				res = R([vbslq_u32(t27[0], t28[0], res[0])]);
				live = R([vbicq_u32(live[0], t27[0])]);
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
		let t35: R<1> = R([vaddq_u32(t32[0], t34[0])]);
		let t36 = words1(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38: R<1> = R([vmulq_u32(t37[0], t33[0])]);
		let t39: R<1> = R([vshlq_u32(t30[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[0], vdupq_n_u32(31)))))]);
		let t40 = splat(255u32);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `cache_sizes`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96e62f9ad7b0f2c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2 = [0u8; 16];
	let mut live = k;
	let mut res: u32 = 0;
	if any(&live) { core::ptr::write_bytes((x2.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x2.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	res = i5616f881f1d09f69(l, lid0, live, x0, x1, 0u32, x2.as_mut_ptr() as *const u8);
	return res;
}

/// `rg_read`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96f3633c2d7f7c62(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: &mut R<1>, x4: &mut R<1>) -> R<1> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x5 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x5[0], t4[0])]);
	let t6: R<1> = R([x2[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	let t8 = lda_u32(t7, live);
	let t9 = splat(5u32);
	let t10: R<1> = R([vcneq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vorrq_u32(t5[0], t10[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t11[0])]);
	let mut t13: R<1> = t11;
	if any(&t12) {
		let t14 = splat(12u32);
		let t15: R<1> = R([vaddq_u32(x2[0], t14[0])]);
		let t16: R<1> = R([t15[0]]);
		let t17 = x0 + cat_w(t16, Z1);
		let t18 = lda_u32(t17, t12);
		let t19 = splat(255u32);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		let t21: R<1>;
		let t22 = bits(&t12);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<1>, [u32; 16]>(t20);
			let mut t24 = [0u32; 16];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i0032fb816d5aa25d(l, lid0, splat(u32::MAX), t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = core::mem::transmute::<[u32; 16], R<1>>(t24);
		} else {
			t21 = i18340aa222b4db56(l, lid0, t12, t20);
		}
		let t27: R<1> = R([vmvnq_u32(t21[0])]);
		t13 = R([vbslq_u32(t12[0], t27[0], t13[0])]);
	}
	let t28: R<1> = R([vandq_u32(live[0], t13[0])]);
	{
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t28[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], t28[0])]);
	}
	if any(&live) {
		let t30 = splat(32u32);
		x6 = R([vaddq_u32(x2[0], t30[0])]);
		let t31 = splat(16u32);
		x7 = R([vaddq_u32(x6[0], t31[0])]);
		let t32: R<1> = R([x6[0]]);
		let t33 = x0 + cat_w(t32, Z1);
		let t34 = lda_u32(t33, live);
		let t35 = splat(2u32);
		let t36: R<1> = R([vceqq_u32(t34[0], t35[0])]);
		let t37 = splat(4u32);
		let t38: R<1> = R([vaddq_u32(x6[0], t37[0])]);
		let t39: R<1> = R([t38[0]]);
		let t40 = x0 + cat_w(t39, Z1);
		let t41 = lda_u32(t40, live);
		let t42 = splat(255u32);
		let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
		let t44: R<1> = R([vceqq_u32(t43[0], x5[0])]);
		x8 = R([vandq_u32(t36[0], t44[0])]);
		let t45: R<1> = R([x7[0]]);
		let t46 = x0 + cat_w(t45, Z1);
		let t47 = lda_u32(t46, live);
		let t48: R<1> = R([vceqq_u32(t47[0], t35[0])]);
		let t49: R<1> = R([vaddq_u32(x7[0], t37[0])]);
		let t50: R<1> = R([t49[0]]);
		let t51 = x0 + cat_w(t50, Z1);
		let t52 = lda_u32(t51, live);
		let t53: R<1> = R([vandq_u32(t52[0], t42[0])]);
		let t54: R<1> = R([vceqq_u32(t53[0], x5[0])]);
		x9 = R([vandq_u32(t48[0], t54[0])]);
		let t55: R<1> = R([vshrq_n_u32::<31>(x8[0])]);
		let t56: R<1> = R([vshrq_n_u32::<31>(x9[0])]);
		let t57: R<1> = R([vceqq_u32(t55[0], t56[0])]);
		let t58: R<1> = R([vandq_u32(live[0], t57[0])]);
		{
			let t59 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t58[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			let mut t60 = Z1;
			let t61: R<1> = R([vandq_u32(live[0], x8[0])]);
			let t62: R<1> = R([vbicq_u32(live[0], x8[0])]);
			{
				t60 = R([vbslq_u32(t61[0], x6[0], t60[0])]);
			}
			{
				t60 = R([vbslq_u32(t62[0], x7[0], t60[0])]);
			}
			x10 = t60;
			let mut t63 = Z1;
			let t64: R<1> = R([vandq_u32(live[0], x8[0])]);
			let t65: R<1> = R([vbicq_u32(live[0], x8[0])]);
			{
				t63 = R([vbslq_u32(t64[0], x7[0], t63[0])]);
			}
			{
				t63 = R([vbslq_u32(t65[0], x6[0], t63[0])]);
			}
			x11 = t63;
			let t66: R<1> = R([x11[0]]);
			let t67 = x0 + cat_w(t66, Z1);
			x12 = lda_u32(t67, live);
			let t68: R<1> = R([vceqq_u32(x12[0], t37[0])]);
			let t69: R<1> = R([vceqq_u32(x12[0], t9[0])]);
			let t70: R<1> = R([vorrq_u32(t68[0], t69[0])]);
			let t71: R<1> = R([vceqq_u32(x12[0], t35[0])]);
			let t72: R<1> = R([vaddq_u32(x11[0], t37[0])]);
			let t73: R<1> = R([t72[0]]);
			let t74 = x0 + cat_w(t73, Z1);
			let t75 = lda_u32(t74, live);
			let t76: R<1> = R([vandq_u32(t75[0], t42[0])]);
			let t77: R<1> = R([vcneq_u32(t76[0], x5[0])]);
			let t78: R<1> = R([vandq_u32(t71[0], t77[0])]);
			x13 = R([vorrq_u32(t70[0], t78[0])]);
			let t79: R<1> = R([vaddq_u32(x10[0], t37[0])]);
			let t80: R<1> = R([t79[0]]);
			let t81 = x0 + cat_w(t80, Z1);
			let t82 = lda_u32(t81, live);
			let t83: R<1> = R([vshlq_u32(t82[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			x14 = R([vandq_u32(t83[0], t42[0])]);
			let t84: R<1> = R([vmvnq_u32(x13[0])]);
			let t85 = splat(8u32);
			let t86: R<1> = R([vaddq_u32(x1[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = x0 + cat_w(t87, Z1);
			let t89 = lda_u32(t88, live);
			let t90: R<1> = R([vcgeq_u32(x14[0], t89[0])]);
			let t91: R<1> = R([vorrq_u32(t84[0], t90[0])]);
			let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
			{
				let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t92[0], t93[0], res[0])]);
				live = R([vbicq_u32(live[0], t92[0])]);
			}
			if any(&live) {
				let t94: R<1> = R([vmulq_u32(t37[0], x14[0])]);
				let t95: R<1> = R([vaddq_u32(t85[0], t94[0])]);
				let t96: R<1> = R([vmulq_u32(t37[0], t95[0])]);
				let t97: R<1> = R([vaddq_u32(x1[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = x0 + cat_w(t98, Z1);
				let t100 = lda_u32(t99, live);
				let t101 = splat(1u32);
				let t102: R<1> = R([vcneq_u32(t100[0], t101[0])]);
				let t103 = splat(28u32);
				let t104: R<1> = R([vaddq_u32(x1[0], t103[0])]);
				let t105: R<1> = R([t104[0]]);
				let t106 = x0 + cat_w(t105, Z1);
				let t107 = lda_u32(t106, live);
				let t108: R<1> = R([vshlq_u32(t107[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(x14[0], vdupq_n_u32(31)))))]);
				let t109: R<1> = R([vandq_u32(t108[0], t101[0])]);
				let t110 = Z1;
				let t111: R<1> = R([vcneq_u32(t109[0], t110[0])]);
				let t112: R<1> = R([vorrq_u32(t102[0], t111[0])]);
				let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
				{
					let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t113[0], t114[0], res[0])]);
					live = R([vbicq_u32(live[0], t113[0])]);
				}
				if any(&live) {
					let mut t115 = Z1;
					let t116: R<1> = R([vandq_u32(live[0], x8[0])]);
					let t117: R<1> = R([vbicq_u32(live[0], x8[0])]);
					{
						t115 = R([vbslq_u32(t116[0], t110[0], t115[0])]);
					}
					{
						t115 = R([vbslq_u32(t117[0], t101[0], t115[0])]);
					}
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t115[0], (*(core::ptr::addr_of_mut!(*x3) as *mut [R<1>; 1]))[0].0[0])]);
					(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x14[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
					let t118 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t118[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i971cc3da7f7b099a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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
pub(super) unsafe fn i9746db4fcee249a6(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

