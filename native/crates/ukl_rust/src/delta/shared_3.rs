//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_next`.
pub(super) unsafe fn i0c7a78dfb0748a75(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
	let [mut x1, mut x2, mut x3] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let mut t4: bool = (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 3u32;
			if t4 {
				t4 = (x0.wrapping_add(160usize) as *const u32).read_unaligned() != 0u32;
			}
			let t5 = splat(if t4 { u32::MAX } else { 0 });
			t3 = t3 & t5;
			if !any(&t3) { break; }
			let mut t6 = Z2;
			x1 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_sub(1u32));
			let t7 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
			x2 = t7 + x1;
			let t8 = splat(4u32);
			let t9 = t8 * x1;
			let t10 = ix_on(t3, t9);
			let t11 = ld_u32((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(176usize) as *const u64).read_unaligned() as usize as *const u8) as usize) as *const u8, t10, 1);
			let t12 = bits(&t3);
			if t12 != 0 {
			    let j = 31 - t12.leading_zeros() as usize;
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = i0bf7bf38402a93be(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17 = cne_r(t15, t16);
			let t18 = t3 & !t17;
			let mut t19: R<2> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = i1d4f132527cddc50(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = bsl_r(t18, t21, t19);
			}
			let t22 = t3 & t19;
			if any(&t22) {
				t6 = t6 | t22;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = i2b1181821b38cf49(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28 = t23 & t27;
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i665256d72dba2bc5(l, lid0, t28, t29, 1u32);
					res = bsl_r(t28, x2, res);
					live = live & !t28;
				}
				let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t23[r], live[r]), t6[r])));
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					ibb0a623198241905(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = t33 & t34;
				if !any(&t33) { break; }
				let mut t35 = Z2;
				let t36: R<2>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<2>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 8];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = regs2(t39);
					} else {
						let t42 = i78caf5aac05a73b4(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<2>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<2>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 8];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = regs2(t46);
						} else {
							let t49 = i7edaf2175777dc02(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<2>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<4>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 16];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[8 + j] = (t57 >> 32) as u32;
								}
								t51 = regs4(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i858d8ff0e83197a8(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<2> = lo(t51);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = t61 + t60;
						} else {
							t50 = splat((x0.wrapping_add(160usize) as *const u32).read_unaligned());
						}
						t43 = t50;
					}
					t36 = t43;
				}
				x3 = t36;
				let t62 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
				if any(&t33) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(160usize) as *const u32).read_unaligned().wrapping_add(1u32)); }
				let t63 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
				let t64 = clt_r(x3, t63);
				let t65 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t66 = cge_r(x3, t65);
				let t67 = t64 | t66;
				let t68 = t33 & t67;
				if any(&t68) {
					t35 = t35 | t68;
				}
				let t69: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t35[r])));
				if any(&t69) {
					let mut t70 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t71 = splat64(x0 as usize as u64);
						let t72 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t73 = i0bf7bf38402a93be(l, lid0, t69, t71, x0.wrapping_add(16usize), x3, t72);
						let t74 = splat(0i32 as u32);
						t70 = cne_r(t73, t74);
					}
					let t75 = t69 & t70;
					if any(&t75) {
						if any(&t75) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = t35 | t75;
					}
					let t76: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t69[r], live[r]), t35[r])));
					if any(&t76) {
						let t77 = splat64(x0 as usize as u64);
						let t78 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t79 = i0bf7bf38402a93be(l, lid0, t76, t77, x0.wrapping_add(16usize), x3, t78);
						let t80 = splat(0i32 as u32);
						let t81 = cne_r(t79, t80);
						let t82 = t76 & !t81;
						let mut t83: R<2> = t81;
						if any(&t82) {
							let t84 = splat64(x0 as usize as u64);
							let t85 = i1d4f132527cddc50(l, lid0, t82, t84, x0.wrapping_add(16usize), x3);
							t83 = bsl_r(t82, t85, t83);
						}
						let t86 = t76 & t83;
						if any(&t86) {
							let t87: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							i665256d72dba2bc5(l, lid0, t86, t87, 1u32);
							t35 = t35 | t86;
						}
						let t88: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t76[r], live[r]), t35[r])));
						if any(&t88) {
							let t89 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t90 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t91 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t92 = i2b1181821b38cf49(l, lid0, t88, t89, t90, t91, x0.wrapping_add(16usize), x3);
							let t93 = t88 & t92;
							if any(&t93) {
								let t94: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i665256d72dba2bc5(l, lid0, t93, t94, 1u32);
								res = bsl_r(t93, x3, res);
								live = live & !t93;
							}
							let t95: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t88[r], live[r]), t35[r])));
							if any(&t95) {
								let t96: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								ibb0a623198241905(l, lid0, t95, t96, 1u32);
							}
						}
					}
				}
				t33 = t33 & live;
			}
			let t97: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t2[r])));
			if any(&t97) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t98 = splat(4294967295u32);
					res = bsl_r(t97, t98, res);
					live = live & !t97;
				}
				let t99: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t97[r], live[r]), t2[r])));
				if any(&t99) {
					ie9c82f43d276934c(l, lid0, t99, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t100 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `house_word`.
#[inline]
pub(super) unsafe fn i0c88de8a5efaa496(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(40u32.wrapping_mul(x1)).wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `i128_of`.
pub(super) unsafe fn i0caa3a6fe68377b0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = x0;
	x1_8 = sar64(x0, 63i64 as u32);
	let mut t0 = [[0u8; 16]; 8];
	let t1 = words4(x1_0);
	let t2 = words4(x1_8);
	for j in 0..8 { (t0[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t1[8 + j] as u64) << 32 | t1[j] as u64); (t0[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_compare`.
pub(super) unsafe fn i0cb4574049686a9f(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if ((x0) == (0u32)) {
		res = x1 == x2;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1 != x2;
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 < x2;
		return res;
	}
	if ((x0) == (3u32)) {
		res = x1 <= x2;
		return res;
	}
	if ((x0) == (4u32)) {
		res = x1 > x2;
		return res;
	}
	res = x1 >= x2;
	return res;
}

/// `intern_made_hash_inner`.
pub(super) unsafe fn i0cdfeacff50db0ce(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x14 = [[0u8; 24]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ifcad5b58eb78c146(l, lid0, live, t11);
		x13 = x10.wrapping_add((x11.wrapping_add(324usize) as *const u32).read_unaligned());
		let t13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(x13);
		let t15 = i3903fbf8a47734be(l, lid0, live, x11, t13, t14, x14.as_mut_ptr() as *const u8, 0u32);
		let t16 = !t15;
		let t17 = live & t16;
		{
			live = live & !t17;
		}
		if any(&live) {
			let t18 = id5848830e09731fe(l, lid0, live, x14.as_mut_ptr() as *const u8, 0u32);
			x15 = i207dffef75481bb0(l, lid0, live, t12.as_ptr(), x14.as_mut_ptr() as *const u8, 0u32, t18);
			let t19 = splat(4294967295u32);
			let t20 = cne_r(x15, t19);
			let t21 = live & t20;
			{
				let t22 = cat_w(lo(x15), Z2);
				let t23: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x13.wrapping_mul(16u32).wrapping_add(384u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
				let t24 = words2(t23);
				stj_u64(t21, t22, |j| (x11 as *mut u8).add(t24[j] as usize * 1));
			}
		}
	}
}

/// `chains_measure_items_inner`.
pub(super) unsafe fn i0cf44a94e04f5194(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i53e43d0442c555f7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i53e43d0442c555f7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i0cfeab65699c236e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 2]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 2]))));
	return res;
}

/// `house_probe_items_n`.
#[inline]
pub(super) unsafe fn i0cff7413b5063a74(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_header_items_inner`.
pub(super) unsafe fn i0d219ae3ed7f9749(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idfc176ee4725f05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idfc176ee4725f05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ch_loc_col`.
#[inline]
pub(super) unsafe fn i0e1cf35503f2806a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `semi_group`.
pub(super) unsafe fn i0e3bd44bfd5e5339(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: *const u8, x4: *const u8, x5: *const u8, x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: bool = false;
	let mut x13: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: bool = false;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [Z2; 25];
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
	let mut t4: bool = x5 != (0u64 as u64 as usize as *const u8);
	if t4 {
		t4 = (t1.as_ptr().wrapping_add(4usize) as *const u32).read_unaligned() != 4294967295u32;
	}
	x13 = t4;
	let t5 = i08007d7c799f00d3(l, lid0, arg0, t0.as_ptr());
	let t6 = i08007d7c799f00d3(l, lid0, arg0, t1.as_ptr());
	let t7: u32;
	if x12 {
		t7 = (t5.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t7 = 0u32;
	}
	x16 = t7;
	let mut t8: bool = x2;
	if t8 {
		let mut t9: bool = x13;
		if !t9 {
			let mut t10: bool = x12;
			if t10 {
				t10 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
			}
			t9 = t10;
		}
		t8 = t9;
	}
	let t11: u32;
	if t8 {
		t11 = (t6.as_ptr().wrapping_add(16usize) as *const u32).read_unaligned();
	} else {
		t11 = 0u32;
	}
	x17 = t11;
	let mut t12: bool = x12;
	if t12 {
		t12 = x2;
	}
	let mut t13: bool = t12;
	if t13 {
		t13 = !(t5.as_ptr().wrapping_add(20usize) as *const bool).read_unaligned();
	}
	x18 = t13;
	x19 = (arg2.wrapping_add(52usize) as *const i32).read_unaligned() as u32;
	let t14 = Z2;
	x20 = t14;
	x21 = t14;
	x22 = x6;
	loop {
		let t15 = iota(x22);
		let t16 = splat(x16);
		let t17 = clt_r(t15, t16);
		if !all(&t17) { break; }
		x24 = i1c912951302053e6(l, lid0, splat(u32::MAX), arg0, t5.as_ptr(), t15);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x24, t18);
		let mut t20: R<2> = t19;
		if any(&t19) {
			let t21 = ic73474e4657b3611(l, lid0, t19, arg0, arg2, x2, x24, &mut x23);
			let t22 = splat(0i32 as u32);
			let t23 = cne_r(t21, t22);
			t20 = bsl_r(t19, t23, t20);
		}
		let mut t24 = Z2;
		let t25 = !t20;
		{
			let t26 = splat(1u32);
			t24 = bsl_r(t20, t26, t24);
		}
		{
			t24 = bsl_r(t25, t14, t24);
		}
		x20 = x20 + t24;
		x22 = x22.wrapping_add(x7);
	}
	let mut t27 = live;
	loop {
		let t28 = iota(x22);
		let t29 = splat(x16);
		let t30 = clt_r(t28, t29);
		t27 = t27 & t30;
		if !any(&t27) { break; }
		x24 = i1c912951302053e6(l, lid0, t27, arg0, t5.as_ptr(), t28);
		let t31 = splat(4294967295u32);
		let t32 = cne_r(x24, t31);
		let t33 = t27 & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = ic73474e4657b3611(l, lid0, t33, arg0, arg2, x2, x24, &mut x23);
			let t36 = splat(0i32 as u32);
			let t37 = cne_r(t35, t36);
			t34 = bsl_r(t33, t37, t34);
		}
		let mut t38 = Z2;
		let t39 = t27 & t34;
		let t40 = t27 & !t34;
		{
			let t41 = splat(1u32);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, t14, t38);
		}
		let t42 = x20 + t38;
		x20 = bsl_r(t27, t42, x20);
		let t43 = t27 & live;
		x22 = x22.wrapping_add(x7);
	}
	let t44 = iota(x6);
	x25 = t44;
	let mut t45 = live;
	loop {
		let t46 = splat(x17);
		let t47 = clt_r(x25, t46);
		t45 = t45 & t47;
		if !any(&t45) { break; }
		let mut t48 = Z2;
		let t49 = t6.as_ptr();
		let t50 = t1.as_ptr();
		let t51 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x27 = ic7eca635155cae29(l, lid0, t45, arg0, t49, t50, t51, x25, &mut x26);
		let t52 = splat(0i32 as u32);
		let t53 = ceq_r(x27, t52);
		let t54 = t45 & t53;
		if any(&t54) {
			t48 = t48 | t54;
		}
		let t55: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t45[r], live[r]), t48[r])));
		if any(&t55) {
			let t56: u32;
			if x13 {
				t56 = 1u32;
			} else {
				t56 = 0u32;
			}
			let t57 = splat(t56);
			let t58 = x21 + t57;
			x21 = bsl_r(t55, t58, x21);
			if x18 {
				let t59 = icfa5798d7441272b(l, lid0, t55, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x26, t52, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
				let t60 = x20 + t59;
				x20 = bsl_r(t55, t60, x20);
			}
		}
		let t61 = t45 & live;
		let t62 = splat(x7);
		let t63 = x25 + t62;
		x25 = bsl_r(t61, t63, x25);
	}
	let t64 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t64);
	let t65 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t65);
	if (((x6) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 7))) {
	} else {
		let t66 = ceq_r(t44, t14);
		let t67 = live & t66;
		{
			let t68: R<2>;
			if x12 {
				let t69 = splat64(x3 as usize as u64);
				t68 = ifdd8b38b53c3bef1(l, lid0, t67, t69, x20);
			} else {
				t68 = splat(4294967295u32);
			}
			let t70 = bits(&t67);
			if t70 != 0 {
			    let j = 31 - t70.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t68)[j]);
			}
			let t71: R<2>;
			if x13 {
				let t72 = splat64(x5 as usize as u64);
				t71 = ifdd8b38b53c3bef1(l, lid0, t67, t72, x21);
			} else {
				t71 = splat(4294967295u32);
			}
			let t73 = bits(&t67);
			if t73 != 0 {
			    let j = 31 - t73.leading_zeros() as usize;
			    (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t71)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t14;
	x31 = t14;
	x32 = t14;
	x33 = 0u32;
	loop {
		if !(x33 < x16) { break; }
		x34 = x6.wrapping_add(x33);
		let t74 = splat(4294967295u32);
		x35 = t74;
		let t75 = iota(x34);
		let t76 = splat(x16);
		let t77 = clt_r(t75, t76);
		let mut t78 = Z2;
		let t79 = !t77;
		if any(&t77) {
			let t80 = i1c912951302053e6(l, lid0, t77, arg0, t5.as_ptr(), t75);
			t78 = bsl_r(t77, t80, t78);
		}
		{
			t78 = bsl_r(t79, t74, t78);
		}
		x36 = t78;
		let t81 = cne_r(x36, t74);
		let mut t82 = Z2;
		let t83 = !t81;
		if any(&t81) {
			let t84 = ic73474e4657b3611(l, lid0, t81, arg0, arg2, x2, x36, &mut x35);
			t82 = bsl_r(t81, t84, t82);
		}
		{
			let t85 = splat(0i32 as u32);
			t82 = bsl_r(t83, t85, t82);
		}
		x37 = t82;
		let t86 = splat(0i32 as u32);
		let t87 = cne_r(x37, t86);
		let mut t88 = Z2;
		let t89 = !t87;
		{
			let t90 = splat(1u32);
			t88 = bsl_r(t87, t90, t88);
		}
		{
			t88 = bsl_r(t89, t14, t88);
		}
		let t91 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t88, x6, x7, arg8);
		let t92 = iota(0u32);
		x38_0 = ld_u32((t91.as_ptr() as *const u8) as *const u8, t92, 8);
		x38_4 = ld_u32((t91.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t93 = cne_r(x37, t86);
		let t94 = splat(x19);
		let t95 = ceq_r(x37, t94);
		let t96 = t93 & t95;
		let mut t97 = Z2;
		let t98 = !t96;
		{
			let t99 = splat(1u32);
			t97 = bsl_r(t96, t99, t97);
		}
		{
			t97 = bsl_r(t98, t14, t97);
		}
		let t100 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t97, x6, x7, arg8);
		x39_0 = ld_u32((t100.as_ptr() as *const u8) as *const u8, t92, 8);
		x39_4 = ld_u32((t100.as_ptr() as *const u8).wrapping_add(4) as *const u8, t92, 8);
		let t101 = cne_r(x37, t86);
		let t102 = splat(if x28 != 4294967295u32 { u32::MAX } else { 0 });
		let t103 = t101 & t102;
		if any(&t103) {
			x40 = 0u32;
			loop {
				if !(x40 < (arg2.wrapping_add(32usize) as *const u32).read_unaligned()) { break; }
				let t104 = splat(x28);
				let t105 = t104 + x30;
				let t106 = t105 + x38_0;
				let t107 = splat64(arg0 as usize as u64);
				let t108 = splat(x40);
				let t109 = ib22974c45b223b2c(l, lid0, t103, t107, x35, x36, t108);
				let t110 = bits(&t103);
				if t110.count_ones() <= 2 {
					let t111 = words2(t106);
					let t112 = words4(t109);
					let mut t113 = t110;
					while t113 != 0 {
						let j = t113.trailing_zeros() as usize;
						t113 &= t113 - 1;
						ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x3, t111[j], x40, ((t112[8 + j] as u64) << 32 | t112[j] as u64) as i64);
					}
				} else {
					let t114 = splat64(x3 as usize as u64);
					let t115 = splat(x40);
					i82f47eb9807485e2(l, lid0, t103, t114, t106, t115, t109);
				}
				let t116 = x40;
				x40 = x40.wrapping_add(1u32);
			}
			let t117 = splat(x28);
			let t118 = t117 + x30;
			let t119 = t118 + x38_0;
			let t120 = splat64(x3 as usize as u64);
			ic32ca02fe5bc3792(l, lid0, t103, t120, t119, x37);
		}
		let t121 = cne_r(x37, t86);
		let t122 = splat(x19);
		let t123 = ceq_r(x37, t122);
		let t124 = t121 & t123;
		if any(&t124) {
			let t125 = x31 + x39_0;
			let t126 = splat64(arg0 as usize as u64);
			let t127 = splat((arg2.wrapping_add(40usize) as *const u32).read_unaligned());
			let t128 = ib22974c45b223b2c(l, lid0, t124, t126, x35, x36, t127);
			let t129 = bits(&t124);
			if t129.count_ones() <= 2 {
				let t130 = words2(t125);
				let t131 = words4(t128);
				let mut t132 = t129;
				while t132 != 0 {
					let j = t132.trailing_zeros() as usize;
					t132 &= t132 - 1;
					i48e67b186993ebd1(l, lid0, splat(u32::MAX), x4, t130[j], ((t131[8 + j] as u64) << 32 | t131[j] as u64) as i64);
				}
			} else {
				i4ffaa5eee5fc2c74(l, lid0, t124, x4, t125, t128);
			}
		}
		x30 = x30 + x38_4;
		x31 = x31 + x39_4;
		x33 = x33.wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		if !(x41 < x17) { break; }
		x42 = splat64(0i64 as u64);
		let t133 = iota(x6.wrapping_add(x41));
		let t134 = splat(u32::MAX);
		let t135 = t6.as_ptr();
		let t136 = t1.as_ptr();
		let t137 = (arg2.wrapping_add(44usize) as *const u32).read_unaligned();
		x43 = ic7eca635155cae29(l, lid0, t134, arg0, t135, t136, t137, t133, &mut x42);
		let t138 = splat(1i32 as u32);
		let t139 = ceq_r(x43, t138);
		let t140: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t139[r])));
		let t141 = splat(if (arg2.wrapping_add(48usize) as *const u32).read_unaligned() != 0u32 { 1 } else { 0 });
		let t142 = cne_r(t140, t141);
		let mut t143 = Z2;
		let t144 = !t142;
		{
			t143 = bsl_r(t142, t138, t143);
		}
		{
			let t145 = splat((-1i32) as u32);
			t143 = bsl_r(t144, t145, t143);
		}
		x44 = t143;
		let t146 = splat(0i32 as u32);
		let t147 = cne_r(x43, t146);
		let t148: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x18 { u32::MAX } else { 0 }), t147[r])));
		let mut t149 = Z2;
		let t150 = !t148;
		if any(&t148) {
			let t151 = i547e5245434e6fdd(l, lid0, t148, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, 0u64 as u64 as usize as *const u8, t14, 0u64 as u64 as usize as *const u8, t14, x19);
			t149 = bsl_r(t148, t151, t149);
		}
		{
			t149 = bsl_r(t150, t14, t149);
		}
		x45 = t149;
		let t152 = cne_r(x43, t146);
		let t153: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t152[r])));
		let mut t154 = Z2;
		let t155 = !t153;
		{
			let t156 = splat(1u32);
			t154 = bsl_r(t153, t156, t154);
		}
		{
			t154 = bsl_r(t155, t14, t154);
		}
		let t157 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t154, x6, x7, arg8);
		let t158 = iota(0u32);
		x46_0 = ld_u32((t157.as_ptr() as *const u8) as *const u8, t158, 8);
		x46_4 = ld_u32((t157.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t159 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t159.as_ptr() as *const u8) as *const u8, t158, 8);
		x47_4 = ld_u32((t159.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t160 = splat(x19);
		let t161 = ceq_r(x44, t160);
		let mut t162 = Z2;
		let t163 = !t161;
		{
			t162 = bsl_r(t161, x45, t162);
		}
		{
			t162 = bsl_r(t163, t14, t162);
		}
		let t164 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t162, x6, x7, arg8);
		x48_0 = ld_u32((t164.as_ptr() as *const u8) as *const u8, t158, 8);
		x48_4 = ld_u32((t164.as_ptr() as *const u8).wrapping_add(4) as *const u8, t158, 8);
		let t165 = cne_r(x43, t146);
		let t166: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 { u32::MAX } else { 0 }), t165[r])));
		let t167 = splat(if x29 != 4294967295u32 { u32::MAX } else { 0 });
		let t168 = t166 & t167;
		{
			let t169 = splat(x29);
			let t170 = t169 + x32;
			let t171 = t170 + x46_0;
			let t172 = bits(&t168);
			if t172.count_ones() <= 2 {
				let t173 = words2(t171);
				let t174 = words4(x42);
				let mut t175 = t172;
				while t175 != 0 {
					let j = t175.trailing_zeros() as usize;
					t175 &= t175 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x5, t173[j], 0u32, ((t174[8 + j] as u64) << 32 | t174[j] as u64) as i64);
				}
			} else {
				let t176 = splat64(x5 as usize as u64);
				i82f47eb9807485e2(l, lid0, t168, t176, t171, t14, x42);
			}
			let t177 = splat(x29);
			let t178 = t177 + x32;
			let t179 = t178 + x46_0;
			let t180 = splat64(x5 as usize as u64);
			ic32ca02fe5bc3792(l, lid0, t168, t180, t179, x43);
		}
		let t181 = cne_r(x45, t14);
		if any(&t181) {
			let t182: *const u8;
			if ((x28) != (4294967295u32)) {
				t182 = x3;
			} else {
				t182 = 0u64 as u64 as usize as *const u8;
			}
			let t183 = splat(x28);
			let t184 = t183 + x30;
			let t185 = t184 + x47_0;
			let t186 = x31 + x48_0;
			let t187 = i547e5245434e6fdd(l, lid0, t181, arg0, t0.as_ptr(), (arg2.wrapping_add(40usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32usize) as *const u32).read_unaligned(), x42, x44, t182, t185, x4, t186, x19);
		}
		x32 = x32 + x46_4;
		x30 = x30 + x47_4;
		x31 = x31 + x48_4;
		x41 = x41.wrapping_add(x7);
	}
	i33c4e8cd5e2c45f5(l, lid0, splat(u32::MAX));
	let t188 = i907c2facb54ef97c(l, lid0, x4, x31, x6, x7, arg8);
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0e61047c43d6bf21(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<4>;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z4;
		let t4 = !x3;
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `ch_view_of`.
pub(super) unsafe fn i0eb8d705886288cd(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i2d811dd0d40d6ed8(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = i513bcf6c9d7ca284(l, lid0, live, x3);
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

/// `rg_ranges`.
#[inline]
pub(super) unsafe fn i0ef2788898beeb2c(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 >= 2u32;
	if t0 {
		t0 = x0 <= 5u32;
	}
	res = t0;
	return res;
}

/// `st_side`.
#[inline]
pub(super) unsafe fn i0f1bf1c1546fc93c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `sk_byte`.
pub(super) unsafe fn i0f21845251b93e01(l: &Launch, lid0: u32, x0: *const u8) -> u8 {
	let mut live = splat(u32::MAX);
	let mut res: u8 = 0;
	if (((x0.wrapping_add(8usize) as *const u32).read_unaligned()) >= ((x0.wrapping_add(12usize) as *const u32).read_unaligned())) {
		(x0.wrapping_add(16usize) as *mut bool).write_unaligned(0i32 != 0);
		res = 0u8;
		return res;
	}
	let t0 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	(x0.wrapping_add(8usize) as *mut u32).write_unaligned((x0.wrapping_add(8usize) as *const u32).read_unaligned().wrapping_add(1u32));
	res = ((x0 as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned();
	return res;
}

/// `consolidate_encplan_inner`.
pub(super) unsafe fn i0f2a83f1c0567395(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = i5530df9743aa1ba0(l, lid0, live, t13.as_ptr());
		let t16 = i7f6576c8cc8f6078(l, lid0, live, t14, t11.as_ptr(), t15);
		let t17 = i58ebfb7a7ad898be(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, t16.as_ptr());
		ic9107c25d8cd3ed5(l, lid0, live, t17.as_ptr(), x13, arg5);
	}
}

/// `docs_module`.
pub(super) unsafe fn i0f38248479890c42(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i0f499d605d2cc203(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z2;
		let t0 = iota(x4);
		x9 = i24f139d26e4ebc99(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = words2(x7_0);
		let t3 = words2(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i6febb20068fdc779(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x10)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<2>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z2;
				let t19 = words2(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z2;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i6febb20068fdc779(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = id32fa7f0a36c2bff(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = id32fa7f0a36c2bff(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z2;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i07563fa947a53de0(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i07563fa947a53de0(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = words2(x7_0);
	let t34 = words2(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `merge_stats_items_inner`.
pub(super) unsafe fn i0f56db7a35b7d8b7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i895478b2d0236b90(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i895478b2d0236b90(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_form`.
pub(super) unsafe fn i0f612c864f074189(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res = Z4;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	let t0 = Z2;
	let t1 = ceq_r(x0, t0);
	let t2 = live & t1;
	{
		res = bsl_w(t2, x1, res);
		live = live & !t2;
	}
	if any(&live) {
		let t3 = splat(1u32);
		let t4 = ceq_r(x0, t3);
		let t5 = live & t4;
		{
			let t6 = sar64(x1, 18i64 as u32);
			res = bsl_w(t5, t6, res);
			live = live & !t5;
		}
		if any(&live) {
			let t7 = splat(2u32);
			let t8 = ceq_r(x0, t7);
			let t9 = live & t8;
			{
				let t10 = x1 & splat64(x3 as u64);
				res = bsl_w(t9, t10, res);
				live = live & !t9;
			}
			if any(&live) {
				let t11 = splat(3u32);
				let t12 = ceq_r(x0, t11);
				let t13 = live & t12;
				{
					let t14 = x1 - x2;
					res = bsl_w(t13, t14, res);
					live = live & !t13;
				}
				if any(&live) {
					let t15 = splat(4u32);
					let t16 = ceq_r(x0, t15);
					let t17 = live & t16;
					{
						let t18 = sar64(x1, 18i64 as u32);
						let t19 = sar64(x2, 18i64 as u32);
						let t20 = t18 - t19;
						res = bsl_w(t17, t20, res);
						live = live & !t17;
					}
					if any(&live) {
						let t21 = x1 & splat64(x3 as u64);
						let t22 = x2 & splat64(x3 as u64);
						let t23 = t21 - t22;
						res = bsl_w(live, t23, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `order_open_inner`.
pub(super) unsafe fn i0f63eadfbd5d9e42(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [0u8; 144];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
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
		let t11 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t11.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ie2d6c786589e560b(l, lid0, live, x12);
		let t13: u64 = ((x11.as_mut_ptr() as *const u8).wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned())).wrapping_add(t12) as u64;
		let t14 = i8e0c80718530827d(l, lid0, live, arg5, 1u32, t13);
		if !(t14) {
			return;
		}
		if26a2df008cf06ca(l, lid0, live, x12);
		let t15 = i8ad9f81663debd9f(l, lid0, live, arg0, arg1, arg2);
		if any(&live) { core::ptr::copy(t15.as_ptr(), (x11.as_mut_ptr() as *const u8) as *mut u8, 144); }
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(104usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
		x13 = 0u32;
		loop {
			if !(x13 < 4u32) { break; }
			(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned() as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x13) as u64) as usize) as *mut u16).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(80usize).wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16);
			let t16 = x13;
			x13 = x13.wrapping_add(1u32);
		}
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(108usize) as *const u32).read_unaligned());
		(x12.wrapping_add((((x11.as_mut_ptr() as *const u8).wrapping_add(116usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(((x11.as_mut_ptr() as *const u8).wrapping_add(112usize) as *const u32).read_unaligned());
		i3493ef7f7b80f384(l, lid0, live, x12, ((x11.as_mut_ptr() as *const u8).wrapping_add(128usize) as *const u32).read_unaligned());
	}
}

/// `part_of`.
pub(super) unsafe fn i0f6d88e9c69bd92b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = if5224915e3df1664(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i0f7d46afe00846ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_crows`.
pub(super) unsafe fn i0fa3f854973ec0ad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(2u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(384u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	x2 = cat_w(lo(t8), Z2);
	let t9 = t0 * x1;
	let t10 = splat(1u32);
	let t11 = t9 + t10;
	let t12 = t0 * t11;
	let t13 = t5 + t12;
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = sx64(t15);
	x3 = x2 + t16;
	let t17 = eq64(x2, x3);
	let t18 = live & t17;
	{
		let t19 = Z2;
		res = bsl_r(t18, t19, res);
		live = live & !t18;
	}
	if any(&live) {
		let t20 = lt64s(splat64(0i64 as u64), x2);
		let mut t21 = Z2;
		let t22 = live & t20;
		let t23 = live & !t20;
		{
			t21 = bsl_r(t22, t10, t21);
		}
		{
			let t24 = Z2;
			t21 = bsl_r(t23, t24, t21);
		}
		let t25 = lt64s(splat64(0i64 as u64), x3);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t10, t26);
		}
		{
			let t29 = Z2;
			t26 = bsl_r(t28, t29, t26);
		}
		let t30 = t21 + t26;
		res = bsl_r(live, t30, res);
		live = live & !live;
	}
	res
}

/// `atoms_find`.
pub(super) unsafe fn i0fe92a222daf68b8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7 = t6 * x8;
		let t8 = splat(x6);
		let t9 = t8 + t7;
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z2;
		let t12 = ceq_r(x9, t11);
		let t13 = t4 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t4 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = x9 - t16;
			let t17 = t6 * x8;
			let t18 = splat(x6);
			let t19 = t18 + t17;
			let t20 = splat(4u32);
			let t21 = t19 + t20;
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24 = ceq_r(t23, x7);
			let t25 = splat(x3);
			let t26 = cge_r(x10, t25);
			let t27 = t24 & t26;
			let t28 = splat(x4);
			let t29 = clt_r(x10, t28);
			let t30 = t27 & t29;
			let t31 = t15 & t30;
			let mut t32: R<2> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34 = x10 - t33;
				let t35: R<2>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = words2(t34);
					let mut t38 = [0u32; 8];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = i2bde88909a74ba64(l, lid0, splat(u32::MAX), x0, t37[j], (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(32)));
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = regs2(t38);
				} else {
					t35 = ie83aca704b3666ee(l, lid0, t31, x0, t34, x1b, x1i);
				}
				t32 = bsl_r(t31, t35, t32);
			}
			let t41 = t15 & t32;
			{
				res = bsl_r(t41, x10, res);
				live = live & !t41;
			}
		}
		let t42 = t4 & live;
		let t43 = splat(1u32);
		let t44 = x8 + t43;
		let t45 = splat(x5);
		x8 = t44 & t45;
		t4 = t4 & live;
	}
	res
}

/// `cache_open_open_items_inner`.
pub(super) unsafe fn i101ef8ad5f21ff8d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i36c058eb18e83913(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i36c058eb18e83913(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ix_ordered`.
pub(super) unsafe fn i102e6ccedea24673(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2363d4b5ee35b12f(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2 = t0 + t1;
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z2;
	res = cne_r(t4, t5);
	return res;
}

/// `ukl_atomic_add`.
pub(super) unsafe fn i10f8f4ce6b9f29da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..2 { vst1q_u32(t0.as_mut_ptr().add(4 * r), live[r]); }
	let mut t1 = [0u32; 8];
	let mut t2 = 0u32;
	for j in 0..8 { t1[j] = t2; t2 += t0[j] & 1; }
	let t3: R<2> = R([vld1q_u32(t1.as_ptr().add(0)), vld1q_u32(t1.as_ptr().add(4))]);
	let t4 = AtomicU32::from_ptr(x0 as *mut u32).fetch_add(x1.wrapping_mul(t2), Relaxed);
	res = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(t4), t3[r], vdupq_n_u32(x1))));
	return res;
}

/// `ch_negates_own`.
pub(super) unsafe fn i1122107bf5d953fa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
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
	x4 = idf71b49ab0a8f5b6(l, lid0, live, x0, x2, x3);
	x5 = (x0.wrapping_add((x2.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x3)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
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
				t3 = ib05eb4f465f8111c(l, lid0, live, x0, x1, x2, x9, x4);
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

/// `k0_text`.
#[inline]
pub(super) unsafe fn i1191676f798a88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i39548da37fca9810(l, lid0, live, x0, x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `own_live`.
pub(super) unsafe fn i11abd51d7b2cff34(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i57721dfc3661c2af(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = i140d7771e535e429(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ief9a5e5d927dcf60(l, lid0, t4, x0, x6);
			let t7 = i228528ab759e2ea7(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `xt_full`.
pub(super) unsafe fn i11b64f7c5f571f7b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: *const u8, x6: R<2>, x7: R<2>, x8: R<2>, x9: R<2>, x10: R<2>, x11: R<2>) -> [u8; 120] {
	let mut x12 = [0u8; 120];
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = words4(x1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = words4(x2);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); }
	let t6 = words4(x3);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	let t8 = bits(&live);
	if t8 != 0 {
	    let j = 31 - t8.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(words2(x4)[j]);
	}
	if any(&live) { core::ptr::copy(x5, (x12.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 56); }
	let t9 = bits(&live);
	if t9 != 0 {
	    let j = 31 - t9.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(words2(x6)[j]);
	}
	let t10 = bits(&live);
	if t10 != 0 {
	    let j = 31 - t10.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(words2(x7)[j]);
	}
	let t11 = bits(&live);
	if t11 != 0 {
	    let j = 31 - t11.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(words2(x8)[j]);
	}
	let t12 = bits(&live);
	if t12 != 0 {
	    let j = 31 - t12.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(words2(x9)[j]);
	}
	let t13 = bits(&live);
	if t13 != 0 {
	    let j = 31 - t13.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(words2(x10)[j]);
	}
	let t14 = bits(&live);
	if t14 != 0 {
	    let j = 31 - t14.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(words2(x11)[j]);
	}
	res = ((x12.as_mut_ptr() as *const u8) as *const [u8; 120]).read_unaligned();
	return res;
}

/// `wave_map_write_items_n`.
#[inline]
pub(super) unsafe fn i11d50d86c899ec10(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ib088d4c63183690b(l, lid0, live, t0);
	return res;
}

/// `chains_aggs_items_n`.
#[inline]
pub(super) unsafe fn i11fed967f1e130ac(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_of`.
pub(super) unsafe fn i120d37b0b793a85f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 80] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x2 = [0u8; 80];
	let mut live = k;
	let mut res: [u8; 80] = [0u8; 80];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x1);
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x1.wrapping_add((t0 as u64) as usize));
	((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t1 = i8011cc25480912c7(l, lid0, live, x1, a0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned((t1.as_ptr().wrapping_add(60usize) as *const u32).read_unaligned());
	((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut bool).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32);
	if any(&live) { core::ptr::copy(x0, (x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u8, 48); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 80]).read_unaligned();
	return res;
}

/// `ch_pv_head_agg`.
pub(super) unsafe fn i120fd7bd47484a35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 56);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = words2(t9);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x0, t12[j], 4u32);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat64(x0 as usize as u64);
			t10 = i1d6107b802806e0e(l, lid0, t6, t16, t9, 4u32);
		}
		let t17: R<2> = R(core::array::from_fn(|r| vshlq_u32(t10[r], vdupq_n_s32((25u32 & 31) as i32))));
		t5 = bsl_r(t6, t17, t5);
	}
	{
		let t18 = Z2;
		t5 = bsl_r(t7, t18, t5);
	}
	res = t5;
	return res;
}

/// `clif_rel_group`.
pub(super) unsafe fn i121ee0d20bc50bf1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: u32, x3: R<4>) -> R<4> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let [mut x6, mut x7, mut x9, mut x10, mut x13, mut x14, mut x17, mut x19, mut x22, mut x23, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x8, mut x18, mut x35, mut x36, mut x37, mut x38, mut x39] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = splat64(0u64);
	x4 = x1;
	x5 = x2;
	x6 = lo(x3);
	let t1 = x0 + splat64(x4.wrapping_add(112u32) as u64);
	x9 = lda_u32(t1, live);
	x10 = x9;
	x11 = x4.wrapping_add(112u32);
	x12 = x11 & (18446744073709551608u64 as u32);
	let t2 = splat(8u32);
	x13 = x10 * t2;
	let t3 = splat(x12);
	x14 = t3 + x13;
	x15 = x5;
	x16 = x15.wrapping_mul(120u32);
	let t4 = splat(x16);
	x7 = x14 + t4;
	let t5 = splat(36u32);
	let t6 = x7 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	x17 = lda_u32(t8, live);
	x18 = cat_w(lo(x17), Z2);
	let t9 = eq64(x18, splat64(0u64));
	x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = splat(0i32 as u32);
	let t11 = cne_r(x19, t10);
	let t12 = live & t11;
	{
		x20 = 0u64;
		x21 = x20;
		let t13 = splat64(x21);
		x8 = bsl_w(t12, t13, x8);
	}
	let t14 = live & !t11;
	{
		let t15 = splat(24u32);
		let t16 = x7 + t15;
		let t17: R<2> = lo(t16);
		let t18 = x0 + cat_w(t17, Z2);
		x22 = lda_u32(t18, t14);
		x23 = x6 & x22;
		let t19 = splat(32u32);
		let t20 = x7 + t19;
		let t21: R<2> = lo(t20);
		let t22 = x0 + cat_w(t21, Z2);
		x24 = lda_u32(t22, t14);
		x25 = x24;
		x26 = x7 + t19;
		let t23 = splat(18446744073709551612u64 as u32);
		x27 = x26 & t23;
		let t24 = splat(4u32);
		x28 = x25 * t24;
		x29 = x27 + x28;
		let t25: R<2>;
		if ((2u32) < (32u32)) {
			t25 = R(core::array::from_fn(|r| vshlq_u32(x23[r], vdupq_n_s32((2u32 & 31) as i32))));
		} else {
			t25 = t0;
		}
		x30 = t25;
		x31 = x29 + x30;
		let t26: R<2> = lo(x31);
		let t27 = x0 + cat_w(t26, Z2);
		x32 = lda_u32(t27, t14);
		let t28 = x31 + t24;
		let t29: R<2> = lo(t28);
		let t30 = x0 + cat_w(t29, Z2);
		x33 = lda_u32(t30, t14);
		x34 = x33 - x32;
		x35 = cat_w(lo(x32), Z2);
		x36 = shl64(x35, 32u64 as u32);
		x37 = cat_w(lo(x34), Z2);
		x38 = x36 | x37;
		x39 = x38;
		x8 = bsl_w(t14, x39, x8);
	}
	res = x8;
	return res;
}

/// `wv_outputs`.
pub(super) unsafe fn i12301d13c363053e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z2; 10];
	let [mut x15, mut x18, mut x23] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t2 = i9bf1d2051ef4eca5(l, lid0, live, t1);
	let t3 = live & t2;
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5 = t3 & t4;
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = words4(x11);
				let t8 = words2(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z2;
				i3256699002eb6545(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = bsl_r(t3, t15, res);
		live = live & !t3;
	}
	if any(&live) {
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = regs2(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z2;
			t16 = i3440cf059c1b5924(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = words2(t25);
			let mut t29 = [0u32; 8];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = ib7c12dc98e9d51e0(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			t26 = i4d09d2c046d1e3a3(l, lid0, live, x1, t25);
		}
		let t32 = Z2;
		let t33 = cne_r(t26, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = splat64(x4 as usize as u64);
			let t36 = iota(x8);
			let t37 = ic62722e6e7455203(l, lid0, t34, arg0, x1, t35, x7, t36, x6);
			let t38 = ifd5fa91b898ec1b6(l, lid0, t34, t37.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t34, t38, res);
			live = live & !t34;
		}
		if any(&live) {
			let t39: R<2>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let mut t41 = [0u32; 8];
				let mut t42 = t40;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t41[j] = t43;
				}
				t39 = regs2(t41);
			} else {
				let t44 = splat64(x7 as usize as u64);
				let t45 = iota(x8);
				let t46 = splat(1u32);
				t39 = i3440cf059c1b5924(l, lid0, live, t44, t45, t46);
			}
			let t47 = ix_on(live, t39);
			x13 = ld_u32(x7 as *const u8, t47, 1);
			let t48 = ia258e27c05138de0(l, lid0, live, arg0, x2, x13, x3, a0);
			let t49: R<4>;
			let t50 = bits(&live);
			if t50.count_ones() <= 2 {
				let t51 = words2(x13);
				let mut t52 = [0u32; 16];
				let mut t53 = t50;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t49 = regs4(t52);
			} else {
				t49 = i0f38248479890c42(l, lid0, live, x2, x13);
			}
			x15 = t49;
			x16 = t32;
			let mut t56: bool = x10 == 1u32;
			if !t56 {
				t56 = x10 == 2u32;
			}
			if t56 {
				let t57: R<2>;
				let t58 = bits(&live);
				if t58.count_ones() <= 2 {
					let t59 = words2(x9);
					let mut t60 = [0u32; 8];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t59[j]);
						t60[j] = t62;
					}
					t57 = regs2(t60);
				} else {
					let t63 = splat64(x1 as usize as u64);
					t57 = ic0feac778f5355a9(l, lid0, live, t63, x9);
				}
				x17 = t57;
				let t64: R<4>;
				let t65 = bits(&live);
				if t65.count_ones() <= 2 {
					let t66 = words4(x15);
					let t67 = words2(x9);
					let mut t68 = [0u32; 16];
					let mut t69 = t65;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t71 = iab37585f4d2a8a50(l, lid0, x1, t70, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t67[j]);
						t68[j] = vgetq_lane_u32::<0>(t71[0]);
						t68[8 + j] = vgetq_lane_u32::<0>(t71[2]);
					}
					t64 = regs4(t68);
				} else {
					let t72 = iota(0u32);
					let t73: R<2> = R(core::array::from_fn(|r| vmulq_u32(t72[r], vdupq_n_u32(176))));
					let t74: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t72[r], vdupq_n_u32(176))));
					let t75 = cat_w(lo(t73), lo(t74));
					let t76 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t75;
					let t77 = cat_w(lo(t76), hi(t76));
					t64 = iedff24ba38c1eb37(l, lid0, live, x1, t77, x15, x7, x8, x9);
				}
				x18 = t64;
				x19 = lo(x18);
				let t78 = shr64(x18, 32u64 as u32);
				x20 = lo(t78);
				let t79: R<2>;
				let t80 = bits(&live);
				if t80.count_ones() <= 2 {
					let t81 = words2(x20);
					let t82 = words2(x19);
					let mut t83 = [0u32; 8];
					let mut t84 = t80;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
						let t86 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t85, t81[j], t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t86[0]);
					}
					t79 = regs2(t83);
				} else {
					t79 = i52ad3dd8484a4ae0(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x20, x19);
				}
				x21 = t79;
				let mut t87 = live;
				loop {
					let t88 = splat(4294967295u32);
					let t89 = cne_r(x21, t88);
					t87 = t87 & t89;
					if !any(&t87) { break; }
					let t90: R<2>;
					let t91 = bits(&t87);
					if t91.count_ones() <= 2 {
						let t92 = words4(x15);
						let t93 = words2(x9);
						let t94 = words2(x21);
						let mut t95 = [0u32; 8];
						let mut t96 = t91;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t98 = i3436406f2d22c45b(l, lid0, x1, t97, ((t92[8 + j] as u64) << 32 | t92[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t93[j], t94[j]);
							t95[j] = vgetq_lane_u32::<0>(t98[0]);
						}
						t90 = regs2(t95);
					} else {
						let t99 = iota(0u32);
						let t100: R<2> = R(core::array::from_fn(|r| vmulq_u32(t99[r], vdupq_n_u32(176))));
						let t101: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t99[r], vdupq_n_u32(176))));
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						t90 = id08d6f614e51eed8(l, lid0, t87, x1, t104, x15, x7, x8, x9, x21);
					}
					let t105 = t87 & t90;
					{
						let t106 = ne64(x11, splat64(0u64));
						let t107 = t105 & t106;
						{
							let t108 = x12 + x16;
							let t109 = bits(&t107);
							if t109.count_ones() <= 2 {
								let t110 = words4(x11);
								let t111 = words2(t108);
								let t112 = words2(x17);
								let t113 = words2(x21);
								let mut t114 = t109;
								while t114 != 0 {
									let j = t114.trailing_zeros() as usize;
									t114 &= t114 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as usize as *const u8, t111[j], 1i32, t112[j], t113[j]);
								}
							} else {
								let t115 = splat64(x7 as usize as u64);
								let t116 = iota(x8);
								let t117 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t107, t115, t116, x11, t108, t117, x17, x21);
							}
						}
						let t118 = x16;
						x16 = x16 - t105;
					}
					let t119 = t87 & live;
					let t120: R<2>;
					let t121 = bits(&t119);
					if t121.count_ones() <= 2 {
						let t122 = words2(x20);
						let t123 = words2(x19);
						let t124 = words2(x21);
						let mut t125 = [0u32; 8];
						let mut t126 = t121;
						while t126 != 0 {
							let j = t126.trailing_zeros() as usize;
							t126 &= t126 - 1;
							let t127: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t128 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t127, t122[j], t123[j], t124[j]);
							t125[j] = vgetq_lane_u32::<0>(t128[0]);
						}
						t120 = regs2(t125);
					} else {
						let t129 = iota(0u32);
						let t130: R<2> = R(core::array::from_fn(|r| vmulq_u32(t129[r], vdupq_n_u32(176))));
						let t131: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t129[r], vdupq_n_u32(176))));
						let t132 = cat_w(lo(t130), lo(t131));
						let t133 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t132;
						let t134 = cat_w(lo(t133), hi(t133));
						t120 = ic6695213fc4b67a3(l, lid0, t119, t134, x20, x19, x21);
					}
					x21 = t120;
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t135: R<4>;
					let t136 = bits(&live);
					if t136.count_ones() <= 2 {
						let t137 = words4(x15);
						let t138 = words2(x9);
						let mut t139 = [0u32; 16];
						let mut t140 = t136;
						while t140 != 0 {
							let j = t140.trailing_zeros() as usize;
							t140 &= t140 - 1;
							let t141: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t142 = iab37585f4d2a8a50(l, lid0, x1, t141, ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t138[j]);
							t139[j] = vgetq_lane_u32::<0>(t142[0]);
							t139[8 + j] = vgetq_lane_u32::<0>(t142[2]);
						}
						t135 = regs4(t139);
					} else {
						let t143 = iota(0u32);
						let t144: R<2> = R(core::array::from_fn(|r| vmulq_u32(t143[r], vdupq_n_u32(176))));
						let t145: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t143[r], vdupq_n_u32(176))));
						let t146 = cat_w(lo(t144), lo(t145));
						let t147 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t146;
						let t148 = cat_w(lo(t147), hi(t147));
						t135 = iedff24ba38c1eb37(l, lid0, live, x1, t148, x15, x7, x8, x9);
					}
					x23 = t135;
					x24 = lo(x23);
					let t149 = shr64(x23, 32u64 as u32);
					x25 = lo(t149);
					let t150: R<2>;
					let t151 = bits(&live);
					if t151.count_ones() <= 2 {
						let t152 = words2(x25);
						let t153 = words2(x24);
						let mut t154 = [0u32; 8];
						let mut t155 = t151;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t157 = i1ec0ee397c863d8b(l, lid0, splat(u32::MAX), t156, t152[j], t153[j]);
							t154[j] = vgetq_lane_u32::<0>(t157[0]);
						}
						t150 = regs2(t154);
					} else {
						t150 = i52ad3dd8484a4ae0(l, lid0, live, t48.as_ptr() as *const u8, 0u32, x25, x24);
					}
					x26 = t150;
					let mut t158 = live;
					let mut t159 = Z2;
					loop {
						let t160 = splat(4294967295u32);
						let t161 = cne_r(x26, t160);
						t158 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t158[r], t159[r]), t161[r])));
						if !any(&t158) { break; }
						let t162: R<2>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let t164 = words4(x15);
							let t165 = words2(x9);
							let t166 = words2(x26);
							let mut t167 = [0u32; 8];
							let mut t168 = t163;
							while t168 != 0 {
								let j = t168.trailing_zeros() as usize;
								t168 &= t168 - 1;
								let t169: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t170 = i3436406f2d22c45b(l, lid0, x1, t169, ((t164[8 + j] as u64) << 32 | t164[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t165[j], t166[j]);
								t167[j] = vgetq_lane_u32::<0>(t170[0]);
							}
							t162 = regs2(t167);
						} else {
							let t171 = iota(0u32);
							let t172: R<2> = R(core::array::from_fn(|r| vmulq_u32(t171[r], vdupq_n_u32(176))));
							let t173: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t171[r], vdupq_n_u32(176))));
							let t174 = cat_w(lo(t172), lo(t173));
							let t175 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t174;
							let t176 = cat_w(lo(t175), hi(t175));
							t162 = id08d6f614e51eed8(l, lid0, t158, x1, t176, x15, x7, x8, x9, x26);
						}
						let t177 = t158 & t162;
						if any(&t177) {
							let t178 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = bsl_r(t177, t178, x22);
							t159 = t159 | t177;
						}
						let t179: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t158[r], live[r]), t159[r])));
						let t180: R<2>;
						let t181 = bits(&t179);
						if t181.count_ones() <= 2 {
							let t182 = words2(x25);
							let t183 = words2(x24);
							let t184 = words2(x26);
							let mut t185 = [0u32; 8];
							let mut t186 = t181;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
								let t188 = i7a45d6160835bfb9(l, lid0, splat(u32::MAX), t187, t182[j], t183[j], t184[j]);
								t185[j] = vgetq_lane_u32::<0>(t188[0]);
							}
							t180 = regs2(t185);
						} else {
							let t189 = iota(0u32);
							let t190: R<2> = R(core::array::from_fn(|r| vmulq_u32(t189[r], vdupq_n_u32(176))));
							let t191: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t189[r], vdupq_n_u32(176))));
							let t192 = cat_w(lo(t190), lo(t191));
							let t193 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t192;
							let t194 = cat_w(lo(t193), hi(t193));
							t180 = ic6695213fc4b67a3(l, lid0, t179, t194, x25, x24, x26);
						}
						x26 = t180;
					}
					let t195: R<2>;
					let t196 = bits(&live);
					if t196.count_ones() <= 2 {
						let t197 = words2(x9);
						let mut t198 = [0u32; 8];
						let mut t199 = t196;
						while t199 != 0 {
							let j = t199.trailing_zeros() as usize;
							t199 &= t199 - 1;
							let t200 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t197[j]);
							t198[j] = if t200 { u32::MAX } else { 0 };
						}
						t195 = regs2(t198);
					} else {
						let t201 = splat64(x1 as usize as u64);
						t195 = i263e13c2604cb973(l, lid0, live, t201, x9);
					}
					let t202: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x22[r])));
					let t203: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t195[r])));
					let t204 = cne_r(t202, t203);
					let mut t205 = Z2;
					let t206 = live & t204;
					let t207 = live & !t204;
					{
						let t208 = splat(1u32);
						t205 = bsl_r(t206, t208, t205);
					}
					{
						t205 = bsl_r(t207, t32, t205);
					}
					x16 = t205;
				} else {
					let t209: R<2>;
					let t210 = bits(&live);
					if t210.count_ones() <= 2 {
						let t211 = words4(x15);
						let t212 = words2(x9);
						let mut t213 = [0u32; 8];
						let mut t214 = t210;
						while t214 != 0 {
							let j = t214.trailing_zeros() as usize;
							t214 &= t214 - 1;
							let t215: *const u8 = ((t48.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t216 = i79debaa7db3d9216(l, lid0, x1, t215, ((t211[8 + j] as u64) << 32 | t211[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t212[j]);
							t213[j] = vgetq_lane_u32::<0>(t216[0]);
						}
						t209 = regs2(t213);
					} else {
						let t217 = iota(0u32);
						let t218: R<2> = R(core::array::from_fn(|r| vmulq_u32(t217[r], vdupq_n_u32(176))));
						let t219: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t217[r], vdupq_n_u32(176))));
						let t220 = cat_w(lo(t218), lo(t219));
						let t221 = splat64((t48.as_ptr() as *const u8) as usize as u64) + t220;
						let t222 = cat_w(lo(t221), hi(t221));
						t209 = iad568c3248ea0c2f(l, lid0, live, x1, t222, x15, x7, x8, x9);
					}
					let mut t223 = Z2;
					let t224 = live & t209;
					let t225 = live & !t209;
					{
						let t226 = splat(1u32);
						t223 = bsl_r(t224, t226, t223);
					}
					{
						t223 = bsl_r(t225, t32, t223);
					}
					x16 = t223;
				}
				let t227 = splat(1u32);
				let t228 = ceq_r(x16, t227);
				let t229 = ne64(x11, splat64(0u64));
				let t230 = t228 & t229;
				let t231 = live & t230;
				{
					let t232 = bits(&t231);
					if t232.count_ones() <= 2 {
						let t233 = words4(x11);
						let t234 = words2(x12);
						let mut t235 = t232;
						while t235 != 0 {
							let j = t235.trailing_zeros() as usize;
							t235 &= t235 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t233[8 + j] as u64) << 32 | t233[j] as u64) as usize as *const u8, t234[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t236 = splat64(x7 as usize as u64);
						let t237 = iota(x8);
						let t238 = splat(1i32 as u32);
						let t239 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t231, t236, t237, x11, x12, t238, t239, t32);
					}
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `src_get`.
pub(super) unsafe fn i123aeb6c76f0102b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = splat64(a0 as usize as u64);
		res = i1c5ec8f209decd30(l, lid0, live, t0, x1, x2);
		return res;
	}
	let t1 = i34745592fda252a6(l, lid0, live, x0, x1, &mut x3, &mut x4);
	let mut t2 = Z4;
	let t3 = live & x4;
	let t4 = live & !x4;
	if any(&t3) {
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a2);
		let t7 = iae61a24e5c3a5235(l, lid0, t3, t5, t6, x3, x2);
		t2 = bsl_w(t3, t7, t2);
	}
	if any(&t4) {
		let t8 = i28cd41d04e698da9(l, lid0, t4, t1.as_ptr() as *const u8, 0u32, x3, x2);
		t2 = bsl_w(t4, t8, t2);
	}
	res = t2;
	return res;
}

/// `consolidate_encwords_items_n`.
pub(super) unsafe fn i123c91d7d355733f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_0: *const u8 = core::ptr::null();
	let mut x9_60: u32 = 0;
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
	x9_0 = (t5.as_ptr() as *const *const u8).read_unaligned();
	x9_60 = (t5.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		let t8: u32;
		if ((x9_100) != (0u32)) {
			t8 = (x9_0.wrapping_add((x9_60.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t8 = 0u32;
		}
		t7 = t8;
	}
	res = t7;
	return res;
}

/// `phase_place`.
pub(super) unsafe fn i12d517358c70e972(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x7, mut x8, mut x11, mut x14, mut x15, mut x16, mut x18, mut x12_0, mut x13_0, mut x12_4, mut x13_4] = [Z2; 11];
	let mut live = splat(u32::MAX);
	let t0 = iota(x1i);
	let t1 = ld_u64(x1b as *const u8, t0, 64);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t0, 64);
	let t3 = splat(4u32.wrapping_mul(x3));
	let t4 = t2 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t1 + cat_w(t5, Z2);
	x7 = lda_u32(t6, splat(u32::MAX));
	let t7 = ld_u64(x1b as *const u8, t0, 64);
	let t8 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t0, 64);
	let t9 = splat(4u32.wrapping_mul(x3));
	let t10 = t8 + t9;
	let t11: R<2> = lo(t10);
	let t12 = t7 + cat_w(t11, Z2);
	x8 = lda_u32(t12, splat(u32::MAX));
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t13 = iota(x0i);
		let t14 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t13, 48);
		let t15 = iota(x10);
		let t16 = clt_r(t15, t14);
		let t17 = iota(x4.wrapping_add(x9));
		let t18 = splat(64u32);
		let t19 = clt_r(t17, t18);
		let t20 = t19 & t16;
		let mut t21 = Z2;
		let t22 = !t20;
		if any(&t20) {
			let t23 = ix_on(t20, t0);
			let t24 = ld_u64(x1b as *const u8, t23, 64);
			let t25 = ix_on(t20, t0);
			let t26 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t25, 64);
			let t27: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t28 = t26 + t27;
			let t29: R<2> = lo(t28);
			let t30 = t24 + cat_w(t29, Z2);
			let t31 = lda_u32(t30, t20);
			t21 = bsl_r(t20, t31, t21);
		}
		{
			let t32 = splat(0i32 as u32);
			t21 = bsl_r(t22, t32, t21);
		}
		x11 = t21;
		let t33 = splat(0i32 as u32);
		let t34 = cne_r(x11, t33);
		let mut t35 = Z2;
		let t36 = !t34;
		{
			let t37 = splat(1u32);
			t35 = bsl_r(t34, t37, t35);
		}
		{
			let t38 = Z2;
			t35 = bsl_r(t36, t38, t35);
		}
		let t39 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t35, x4, x5, arg8);
		let t40 = iota(0u32);
		x12_0 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 8);
		x12_4 = ld_u32((t39.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t41: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
		let mut t42 = Z2;
		let t43 = !t41;
		{
			let t44 = splat(1u32);
			t42 = bsl_r(t41, t44, t42);
		}
		{
			let t45 = Z2;
			t42 = bsl_r(t43, t45, t42);
		}
		let t46 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t42, x4, x5, arg8);
		x13_0 = ld_u32((t46.as_ptr() as *const u8) as *const u8, t40, 8);
		x13_4 = ld_u32((t46.as_ptr() as *const u8).wrapping_add(4) as *const u8, t40, 8);
		let t47 = cne_r(x11, t33);
		if any(&t47) {
			x14 = x7 + x12_0;
			x15 = x8 + x13_0;
			let t48 = ix_on(t47, t0);
			let t49 = ld_u64(x1b as *const u8, t48, 64);
			let t50 = ix_on(t47, t0);
			let t51 = ld_u64(x1b as *const u8, t50, 64);
			let t52 = ix_on(t47, t0);
			let t53 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t52, 64);
			let t54 = ix_on(t47, t0);
			let t55 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t54, 64);
			let t56: R<2>;
			let t57 = bits(&t47);
			if t57.count_ones() <= 2 {
				let t58 = words4(t51);
				let t59 = words2(t53);
				let t60 = words2(t55);
				let mut t61 = [0u32; 8];
				let mut t62 = t57;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					let t63 = ice860f928a9372d0(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, 12u32, t59[j], t60[j]);
					t61[j] = t63;
				}
				t56 = regs2(t61);
			} else {
				t56 = ic7aab19cdb1ec431(l, lid0, t47, t51, 12u32, t53, t55);
			}
			let t64: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t65 = t56 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t49 + cat_w(t66, Z2);
			x16 = lda_u32(t67, t47);
			let t68 = ix_on(t47, t0);
			let t69 = ld_u64(x1b as *const u8, t68, 64);
			let t70 = ix_on(t47, t0);
			let t71 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t70, 64);
			let t72 = splat(4u32);
			let t73 = t72 * x14;
			let t74 = t71 + t73;
			let t75: R<2> = lo(t74);
			let t76 = t69 + cat_w(t75, Z2);
			sta_u32(t76, t47, x16);
			let t77: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let mut t78 = Z2;
			let t79 = t47 & t77;
			let t80 = t47 & !t77;
			{
				let t81 = splat(1u32);
				t78 = bsl_r(t79, t81, t78);
			}
			{
				let t82 = splat(4294967295u32);
				t78 = bsl_r(t80, t82, t78);
			}
			let t83 = ix_on(t47, t0);
			let t84 = ld_u64(x1b as *const u8, t83, 64);
			let t85 = ix_on(t47, t0);
			let t86 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t85, 64);
			let t87 = t72 * x14;
			let t88 = t86 + t87;
			let t89: R<2> = lo(t88);
			let t90 = t84 + cat_w(t89, Z2);
			sta_u32(t90, t47, t78);
			let t91 = ix_on(t47, t0);
			let t92 = ld_u64(x1b as *const u8, t91, 64);
			let t93 = ix_on(t47, t0);
			let t94 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t93, 64);
			let t95 = t72 * x14;
			let t96 = t94 + t95;
			let t97: R<2> = lo(t96);
			let t98 = t92 + cat_w(t97, Z2);
			sta_u32(t98, t47, x15);
			let t99: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
			let t100 = ix_on(t47, t13);
			let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 48);
			let t102 = t101 + splat64(12u64);
			let t103 = lda_u32(t102, t47);
			let t104 = Z2;
			let t105 = cne_r(t103, t104);
			let t106 = t99 & t105;
			let t107 = t47 & t106;
			if any(&t107) {
				let t108 = ix_on(t107, t0);
				let t109 = ld_u64(x1b as *const u8, t108, 64);
				let t110 = ix_on(t107, t0);
				let t111 = ld_u32(x1b.wrapping_add(60u64 as usize) as *const u8, t110, 64);
				let t112 = t72 * x15;
				let t113 = t111 + t112;
				let t114: R<2> = lo(t113);
				let t115 = t109 + cat_w(t114, Z2);
				sta_u32(t115, t107, x16);
			}
			let t116 = t47 & !t106;
			if any(&t116) {
				let t117: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x11[r]), vreinterpretq_s32_u32(t33[r]))));
				let t118 = t116 & t117;
				if any(&t118) {
					x17 = 0u32;
					let t119: R<2>;
					let t120 = bits(&t118);
					if t120.count_ones() <= 2 {
						let mut t121 = [0u32; 8];
						let mut t122 = t120;
						while t122 != 0 {
							let j = t122.trailing_zeros() as usize;
							t122 &= t122 - 1;
							let t123 = i20fd5c7dce12d036(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(48)));
							t121[j] = t123;
						}
						t119 = regs2(t121);
					} else {
						t119 = i2d0516deba327b22(l, lid0, t118, x0b, x0i);
					}
					x18 = t119;
					let mut t124 = t118;
					loop {
						let t125 = splat(x17);
						let t126 = clt_r(t125, x18);
						t124 = t124 & t126;
						if !any(&t124) { break; }
						let t127: R<2>;
						let t128 = bits(&t124);
						if t128.count_ones() <= 2 {
							let mut t129 = [0u32; 8];
							let mut t130 = t128;
							while t130 != 0 {
								let j = t130.trailing_zeros() as usize;
								t130 &= t130 - 1;
								let t131 = ib9507f17ac7b4be4(l, lid0, splat(u32::MAX), x2);
								t129[j] = t131;
							}
							t127 = regs2(t129);
						} else {
							let t132 = ib9507f17ac7b4be4(l, lid0, t124, x2);
							t127 = splat(t132);
						}
						let t133 = splat(x17);
						let t134 = if5224915e3df1664(l, lid0, t124, x0b, x0i, x16, t133);
						icebc6bd4484b74ed(l, lid0, t124, x2, t127, x15, x17, t134);
						let t135 = t124 & live;
						let t136 = x17;
						x17 = x17.wrapping_add(1u32);
					}
				}
			}
		}
		x7 = x7 + x12_4;
		x8 = x8 + x13_4;
		x9 = x9.wrapping_add(x5);
	}
}

/// `phase_ixoffs`.
pub(super) unsafe fn i12d9a258c735a3ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t1, 312);
	let t3 = splat(1u32);
	let t4 = t2 + t3;
	let t5 = iota(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t6x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t6y.as_mut_ptr().add(4 * r), t4[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t6x.as_ptr().add(0)), vld1q_u32(t6x.as_ptr().add(4))]);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t7, 312);
	let t9 = t8 + t3;
	let mut t10x = [0u32; 8];
	let mut t10y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t10x.as_mut_ptr().add(4 * r), t5[r]); vst1q_u32(t10y.as_mut_ptr().add(4 * r), t9[r]); }
	for j in 0..8 { t10x[j] = (t10x[j] as u32).checked_rem(t10y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t10x.as_ptr().add(0)), vld1q_u32(t10x.as_ptr().add(4))]);
	x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
	let t11 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		x8 = Z2;
		let t13 = ix_on(live, t0);
		x9 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t13, 312);
		let mut t14 = live;
		loop {
			let t15 = bits(&t14);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = words2(x3);
					let mut x3_j: u32 = t17[j];
					let t18 = words2(x5);
					let mut x5_j: u32 = t18[j];
					let t19 = words2(x6);
					let mut x6_j: u32 = t19[j];
					let t20 = words2(x8);
					let mut x8_j: u32 = t20[j];
					let t21 = words2(x9);
					let mut x9_j: u32 = t21[j];
					let t22 = words2(x10);
					let mut x10_j: u32 = t22[j];
					let t23 = words2(x11);
					let mut x11_j: u32 = t23[j];
					loop {
						if !(x8_j < x9_j) { break; }
						x10_j = x8_j.wrapping_add(x9_j).checked_div(2u32).unwrap_or(0);
						x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x5_j.wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(312)) as usize as u64) as u64).wrapping_add(220u64) as *const u32).read_unaligned()).wrapping_add(x10_j))) as u64) as usize) as *const u32).read_unaligned();
						if (((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((((((((((x1b as *const u8).wrapping_add((((x1i).wrapping_add(j as u32)) as usize).wrapping_mul(104))) as usize as u64)) as u64)).wrapping_add(20u64) as *const u32).read_unaligned()).wrapping_add((8u32).wrapping_mul(x11_j))) as u64) as usize) as *const u64).read_unaligned()) as u32)) & (((((((((x2b as *const u8).wrapping_add((((x2i).wrapping_add(j as u32)) as usize).wrapping_mul(312))) as usize as u64)) as u64)).wrapping_add(228u64) as *const u32).read_unaligned()).wrapping_sub(1u32)))) < (x6_j)) {
							x8_j = x10_j.wrapping_add(1u32);
						} else {
							x9_j = x10_j;
						}
					}
					let mut t24 = words2(x8);
					t24[j] = x8_j as u32;
					x8 = regs2(t24);
					let mut t25 = words2(x9);
					t25[j] = x9_j as u32;
					x9 = regs2(t25);
					let mut t26 = words2(x10);
					t26[j] = x10_j as u32;
					x10 = regs2(t26);
					let mut t27 = words2(x11);
					t27[j] = x11_j as u32;
					x11 = regs2(t27);
				}
				break;
			}
			let t28 = clt_r(x8, x9);
			t14 = t14 & t28;
			if !any(&t14) { break; }
			let t29 = x8 + x9;
			x10 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			let t30 = iota(x1i);
			let t31 = ix_on(t14, t30);
			let t32 = ld_u64(x1b as *const u8, t31, 104);
			let t33 = ix_on(t14, t0);
			let t34 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t33, 312);
			let t35 = x5 * t34;
			let t36 = t35 + x10;
			let t37 = splat(4u32);
			let t38 = t37 * t36;
			let t39 = x3 + t38;
			let t40: R<2> = lo(t39);
			let t41 = t32 + cat_w(t40, Z2);
			x11 = lda_u32(t41, t14);
			let t42 = ix_on(t14, t30);
			let t43 = ld_u64(x1b as *const u8, t42, 104);
			let t44 = ix_on(t14, t30);
			let t45 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t44, 104);
			let t46 = splat(8u32);
			let t47 = t46 * x11;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u64(t50, t14);
			let t52: R<2> = lo(t51);
			let t53 = ix_on(t14, t0);
			let t54 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t53, 312);
			let t55 = t54 - t3;
			let t56 = t52 & t55;
			let t57 = clt_r(t56, x6);
			let t58 = t14 & t57;
			{
				let t59 = x10 + t3;
				x8 = bsl_r(t58, t59, x8);
			}
			let t60 = t14 & !t57;
			{
				x9 = bsl_r(t60, x10, x9);
			}
		}
		let t61 = splat(32u32);
		let t62 = x7 + t61;
		let t63 = splat64(x0 as usize as u64);
		let t64 = i1c43e472eaa43ec5(l, lid0, live, t63, t62, 4u32);
		let t65 = splat(4u32);
		let t66 = t65 * x6;
		let t67 = t64 + t66;
		let t68 = words2(t67);
		stj_u32(live, x8, |j| (x0 as *mut u8).add(t68[j] as usize * 1));
	}
}

