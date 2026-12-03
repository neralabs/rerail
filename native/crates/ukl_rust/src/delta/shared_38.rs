//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_next`.
pub(super) unsafe fn ied229280cc7709cb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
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
			let t18 = t3 & t17;
			if any(&t18) {
				t6 = t6 | t18;
			}
			let t19: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
			if any(&t19) {
				let t20 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t21 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t22 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t23 = i2b1181821b38cf49(l, lid0, t19, t20, t21, t22, x0.wrapping_add(16usize), x2);
				let t24 = t19 & t23;
				if any(&t24) {
					let t25: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i665256d72dba2bc5(l, lid0, t24, t25, 1u32);
					res = bsl_r(t24, x2, res);
					live = live & !t24;
				}
				let t26: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t19[r], live[r]), t6[r])));
				if any(&t26) {
					let t27: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					ibb0a623198241905(l, lid0, t26, t27, 1u32);
				}
			}
			t3 = t3 & live;
		}
		let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t28) {
			let mut t29 = t28;
			loop {
				let t30 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t29 = t29 & t30;
				if !any(&t29) { break; }
				let mut t31 = Z2;
				let t32: R<2>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t33: R<2>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = i78caf5aac05a73b4(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t35[j] = t37;
						}
						t33 = regs2(t35);
					} else {
						let t38 = i78caf5aac05a73b4(l, lid0, t29, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t33 = splat(t38);
					}
					t32 = t33;
				} else {
					let t39: R<2>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t40: R<2>;
						let t41 = bits(&t29);
						if t41.count_ones() <= 2 {
							let mut t42 = [0u32; 8];
							let mut t43 = t41;
							while t43 != 0 {
								let j = t43.trailing_zeros() as usize;
								t43 &= t43 - 1;
								let t44 = i7edaf2175777dc02(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t42[j] = t44;
							}
							t40 = regs2(t42);
						} else {
							let t45 = i7edaf2175777dc02(l, lid0, t29, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t40 = splat(t45);
						}
						t39 = t40;
					} else {
						let t46: R<2>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t47: R<4>;
							let t48 = bits(&t29);
							if t48.count_ones() <= 2 {
								let mut t49 = [0u32; 16];
								let mut t50 = t48;
								while t50 != 0 {
									let j = t50.trailing_zeros() as usize;
									t50 &= t50 - 1;
									let t51: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t52 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), t51, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t53: u64 = t52 as u64;
									t49[j] = t53 as u32;
									t49[8 + j] = (t53 >> 32) as u32;
								}
								t47 = regs4(t49);
							} else {
								let t54: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t55 = i858d8ff0e83197a8(l, lid0, t29, t54, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t47 = splat64(t55 as u64);
							}
							let t56: R<2> = lo(t47);
							let t57 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t46 = t57 + t56;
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
				let t60 = clt_r(x3, t59);
				let t61 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t62 = cge_r(x3, t61);
				let t63 = t60 | t62;
				let t64 = t29 & t63;
				if any(&t64) {
					t31 = t31 | t64;
				}
				let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t29[r], live[r]), t31[r])));
				if any(&t65) {
					let mut t66 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t67 = splat64(x0 as usize as u64);
						let t68 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t69 = i0bf7bf38402a93be(l, lid0, t65, t67, x0.wrapping_add(16usize), x3, t68);
						let t70 = splat(0i32 as u32);
						t66 = cne_r(t69, t70);
					}
					let t71 = t65 & t66;
					if any(&t71) {
						if any(&t71) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t31 = t31 | t71;
					}
					let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t31[r])));
					if any(&t72) {
						let t73 = splat64(x0 as usize as u64);
						let t74 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t75 = i0bf7bf38402a93be(l, lid0, t72, t73, x0.wrapping_add(16usize), x3, t74);
						let t76 = splat(0i32 as u32);
						let t77 = cne_r(t75, t76);
						let t78 = t72 & t77;
						if any(&t78) {
							let t79: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							i665256d72dba2bc5(l, lid0, t78, t79, 1u32);
							t31 = t31 | t78;
						}
						let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t72[r], live[r]), t31[r])));
						if any(&t80) {
							let t81 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t82 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t83 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t84 = i2b1181821b38cf49(l, lid0, t80, t81, t82, t83, x0.wrapping_add(16usize), x3);
							let t85 = t80 & t84;
							if any(&t85) {
								let t86: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i665256d72dba2bc5(l, lid0, t85, t86, 1u32);
								res = bsl_r(t85, x3, res);
								live = live & !t85;
							}
							let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t31[r])));
							if any(&t87) {
								let t88: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								ibb0a623198241905(l, lid0, t87, t88, 1u32);
							}
						}
					}
				}
				t29 = t29 & live;
			}
			let t89: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t2[r])));
			if any(&t89) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t90 = splat(4294967295u32);
					res = bsl_r(t89, t90, res);
					live = live & !t89;
				}
				let t91: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t89[r], live[r]), t2[r])));
				if any(&t91) {
					i8366292887aa9c72(l, lid0, t91, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t92 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `wv_outputs`.
pub(super) unsafe fn ied46ce40e468af28(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32, x11: R<4>, x12: R<2>) -> R<2> {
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
				let t31 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = regs2(t29);
		} else {
			t26 = i5ea6efd146c1e7fe(l, lid0, live, x1, t25);
		}
		let t32 = Z2;
		let t33 = cne_r(t26, t32);
		let t34 = live & t33;
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = i6710d8142efa820f(l, lid0, t34, arg0, x1, x4, x7, t35, x6);
			let t37 = i2ca55e024757d8a1(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = bsl_r(t34, t37, res);
			live = live & !t34;
		}
		if any(&live) {
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = regs2(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i3440cf059c1b5924(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = iddf31b00df11b380(l, lid0, live, arg0, x2, x13, x3);
			let t48: R<4>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = words2(x13);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[8 + j] = (t54 >> 32) as u32;
				}
				t48 = regs4(t51);
			} else {
				t48 = i0f38248479890c42(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<2>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = words2(x9);
					let mut t59 = [0u32; 8];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = regs2(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = ic0feac778f5355a9(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<4>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = words4(x15);
					let t66 = words2(x9);
					let mut t67 = [0u32; 16];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = i1d307324dcf4171d(l, lid0, x1, t69, ((t65[8 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[8 + j] = vgetq_lane_u32::<0>(t70[2]);
					}
					t63 = regs4(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<2> = R(core::array::from_fn(|r| vmulq_u32(t71[r], vdupq_n_u32(168))));
					let t73: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t71[r], vdupq_n_u32(168))));
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = i16609a38401722cc(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = lo(x18);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = lo(t77);
				let t78: R<2>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = words2(x20);
					let t81 = words2(x19);
					let mut t82 = [0u32; 8];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = regs2(t82);
				} else {
					let t86 = iota(0u32);
					let t87: R<2> = R(core::array::from_fn(|r| vmulq_u32(t86[r], vdupq_n_u32(168))));
					let t88: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t86[r], vdupq_n_u32(168))));
					let t89 = cat_w(lo(t87), lo(t88));
					let t90 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t89;
					let t91 = cat_w(lo(t90), hi(t90));
					t78 = i51f2c41b8f3cb64b(l, lid0, live, t91, x20, x19);
				}
				x21 = t78;
				let mut t92 = live;
				loop {
					let t93 = splat(4294967295u32);
					let t94 = cne_r(x21, t93);
					t92 = t92 & t94;
					if !any(&t92) { break; }
					let t95: R<2>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let t97 = words4(x15);
						let t98 = words2(x9);
						let t99 = words2(x21);
						let mut t100 = [0u32; 8];
						let mut t101 = t96;
						while t101 != 0 {
							let j = t101.trailing_zeros() as usize;
							t101 &= t101 - 1;
							let t102: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t103 = i3dde444c80859b41(l, lid0, x1, t102, ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t98[j], t99[j]);
							t100[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t95 = regs2(t100);
					} else {
						let t104 = iota(0u32);
						let t105: R<2> = R(core::array::from_fn(|r| vmulq_u32(t104[r], vdupq_n_u32(168))));
						let t106: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t104[r], vdupq_n_u32(168))));
						let t107 = cat_w(lo(t105), lo(t106));
						let t108 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t107;
						let t109 = cat_w(lo(t108), hi(t108));
						t95 = i0541d077dd72c9bb(l, lid0, t92, x1, t109, x15, x7, x8, x9, x21);
					}
					let t110 = t92 & t95;
					{
						let t111 = ne64(x11, splat64(0u64));
						let t112 = t110 & t111;
						{
							let t113 = x12 + x16;
							let t114 = bits(&t112);
							if t114.count_ones() <= 2 {
								let t115 = words4(x11);
								let t116 = words2(t113);
								let t117 = words2(x17);
								let t118 = words2(x21);
								let mut t119 = t114;
								while t119 != 0 {
									let j = t119.trailing_zeros() as usize;
									t119 &= t119 - 1;
									i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], 1i32, t117[j], t118[j]);
								}
							} else {
								let t120 = splat64(x7 as usize as u64);
								let t121 = iota(x8);
								let t122 = splat(1i32 as u32);
								i3256699002eb6545(l, lid0, t112, t120, t121, x11, t113, t122, x17, x21);
							}
						}
						let t123 = x16;
						x16 = x16 - t110;
					}
					let t124 = t92 & live;
					let t125: R<2>;
					let t126 = bits(&t124);
					if t126.count_ones() <= 2 {
						let t127 = words2(x20);
						let t128 = words2(x19);
						let t129 = words2(x21);
						let mut t130 = [0u32; 8];
						let mut t131 = t126;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t132, t127[j], t128[j], t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = regs2(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<2> = R(core::array::from_fn(|r| vmulq_u32(t134[r], vdupq_n_u32(168))));
						let t136: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t134[r], vdupq_n_u32(168))));
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t125 = i8ed70644e567f219(l, lid0, t124, t139, x20, x19, x21);
					}
					x21 = t125;
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t140: R<4>;
					let t141 = bits(&live);
					if t141.count_ones() <= 2 {
						let t142 = words4(x15);
						let t143 = words2(x9);
						let mut t144 = [0u32; 16];
						let mut t145 = t141;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t147 = i1d307324dcf4171d(l, lid0, x1, t146, ((t142[8 + j] as u64) << 32 | t142[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t143[j]);
							t144[j] = vgetq_lane_u32::<0>(t147[0]);
							t144[8 + j] = vgetq_lane_u32::<0>(t147[2]);
						}
						t140 = regs4(t144);
					} else {
						let t148 = iota(0u32);
						let t149: R<2> = R(core::array::from_fn(|r| vmulq_u32(t148[r], vdupq_n_u32(168))));
						let t150: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t148[r], vdupq_n_u32(168))));
						let t151 = cat_w(lo(t149), lo(t150));
						let t152 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t151;
						let t153 = cat_w(lo(t152), hi(t152));
						t140 = i16609a38401722cc(l, lid0, live, x1, t153, x15, x7, x8, x9);
					}
					x23 = t140;
					x24 = lo(x23);
					let t154 = shr64(x23, 32u64 as u32);
					x25 = lo(t154);
					let t155: R<2>;
					let t156 = bits(&live);
					if t156.count_ones() <= 2 {
						let t157 = words2(x25);
						let t158 = words2(x24);
						let mut t159 = [0u32; 8];
						let mut t160 = t156;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t162 = i4f3a1ee378bc4d7b(l, lid0, splat(u32::MAX), t161, t157[j], t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t162[0]);
						}
						t155 = regs2(t159);
					} else {
						let t163 = iota(0u32);
						let t164: R<2> = R(core::array::from_fn(|r| vmulq_u32(t163[r], vdupq_n_u32(168))));
						let t165: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t163[r], vdupq_n_u32(168))));
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t155 = i51f2c41b8f3cb64b(l, lid0, live, t168, x25, x24);
					}
					x26 = t155;
					let mut t169 = live;
					let mut t170 = Z2;
					loop {
						let t171 = splat(4294967295u32);
						let t172 = cne_r(x26, t171);
						t169 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t169[r], t170[r]), t172[r])));
						if !any(&t169) { break; }
						let t173: R<2>;
						let t174 = bits(&t169);
						if t174.count_ones() <= 2 {
							let t175 = words4(x15);
							let t176 = words2(x9);
							let t177 = words2(x26);
							let mut t178 = [0u32; 8];
							let mut t179 = t174;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t181 = i3dde444c80859b41(l, lid0, x1, t180, ((t175[8 + j] as u64) << 32 | t175[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t176[j], t177[j]);
								t178[j] = vgetq_lane_u32::<0>(t181[0]);
							}
							t173 = regs2(t178);
						} else {
							let t182 = iota(0u32);
							let t183: R<2> = R(core::array::from_fn(|r| vmulq_u32(t182[r], vdupq_n_u32(168))));
							let t184: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t182[r], vdupq_n_u32(168))));
							let t185 = cat_w(lo(t183), lo(t184));
							let t186 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t185;
							let t187 = cat_w(lo(t186), hi(t186));
							t173 = i0541d077dd72c9bb(l, lid0, t169, x1, t187, x15, x7, x8, x9, x26);
						}
						let t188 = t169 & t173;
						if any(&t188) {
							let t189 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = bsl_r(t188, t189, x22);
							t170 = t170 | t188;
						}
						let t190: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t169[r], live[r]), t170[r])));
						let t191: R<2>;
						let t192 = bits(&t190);
						if t192.count_ones() <= 2 {
							let t193 = words2(x25);
							let t194 = words2(x24);
							let t195 = words2(x26);
							let mut t196 = [0u32; 8];
							let mut t197 = t192;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t199 = i7ee05278b78f67fe(l, lid0, splat(u32::MAX), t198, t193[j], t194[j], t195[j]);
								t196[j] = vgetq_lane_u32::<0>(t199[0]);
							}
							t191 = regs2(t196);
						} else {
							let t200 = iota(0u32);
							let t201: R<2> = R(core::array::from_fn(|r| vmulq_u32(t200[r], vdupq_n_u32(168))));
							let t202: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t200[r], vdupq_n_u32(168))));
							let t203 = cat_w(lo(t201), lo(t202));
							let t204 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t203;
							let t205 = cat_w(lo(t204), hi(t204));
							t191 = i8ed70644e567f219(l, lid0, t190, t205, x25, x24, x26);
						}
						x26 = t191;
					}
					let t206: R<2>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = words2(x9);
						let mut t209 = [0u32; 8];
						let mut t210 = t207;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), x1, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t206 = regs2(t209);
					} else {
						let t212 = splat64(x1 as usize as u64);
						t206 = i263e13c2604cb973(l, lid0, live, t212, x9);
					}
					let t213: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(x22[r])));
					let t214: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t206[r])));
					let t215 = cne_r(t213, t214);
					let mut t216 = Z2;
					let t217 = live & t215;
					let t218 = live & !t215;
					{
						let t219 = splat(1u32);
						t216 = bsl_r(t217, t219, t216);
					}
					{
						t216 = bsl_r(t218, t32, t216);
					}
					x16 = t216;
				} else {
					let t220: R<2>;
					let t221 = bits(&live);
					if t221.count_ones() <= 2 {
						let t222 = words4(x15);
						let t223 = words2(x9);
						let mut t224 = [0u32; 8];
						let mut t225 = t221;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							let t226: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t227 = ice771fcb7c81a1e2(l, lid0, x1, t226, ((t222[8 + j] as u64) << 32 | t222[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t223[j]);
							t224[j] = vgetq_lane_u32::<0>(t227[0]);
						}
						t220 = regs2(t224);
					} else {
						let t228 = iota(0u32);
						let t229: R<2> = R(core::array::from_fn(|r| vmulq_u32(t228[r], vdupq_n_u32(168))));
						let t230: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t228[r], vdupq_n_u32(168))));
						let t231 = cat_w(lo(t229), lo(t230));
						let t232 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t231;
						let t233 = cat_w(lo(t232), hi(t232));
						t220 = i6bc203a7915a90af(l, lid0, live, x1, t233, x15, x7, x8, x9);
					}
					let mut t234 = Z2;
					let t235 = live & t220;
					let t236 = live & !t220;
					{
						let t237 = splat(1u32);
						t234 = bsl_r(t235, t237, t234);
					}
					{
						t234 = bsl_r(t236, t32, t234);
					}
					x16 = t234;
				}
				let t238 = splat(1u32);
				let t239 = ceq_r(x16, t238);
				let t240 = ne64(x11, splat64(0u64));
				let t241 = t239 & t240;
				let t242 = live & t241;
				{
					let t243 = bits(&t242);
					if t243.count_ones() <= 2 {
						let t244 = words4(x11);
						let t245 = words2(x12);
						let mut t246 = t243;
						while t246 != 0 {
							let j = t246.trailing_zeros() as usize;
							t246 &= t246 - 1;
							i801f0b8e448c8dac(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t244[8 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t247 = splat64(x7 as usize as u64);
						let t248 = iota(x8);
						let t249 = splat(1i32 as u32);
						let t250 = splat(4294967295u32);
						i3256699002eb6545(l, lid0, t242, t247, t248, x11, x12, t249, t250, t32);
					}
				}
				res = bsl_r(live, x16, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `one_level`.
pub(super) unsafe fn ied4f664fcc51dd3b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 40);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i2583e14661db0e6b(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i2583e14661db0e6b(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62 = t61 * x8;
		let t63 = t60 + t62;
		let t64: R<2> = lo(t63);
		let t65 = t58 + cat_w(t64, Z2);
		let t66 = lda_u32(t65, t54);
		let t67 = ceq_r(t66, t1);
		let t68 = t56 & t67;
		let t69 = t54 & t68;
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t69, t70, res);
			live = live & !t69;
		}
		let t71 = t54 & live;
		let t72 = x8 + t1;
		let t73 = x8;
		x8 = t72;
		t54 = t54 & live;
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 40);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t76, 40);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 40);
		let t80 = icb6a1a6b7f22f2eb(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = i2f2a0da84605eed7(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83 = cne_r(x10, t82);
			t81 = t81 & t83;
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 40);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			x11 = ib22974c45b223b2c(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89 = clt_r(x13, x6);
				let t90 = !x12;
				let t91 = t89 & t90;
				t88 = t88 & t91;
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97 = t96 * x13;
				let t98 = t95 + t97;
				let t99: R<2> = lo(t98);
				let t100 = t93 + cat_w(t99, Z2);
				let t101 = lda_u32(t100, t88);
				let t102 = cne_r(t101, t1);
				let t103 = t88 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109 = t96 * x13;
					let t110 = t108 + t109;
					let t111: R<2> = lo(t110);
					let t112 = t106 + cat_w(t111, Z2);
					let t113 = lda_u32(t112, t103);
					let t114 = i6f98b472af8295ac(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = bsl_r(t103, t115, t104);
				}
				x12 = bsl_r(t88, t104, x12);
				let t116 = t88 & live;
				let t117 = x13;
				x13 = x13 - t116;
			}
			let t118 = !x12;
			let t119 = t81 & t118;
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t119, t120, res);
				live = live & !t119;
			}
			let t121 = t81 & live;
			x10 = i2f2a0da84605eed7(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = t81 & live;
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t122, res);
			live = live & !live;
		}
	}
	res
}

/// `rr_entry`.
pub(super) unsafe fn ied776bcf0e71166d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ia0457a273a0244b2(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t1 = splat(4u32);
	let t2 = t1 * t0;
	let t3 = splat(336u32);
	let t4 = t3 + t2;
	let t5 = ix_on(live, t4);
	res = ld_u32((x0.wrapping_add(24usize) as *const *const u8).read_unaligned() as *const u8, t5, 1);
	return res;
}

/// `phase_ixopen`.
pub(super) unsafe fn iedc95c3f66dd6381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, arg5: *const u8) {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(220usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(216usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(228usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x10, mut x11, mut x12, mut x13, mut x14] = [Z2; 6];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x3 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let mut t5 = [0u32; 8];
			let mut t6 = t4;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i7742afe5b101574c(l, lid0, splat(u32::MAX), x0, x1, x3);
				t5[j] = t7;
			}
			t3 = regs2(t5);
		} else {
			let t8 = i7742afe5b101574c(l, lid0, t0, x0, x1, x3);
			t3 = splat(t8);
		}
		x4 = t3;
		x5 = (x1.wrapping_add(16usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let t9 = Z2;
		let t10 = x4 + t9;
		let t11 = splat(x5);
		let t12 = words2(t10);
		stj_u32(t0, t11, |j| (x0 as *mut u8).add(t12[j] as usize * 1));
		x6 = 0u32;
		loop {
			if !(x6 < x5) { break; }
			let t13 = splat(((x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u16) as u32);
			let t14 = words2(x4);
			stj_u16(t0, t13, |j| (x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u8).add(t14[j] as usize * 1));
			let t15 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if ((x3) >= (a1)) {
			x7 = (x1.wrapping_add(36usize).wrapping_add((x3 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t16: u32;
			if ((((x7) & (2u32))) != (0u32)) {
				t16 = a2.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			} else {
				t16 = 0u32;
			}
			x8 = t16;
			let t17: u32;
			if ((((x7) & (4u32))) != (0u32)) {
				t17 = a2;
			} else {
				t17 = 0u32;
			}
			x9 = t17;
			x10 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 4u32.wrapping_mul(a2), 8u32);
			x11 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, 8u32.wrapping_mul(x8), 8u32);
			x12 = i8eac44cf4742a1ab(l, lid0, t0, arg5, 1u32, x9, 8u32);
			let t18 = splat(4294967295u32);
			let t19 = ceq_r(x10, t18);
			let t20 = ceq_r(x11, t18);
			let t21 = t19 | t20;
			let t22 = ceq_r(x12, t18);
			let t23 = t21 | t22;
			let t24 = t0 & t23;
			{
				live = live & !t24;
			}
			let t25: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
			if any(&t25) {
				let t26 = splat(4u32);
				let t27 = x4 + t26;
				let t28 = splat(2u32);
				let t29 = words2(t27);
				stj_u32(t25, t28, |j| (x0 as *mut u8).add(t29[j] as usize * 1));
				let t30 = splat(40u32);
				let t31 = x4 + t30;
				let t32 = bits(&t25);
				if t32.count_ones() <= 2 {
					let t33 = words2(t31);
					let t34 = words2(x10);
					let mut t35 = t32;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t33[j], t34[j], a2, 4u32);
					}
				} else {
					let t36 = splat(a2);
					i56bee6919b727b41(l, lid0, t25, x0, t31, x10, t36, 4u32);
				}
				let t37 = splat(56u32);
				let t38 = x4 + t37;
				let t39 = bits(&t25);
				if t39.count_ones() <= 2 {
					let t40 = words2(t38);
					let t41 = words2(x11);
					let mut t42 = t39;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t40[j], t41[j], x8, 8u32);
					}
				} else {
					let t43 = splat(x8);
					i56bee6919b727b41(l, lid0, t25, x0, t38, x11, t43, 8u32);
				}
				let t44 = splat(72u32);
				let t45 = x4 + t44;
				let t46 = bits(&t25);
				if t46.count_ones() <= 2 {
					let t47 = words2(t45);
					let t48 = words2(x12);
					let mut t49 = t46;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t47[j], t48[j], x9, 1u32);
					}
				} else {
					let t50 = splat(x9);
					i56bee6919b727b41(l, lid0, t25, x0, t45, x12, t50, 1u32);
				}
				t2 = t2 | t25;
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t51) {
			let mut t52: bool = x5 == 1u32;
			if t52 {
				t52 = (x0.wrapping_add((a3.wrapping_add(32u32) as u64) as usize) as *const u32).read_unaligned() == 1u32;
			}
			let mut t53: bool = t52;
			if t53 {
				t53 = ((x0.wrapping_add((a3 as u64) as usize).wrapping_add(16usize) as *const u16).read_unaligned() as u32) == (x1.wrapping_add(56usize).wrapping_add((x3 as u64).wrapping_mul(32u64) as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			}
			if t53 {
				let t54 = splat(4u32);
				let t55 = x4 + t54;
				let t56 = splat(1u32);
				let t57 = words2(t55);
				stj_u32(t51, t56, |j| (x0 as *mut u8).add(t57[j] as usize * 1));
				t2 = t2 | t51;
			}
			let t58: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
			if any(&t58) {
				x13 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 4u32.wrapping_mul(a4.wrapping_add(1u32)), 8u32);
				let t59: u32;
				if ((a2) > (1u32)) {
					t59 = a2;
				} else {
					t59 = 1u32;
				}
				x14 = i8eac44cf4742a1ab(l, lid0, t51, arg5, 1u32, 8u32.wrapping_mul(t59), 8u32);
				let t60 = splat(4294967295u32);
				let t61 = ceq_r(x13, t60);
				let t62 = ceq_r(x14, t60);
				let t63 = t61 | t62;
				let t64 = t51 & t63;
				{
					live = live & !t64;
				}
				let t65: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t51[r], live[r]), t2[r])));
				if any(&t65) {
					let t66 = splat(24u32);
					let t67 = x4 + t66;
					let t68 = splat64(a4.wrapping_sub(1u32) as u64);
					let t69 = words2(t67);
					stj_u64(t65, t68, |j| (x0 as *mut u8).add(t69[j] as usize * 1));
					let t70 = splat(32u32);
					let t71 = x4 + t70;
					let t72 = bits(&t65);
					if t72.count_ones() <= 2 {
						let t73 = words2(t71);
						let t74 = words2(x13);
						let mut t75 = t72;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t73[j], t74[j], a4.wrapping_add(1u32), 4u32);
						}
					} else {
						let t76 = splat(a4.wrapping_add(1u32));
						i56bee6919b727b41(l, lid0, t65, x0, t71, x13, t76, 4u32);
					}
					let t77 = splat(40u32);
					let t78 = x4 + t77;
					let t79 = bits(&t65);
					if t79.count_ones() <= 2 {
						let t80 = words2(t78);
						let t81 = words2(x14);
						let mut t82 = t79;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t80[j], t81[j], a2, 4u32);
						}
					} else {
						let t83 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t78, x14, t83, 4u32);
					}
					let t84 = splat(48u32);
					let t85 = x4 + t84;
					let t86 = splat(4u32.wrapping_mul(a2));
					let t87 = x14 + t86;
					let t88 = bits(&t65);
					if t88.count_ones() <= 2 {
						let t89 = words2(t85);
						let t90 = words2(t87);
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							i44cba45c1a449cc7(l, lid0, splat(u32::MAX), x0, t89[j], t90[j], a2, 4u32);
						}
					} else {
						let t92 = splat(a2);
						i56bee6919b727b41(l, lid0, t65, x0, t85, t87, t92, 4u32);
					}
				}
			}
		}
		let t93 = t0 & live;
		let t94 = x3;
		x3 = x3.wrapping_add(1u32);
		t0 = t0 & live;
	}
}

/// `part_of`.
pub(super) unsafe fn iede53c3241297a89(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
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
		let t21 = i6f98b472af8295ac(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `seq_val`.
pub(super) unsafe fn iede64ee06fa5a437(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = iae6bf2aa31b99726(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13 = cge_r(t11, t12);
		let t14 = i6b492f5d116eee6d(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<4>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words2(t9);
			let t18 = words4(x3);
			let t19 = words4(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = regs4(t20);
		} else {
			t15 = i0f612c864f074189(l, lid0, t6, t9, x3, t14);
		}
		t5 = bsl_w(t6, t15, t5);
	}
	{
		t5 = bsl_w(t7, x3, t5);
	}
	res = t5;
	return res;
}

/// `wv_of_stratum`.
pub(super) unsafe fn iedf2c6513a059b9b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0 = splat(if x3 == 4294967295u32 { u32::MAX } else { 0 });
	if !(((x3) == (4294967295u32))) {
		let t1 = splat64(x0 as usize as u64);
		let t2 = i3235ebf0dfd9f4aa(l, lid0, live, t1, x2);
		let t3 = splat(12u32);
		let t4 = t2 + t3;
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0 as *const u8, t5, 1);
		let t7 = splat(x3);
		t0 = ceq_r(t6, t7);
	}
	res = t0;
	return res;
}

/// `enc_stats`.
pub(super) unsafe fn iedf2deec86078285(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [u8; 88] {
	let mut x2 = [0u8; 88];
	let mut live = k;
	let mut res: [u8; 88] = [0u8; 88];
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u64(x0 as *const u8, t0, 1);
	let t2 = words4(t1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8) as *mut i64).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as i64); }
	let t4 = splat(8u32);
	let t5 = x1 + t4;
	let t6 = ix_on(live, t5);
	let t7 = ld_u64(x0 as *const u8, t6, 1);
	let t8 = words4(t7);
	let t9 = bits(&live);
	if t9 != 0 { let j = 31 - t9.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut i64).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as i64); }
	let t10 = splat(16u32);
	let t11 = x1 + t10;
	let t12 = ix_on(live, t11);
	let t13 = ld_u64(x0 as *const u8, t12, 1);
	let t14 = words4(t13);
	let t15 = bits(&live);
	if t15 != 0 { let j = 31 - t15.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u64).write_unaligned((t14[8 + j] as u64) << 32 | t14[j] as u64); }
	let t16 = splat(24u32);
	let t17 = x1 + t16;
	let t18 = ix_on(live, t17);
	let t19 = ld_u64(x0 as *const u8, t18, 1);
	let t20 = words4(t19);
	let t21 = bits(&live);
	if t21 != 0 { let j = 31 - t21.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(40usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t20[8 + j] as u64) << 32 | t20[j] as u64) as i64); }
	let t22 = splat(32u32);
	let t23 = x1 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x0 as *const u8, t24, 1);
	let t26 = words4(t25);
	let t27 = bits(&live);
	if t27 != 0 { let j = 31 - t27.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u64).write_unaligned((t26[8 + j] as u64) << 32 | t26[j] as u64); }
	let t28 = splat(40u32);
	let t29 = x1 + t28;
	let t30 = ix_on(live, t29);
	let t31 = ld_u64(x0 as *const u8, t30, 1);
	let t32 = words4(t31);
	let t33 = bits(&live);
	if t33 != 0 { let j = 31 - t33.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add(8usize) as *mut i64).write_unaligned(((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64); }
	let t34 = splat(48u32);
	let t35 = x1 + t34;
	let t36 = ix_on(live, t35);
	let t37 = ld_u64(x0 as *const u8, t36, 1);
	let t38 = words4(t37);
	let t39 = bits(&live);
	if t39 != 0 { let j = 31 - t39.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u64).write_unaligned((t38[8 + j] as u64) << 32 | t38[j] as u64); }
	let t40 = splat(56u32);
	let t41 = x1 + t40;
	let t42 = ix_on(live, t41);
	let t43 = ld_u32(x0 as *const u8, t42, 1);
	let t44 = bits(&live);
	if t44 != 0 {
	    let j = 31 - t44.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(words2(t43)[j]);
	}
	let t45 = splat(60u32);
	let t46 = x1 + t45;
	let t47 = ix_on(live, t46);
	let t48 = ld_u32(x0 as *const u8, t47, 1);
	let t49 = bits(&live);
	if t49 != 0 {
	    let j = 31 - t49.leading_zeros() as usize;
	    ((x2.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(words2(t48)[j]);
	}
	let t50 = splat(64u32);
	let t51 = x1 + t50;
	let t52 = ix_on(live, t51);
	let t53 = ld_u64(x0 as *const u8, t52, 1);
	let t54 = words4(t53);
	let t55 = bits(&live);
	if t55 != 0 { let j = 31 - t55.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut i64).write_unaligned(((t54[8 + j] as u64) << 32 | t54[j] as u64) as i64); }
	let t56 = splat(72u32);
	let t57 = x1 + t56;
	let t58 = ix_on(live, t57);
	let t59 = ld_u64(x0 as *const u8, t58, 1);
	let t60 = words4(t59);
	let t61 = bits(&live);
	if t61 != 0 { let j = 31 - t61.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut i64).write_unaligned(((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64); }
	let t62 = splat(80u32);
	let t63 = x1 + t62;
	let t64 = ix_on(live, t63);
	let t65 = ld_u64(x0 as *const u8, t64, 1);
	let t66 = words4(t65);
	let t67 = bits(&live);
	if t67 != 0 { let j = 31 - t67.leading_zeros() as usize; ((x2.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut i64).write_unaligned(((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64); }
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 88]).read_unaligned();
	return res;
}

/// `consolidate_place_items_n`.
pub(super) unsafe fn iee23d09b1081c200(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, x6_36);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		t4 = (t2.as_ptr().wrapping_add(12usize) as *const u32).read_unaligned();
	}
	res = t4;
	return res;
}

/// `consolidate_xpasses_inner`.
pub(super) unsafe fn iee262c4042069f2d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2d77f76d95ae4c9c(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i7ecc7e43b0d5e686(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = ib3fd310d2b406559(l, lid0, live, t21, 24u32, t22);
		let t23 = clt_r(t0, x15);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = i4b04de308366e025(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<2>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i09079509f58307b1(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = regs2(t36);
			} else {
				t34 = i64061235876550ca(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = words4(t27);
				let t42 = words4(t29);
				let t43 = words2(t31);
				let t44 = words2(t33);
				let t45 = words2(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					i61293251d7a0c423(l, lid0, t47, ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i19ab2297ca75ab39(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48 = live & !t23;
		if any(&t48) {
			let t49 = ib168dc9bf30b59ac(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = i425792c10bbc355b(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = id620926582a9821e(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = id620926582a9821e(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65 = t61 + t64;
			let t66: R<2>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = i5530df9743aa1ba0(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = regs2(t68);
			} else {
				t66 = i85c279888c4e1613(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72 = t65 * t66;
			let t73 = t0 - x15;
			ie20ee7ccc466d3cc(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `sk_count`.
pub(super) unsafe fn iee4d143567b94949(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: i64) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = ix_on(live, x3);
	let t1 = x0.wrapping_add(336usize) as *const u32;
	let mut t2 = Z2;
	let t3 = words2(t0);
	t2 = ldj_u32(|j| t1.add(t3[j] as usize) as *const u8);
	let t4 = i9d70ab63abee4082(l, lid0, live, x1);
	let t5 = splat(x2 as u32);
	let t6 = t4 * t5;
	let t7 = t2 + t6;
	let t8 = words2(x3);
	stj_u32(live, t7, |j| (x0.wrapping_add(336usize) as *mut u32).add(t8[j] as usize) as *mut u8);
}

/// `chunk_rows`.
#[inline]
pub(super) unsafe fn iee58707c3c356a0e(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = 1u64.wrapping_shl((x1.wrapping_add(x0.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64) as u32);
	return res;
}

/// `consolidate_encsum_items_n`.
pub(super) unsafe fn iee6b86e364718b53(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_96: u32 = 0;
	let mut x9_100: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i967e50dd4d3dab34(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
	let t5 = i2fe4c665d2f99699(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_96 = (t5.as_ptr().wrapping_add(96) as *const u32).read_unaligned();
	x9_100 = (t5.as_ptr().wrapping_add(100) as *const u32).read_unaligned();
	let t6 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = x9_100.wrapping_mul(x9_96).wrapping_mul(6u32);
	}
	res = t7;
	return res;
}

/// `wv_px_code`.
pub(super) unsafe fn iee72b981b358870e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<2> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0 = ifc2dc792248371e5(l, lid0, live, x0, x3);
	x5 = ice037572c33bfb1c(l, lid0, live, x0, t0, x4);
	x6 = if0a5a4c89b79c623(l, lid0, live, x0, x5);
	let t1 = i3abc32d4dd4c7f9e(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = ifb066e14d7cc12e7(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = i0f1bf1c1546fc93c(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z2;
		return res;
	}
	let t8 = i363b06b5ed58c25c(l, lid0, live, x0, x5);
	x7 = i2b9699e1792e407b(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10 = ceq_r(x7, t9);
	let t11 = live & t10;
	{
		let t12 = Z2;
		res = bsl_r(t11, t12, res);
		live = live & !t11;
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = words2(x7);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = iac98e9ce7091c25a(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20 = ceq_r(x8, t9);
		let t21: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
		let t22 = splat(x2);
		let t23 = cne_r(t21, t22);
		let t24 = t20 | t23;
		let t25 = live & !t24;
		let mut t26: R<2> = t24;
		if any(&t25) {
			let t27: R<2>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = words2(x8);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = regs2(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i8012ae76150c141c(l, lid0, t25, t33, x8);
			}
			let t34 = !t27;
			t26 = bsl_r(t25, t34, t26);
		}
		let t35 = live & t26;
		{
			let t36 = Z2;
			res = bsl_r(t35, t36, res);
			live = live & !t35;
		}
		if any(&live) {
			let t37: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
			let t38: R<2>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = i5c98f649f3f9f57b(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = regs2(t40);
			} else {
				t38 = i5c98f649f3f9f57b(l, lid0, live, x0, x5);
			}
			let t43: R<2> = R(core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((8u32 & 31) as i32))));
			let t44 = t37 | t43;
			let t45 = splat(1u32);
			let t46 = t44 + t45;
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_parent`.
pub(super) unsafe fn iee7b516e4ee9501a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ib8e24ae35c41914d(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	{
		t2 = bsl_r(t4, x2, t2);
	}
	res = t2;
	return res;
}

/// `sk_group_emit`.
pub(super) unsafe fn iee8fcca0b7354292(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, arg8: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x25: bool = false;
	let mut x26: *const u8 = core::ptr::null();
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x7, mut x16, mut x19, mut x23, mut x28, mut x30, mut x12_0, mut x24_0, mut x12_4, mut x24_4] = [Z2; 10];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x6 = (x0.wrapping_add(8usize) as *const u64).read_unaligned() as u32;
	let t0 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (x0 as *const u64).read_unaligned());
	x7 = splat(2u32.wrapping_add(t0));
	let t1 = iota(x3);
	let t2 = Z2;
	let t3 = ceq_r(t1, t2);
	let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t3[r])));
	{
		if any(&t4) { (x1.wrapping_add((x2 as u64) as usize) as *mut u8).write_unaligned(1u8); }
		if any(&t4) { (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *mut u8).write_unaligned(x6 as u8); }
		let t5: R<2>;
		let t6 = bits(&t4);
		let mut t7 = [0u32; 8];
		let mut t8 = t6;
		while t8 != 0 {
			let j = t8.trailing_zeros() as usize;
			t8 &= t8 - 1;
			let t9 = ic5de1b2bef998174(l, lid0, x1, x2.wrapping_add(2u32), (x0 as *const u64).read_unaligned());
			t7[j] = t9;
		}
		t5 = regs2(t7);
	}
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		x8 = x3;
		loop {
			let t10 = iota(x8);
			let t11 = splat(256u32);
			let t12 = clt_r(t10, t11);
			if !all(&t12) { break; }
			let t13 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let t14 = vmovl_u8(vld1_u8(t13.add(0)));
			let t15: R<2> = R([vmovl_u16(vget_low_u16(t14)), vmovl_u16(vget_high_u16(t14))]);
			let t16 = splat(x2);
			let t17 = t16 + x7;
			let t18 = t17 + t10;
			let t19 = words2(t18);
			stjf_u8(t15, |j| (x1 as *mut u8).add(t19[j] as usize * 1));
			x8 = x8.wrapping_add(x4);
		}
		let mut t20 = live;
		loop {
			let t21 = iota(x8);
			let t22 = splat(256u32);
			let t23 = clt_r(t21, t22);
			t20 = t20 & t23;
			if !any(&t20) { break; }
			let t24 = (x0.wrapping_add(80usize) as *const u8).add((x8 as usize) * 1);
			let mut t25: R<2>;
			if all(&t20) {
				let t26 = vmovl_u8(vld1_u8(t24.add(0)));
				t25 = R([vmovl_u16(vget_low_u16(t26)), vmovl_u16(vget_high_u16(t26))]);
			} else {
				let t27 = ix_on(t20, t21);
				t25 = ld_u8(x0.wrapping_add(80usize) as *const u8, t27, 1);
			}
			let t28 = splat(x2);
			let t29 = t28 + x7;
			let t30 = t29 + t21;
			let t31 = words2(t30);
			stj_u8(t20, t25, |j| (x1 as *mut u8).add(t31[j] as usize * 1));
			let t32 = t20 & live;
			x8 = x8.wrapping_add(x4);
		}
	}
	let t33 = splat(256u32);
	x7 = x7 + t33;
	x9 = 0u32;
	loop {
		if !(x9 < 256u32) { break; }
		x10 = x3.wrapping_add(x9);
		let t34 = iota(x10);
		let t35 = clt_r(t34, t33);
		let mut t36 = Z4;
		let t37 = !t35;
		if any(&t35) {
			let mut t38: R<2>;
			if all(&t35) {
				let t39 = (x0.wrapping_add(336usize) as *const u32).add(x10 as usize);
				t38 = R([vld1q_u32(t39.add(0)), vld1q_u32(t39.add(4))]);
			} else {
				let t40 = ix_on(t35, t34);
				let t41 = x0.wrapping_add(336usize) as *const u32;
				let mut t42 = Z2;
				let t43 = words2(t40);
				t42 = ldj_u32(|j| t41.add(t43[j] as usize) as *const u8);
				t38 = t42;
			}
			let t44 = sx64(t38);
			let t45: R<4>;
			let t46 = bits(&t35);
			if t46.count_ones() <= 2 {
				let t47 = words4(t44);
				let mut t48 = [0u32; 16];
				let mut t49 = t46;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = i421b93e78ad0d1d4(l, lid0, ((t47[8 + j] as u64) << 32 | t47[j] as u64) as i64);
					let t51: u64 = t50;
					t48[j] = t51 as u32;
					t48[8 + j] = (t51 >> 32) as u32;
				}
				t45 = regs4(t48);
			} else {
				t45 = i26baeda43a1752b9(l, lid0, t35, t44);
			}
			t36 = bsl_w(t35, t45, t36);
		}
		{
			let t52 = splat64(0u64);
			t36 = bsl_w(t37, t52, t36);
		}
		x11 = t36;
		let t53 = clt_r(t34, t33);
		let mut t54 = Z2;
		let t55 = !t53;
		if any(&t53) {
			let t56: R<2>;
			let t57 = bits(&t53);
			if t57.count_ones() <= 2 {
				let t58 = words4(x11);
				let mut t59 = [0u32; 8];
				let mut t60 = t57;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t58[8 + j] as u64) << 32 | t58[j] as u64);
					t59[j] = t61;
				}
				t56 = regs2(t59);
			} else {
				t56 = iccde66a80b979156(l, lid0, t53, x11);
			}
			t54 = bsl_r(t53, t56, t54);
		}
		{
			t54 = bsl_r(t55, t2, t54);
		}
		let t62 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t54, x3, x4, arg8);
		let t63 = iota(0u32);
		x12_0 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 8);
		x12_4 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(4) as *const u8, t63, 8);
		let t64 = clt_r(t34, t33);
		let t65: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t64[r])));
		{
			let t66 = splat(x2);
			let t67 = t66 + x7;
			let t68 = t67 + x12_0;
			let t69: R<2>;
			let t70 = bits(&t65);
			if t70.count_ones() <= 2 {
				let t71 = words2(t68);
				let t72 = words4(x11);
				let mut t73 = [0u32; 8];
				let mut t74 = t70;
				while t74 != 0 {
					let j = t74.trailing_zeros() as usize;
					t74 &= t74 - 1;
					let t75 = ic5de1b2bef998174(l, lid0, x1, t71[j], (t72[8 + j] as u64) << 32 | t72[j] as u64);
					t73[j] = t75;
				}
				t69 = regs2(t73);
			} else {
				t69 = i6bfa34284e90deaa(l, lid0, t65, x1, t68, x11);
			}
		}
		x7 = x7 + x12_4;
		x9 = x9.wrapping_add(x4);
	}
	if ((x6) == (0u32)) {
		x13 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
		x14 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), x13 as u64);
		x15 = 0u32;
		loop {
			if !(x15 < x13) { break; }
			let t76: i64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
			let t77 = i421b93e78ad0d1d4(l, lid0, t76);
			let t78 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t77);
			let t79: u64 = (x0.wrapping_add(1360usize).wrapping_add((x15 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
			let t80 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t79);
			x14 = x14.wrapping_add(t78.wrapping_add(t80));
			let t81 = x15;
			x15 = x15.wrapping_add(1u32);
		}
		let t82 = ceq_r(t1, t2);
		let t83: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t82[r])));
		{
			let t84 = splat(x2);
			let t85 = t84 + x7;
			let t86: R<2>;
			let t87 = bits(&t83);
			let t88 = words2(t85);
			let mut t89 = [0u32; 8];
			let mut t90 = t87;
			while t90 != 0 {
				let j = t90.trailing_zeros() as usize;
				t90 &= t90 - 1;
				let t91 = ic5de1b2bef998174(l, lid0, x1, t88[j], x13 as u64);
				t89[j] = t91;
			}
			t86 = regs2(t89);
			x16 = t86;
			x17 = 0u32;
			loop {
				if !(x17 < x13) { break; }
				let t92: R<4>;
				let t93 = bits(&t83);
				let mut t94 = [0u32; 16];
				let mut t95 = t93;
				while t95 != 0 {
					let j = t95.trailing_zeros() as usize;
					t95 &= t95 - 1;
					let t96: i64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t97 = i421b93e78ad0d1d4(l, lid0, t96);
					let t98: u64 = t97;
					t94[j] = t98 as u32;
					t94[8 + j] = (t98 >> 32) as u32;
				}
				t92 = regs4(t94);
				let t99: R<2>;
				let t100 = bits(&t83);
				let t101 = words2(x16);
				let t102 = words4(t92);
				let mut t103 = [0u32; 8];
				let mut t104 = t100;
				while t104 != 0 {
					let j = t104.trailing_zeros() as usize;
					t104 &= t104 - 1;
					let t105 = ic5de1b2bef998174(l, lid0, x1, t101[j], (t102[8 + j] as u64) << 32 | t102[j] as u64);
					t103[j] = t105;
				}
				t99 = regs2(t103);
				let t106: R<2>;
				let t107 = bits(&t83);
				let t108 = words2(t99);
				let mut t109 = [0u32; 8];
				let mut t110 = t107;
				while t110 != 0 {
					let j = t110.trailing_zeros() as usize;
					t110 &= t110 - 1;
					let t111: u64 = (x0.wrapping_add(1360usize).wrapping_add((x17 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					let t112 = ic5de1b2bef998174(l, lid0, x1, t108[j], t111);
					t109[j] = t112;
				}
				t106 = regs2(t109);
				x16 = t106;
				let t113 = x17;
				x17 = x17.wrapping_add(1u32);
			}
		}
		let t114 = splat(x14);
		res = x7 + t114;
		return res;
	}
	if ((x6) == (2u32)) {
		x18 = (x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32;
		x19 = t2;
		x20 = x3;
		loop {
			let t115 = iota(x20);
			let t116 = splat(x18);
			let t117 = clt_r(t115, t116);
			if !all(&t117) { break; }
			let t118 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t119 = ne64(t118, splat64((-1i64) as u64));
			let t120 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t115, 16);
			let t121 = lt64s(splat64(0i64 as u64), t120);
			let t122 = t119 & t121;
			let mut t123 = Z2;
			let t124 = !t122;
			{
				let t125 = splat(1u32);
				t123 = bsl_r(t122, t125, t123);
			}
			{
				t123 = bsl_r(t124, t2, t123);
			}
			x19 = x19 + t123;
			x20 = x20.wrapping_add(x4);
		}
		let mut t126 = live;
		loop {
			let t127 = bits(&t126);
			if t127.count_ones() <= 2 {
				let mut t128 = t127;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = words2(x19);
					let mut x19_j: u32 = t129[j];
					let mut x20_j: u32 = x20.wrapping_add(j as u32);
					loop {
						if !(x20_j < x18) { break; }
						let mut t130: bool = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
						if t130 {
							t130 = (x0.wrapping_add(18768usize).wrapping_add((x20_j as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
						}
						let t131: u32;
						if t130 {
							t131 = 1u32;
						} else {
							t131 = 0u32;
						}
						x19_j = x19_j.wrapping_add(t131);
						x20_j = x20_j.wrapping_add(x4);
					}
					let mut t132 = words2(x19);
					t132[j] = x19_j as u32;
					x19 = regs2(t132);
				}
				break;
			}
			let t133 = iota(x20);
			let t134 = splat(x18);
			let t135 = clt_r(t133, t134);
			t126 = t126 & t135;
			if !any(&t126) { break; }
			let t136 = ix_on(t126, t133);
			let t137 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t136, 16);
			let t138 = ne64(t137, splat64((-1i64) as u64));
			let t139 = ix_on(t126, t133);
			let t140 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t139, 16);
			let t141 = lt64s(splat64(0i64 as u64), t140);
			let t142 = t138 & t141;
			let mut t143 = Z2;
			let t144 = t126 & t142;
			let t145 = t126 & !t142;
			{
				let t146 = splat(1u32);
				t143 = bsl_r(t144, t146, t143);
			}
			{
				t143 = bsl_r(t145, t2, t143);
			}
			let t147 = x19 + t143;
			x19 = bsl_r(t126, t147, x19);
			let t148 = t126 & live;
			x20 = x20.wrapping_add(x4);
		}
		let t149 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x19, x3, x4, arg8);
		x19 = splat(t149);
		let t150 = ceq_r(t1, t2);
		let t151: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t150[r])));
		{
			let t152 = splat(x2);
			let t153 = t152 + x7;
			let t154: R<2>;
			let t155 = bits(&t151);
			let t156 = words2(t153);
			let t157 = words2(x19);
			let mut t158 = [0u32; 8];
			let mut t159 = t155;
			while t159 != 0 {
				let j = t159.trailing_zeros() as usize;
				t159 &= t159 - 1;
				let t160 = ic5de1b2bef998174(l, lid0, x1, t156[j], (t157[j] as usize).wrapping_mul(1) as u64);
				t158[j] = t160;
			}
			t154 = regs2(t158);
		}
		let t161 = cat_w(lo(x19), Z2);
		let t162 = iccde66a80b979156(l, lid0, splat(u32::MAX), t161);
		x7 = x7 + t162;
		x21 = 0u32;
		loop {
			if !(x21 < x18) { break; }
			x22 = x3.wrapping_add(x21);
			let t163 = iota(x22);
			let t164 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t165 = ne64(t164, splat64((-1i64) as u64));
			let t166 = splat(x18);
			let t167 = clt_r(t163, t166);
			let t168 = t167 & t165;
			let t169 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t163, 16);
			let t170 = lt64s(splat64(0i64 as u64), t169);
			x23 = t168 & t170;
			let mut t171 = Z2;
			let t172 = !x23;
			if any(&x23) {
				let t173 = ix_on(x23, t163);
				let t174 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t173, 16);
				let t175: R<2>;
				let t176 = bits(&x23);
				if t176.count_ones() <= 2 {
					let t177 = words4(t174);
					let mut t178 = [0u32; 8];
					let mut t179 = t176;
					while t179 != 0 {
						let j = t179.trailing_zeros() as usize;
						t179 &= t179 - 1;
						let t180 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t177[8 + j] as u64) << 32 | t177[j] as u64);
						t178[j] = t180;
					}
					t175 = regs2(t178);
				} else {
					t175 = iccde66a80b979156(l, lid0, x23, t174);
				}
				let t181 = ix_on(x23, t163);
				let t182 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t181, 16);
				let t183: R<2>;
				let t184 = bits(&x23);
				if t184.count_ones() <= 2 {
					let t185 = words4(t182);
					let mut t186 = [0u32; 8];
					let mut t187 = t184;
					while t187 != 0 {
						let j = t187.trailing_zeros() as usize;
						t187 &= t187 - 1;
						let t188 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), (t185[8 + j] as u64) << 32 | t185[j] as u64);
						t186[j] = t188;
					}
					t183 = regs2(t186);
				} else {
					t183 = iccde66a80b979156(l, lid0, x23, t182);
				}
				let t189 = t175 + t183;
				t171 = bsl_r(x23, t189, t171);
			}
			{
				t171 = bsl_r(t172, t2, t171);
			}
			let t190 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t171, x3, x4, arg8);
			let t191 = iota(0u32);
			x24_0 = ld_u32((t190.as_ptr() as *const u8) as *const u8, t191, 8);
			x24_4 = ld_u32((t190.as_ptr() as *const u8).wrapping_add(4) as *const u8, t191, 8);
			let t192: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), x23[r])));
			if any(&t192) {
				let t193 = splat(x2);
				let t194 = t193 + x7;
				let t195 = t194 + x24_0;
				let t196 = ix_on(t192, t163);
				let t197 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t196, 16);
				let t198: R<2>;
				let t199 = bits(&t192);
				if t199.count_ones() <= 2 {
					let t200 = words2(t195);
					let t201 = words4(t197);
					let mut t202 = [0u32; 8];
					let mut t203 = t199;
					while t203 != 0 {
						let j = t203.trailing_zeros() as usize;
						t203 &= t203 - 1;
						let t204 = ic5de1b2bef998174(l, lid0, x1, t200[j], (t201[8 + j] as u64) << 32 | t201[j] as u64);
						t202[j] = t204;
					}
					t198 = regs2(t202);
				} else {
					t198 = i6bfa34284e90deaa(l, lid0, t192, x1, t195, t197);
				}
				let t205 = ix_on(t192, t163);
				let t206 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t205, 16);
				let t207: R<2>;
				let t208 = bits(&t192);
				if t208.count_ones() <= 2 {
					let t209 = words2(t198);
					let t210 = words4(t206);
					let mut t211 = [0u32; 8];
					let mut t212 = t208;
					while t212 != 0 {
						let j = t212.trailing_zeros() as usize;
						t212 &= t212 - 1;
						let t213 = ic5de1b2bef998174(l, lid0, x1, t209[j], (t210[8 + j] as u64) << 32 | t210[j] as u64);
						t211[j] = t213;
					}
					t207 = regs2(t211);
				} else {
					t207 = i6bfa34284e90deaa(l, lid0, t192, x1, t198, t206);
				}
			}
			x7 = x7 + x24_4;
			x21 = x21.wrapping_add(x4);
		}
		res = x7;
		return res;
	}
	x25 = x6 == 1u32;
	let t214: *const u8;
	if x25 {
		t214 = x0.wrapping_add(2384usize);
	} else {
		t214 = x0.wrapping_add(51536usize);
	}
	x26 = t214;
	let t215: u32;
	if x25 {
		t215 = 4096u32;
	} else {
		t215 = 8192u32;
	}
	x27 = t215;
	x28 = t2;
	x29 = x3;
	loop {
		let t216 = iota(x29);
		let t217 = splat(x27);
		let t218 = clt_r(t216, t217);
		if !all(&t218) { break; }
		let t219 = (x26 as *const u32).add(x29 as usize);
		let t220: R<2> = R([vld1q_u32(t219.add(0)), vld1q_u32(t219.add(4))]);
		let t221 = cne_r(t220, t2);
		let mut t222 = Z2;
		let t223 = !t221;
		{
			let t224 = splat(1u32);
			t222 = bsl_r(t221, t224, t222);
		}
		{
			t222 = bsl_r(t223, t2, t222);
		}
		x28 = x28 + t222;
		x29 = x29.wrapping_add(x4);
	}
	let mut t225 = live;
	loop {
		let t226 = bits(&t225);
		if t226.count_ones() <= 2 {
			let mut t227 = t226;
			while t227 != 0 {
				let j = t227.trailing_zeros() as usize;
				t227 &= t227 - 1;
				let t228 = words2(x28);
				let mut x28_j: u32 = t228[j];
				let mut x29_j: u32 = x29.wrapping_add(j as u32);
				loop {
					if !(x29_j < x27) { break; }
					let t229: u32;
					if (((x26.wrapping_add((((x29_j) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
						t229 = 1u32;
					} else {
						t229 = 0u32;
					}
					x28_j = x28_j.wrapping_add(t229);
					x29_j = x29_j.wrapping_add(x4);
				}
				let mut t230 = words2(x28);
				t230[j] = x28_j as u32;
				x28 = regs2(t230);
			}
			break;
		}
		let t231 = iota(x29);
		let t232 = splat(x27);
		let t233 = clt_r(t231, t232);
		t225 = t225 & t233;
		if !any(&t225) { break; }
		let mut t234: R<2>;
		if all(&t225) {
			let t235 = (x26 as *const u32).add(x29 as usize);
			t234 = R([vld1q_u32(t235.add(0)), vld1q_u32(t235.add(4))]);
		} else {
			let t236 = ix_on(t225, t231);
			let t237 = x26 as *const u32;
			let mut t238 = Z2;
			let t239 = words2(t236);
			t238 = ldj_u32(|j| t237.add(t239[j] as usize) as *const u8);
			t234 = t238;
		}
		let t240 = cne_r(t234, t2);
		let mut t241 = Z2;
		let t242 = t225 & t240;
		let t243 = t225 & !t240;
		{
			let t244 = splat(1u32);
			t241 = bsl_r(t242, t244, t241);
		}
		{
			t241 = bsl_r(t243, t2, t241);
		}
		let t245 = x28 + t241;
		x28 = bsl_r(t225, t245, x28);
		let t246 = t225 & live;
		x29 = x29.wrapping_add(x4);
	}
	let t247 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), x28, x3, x4, arg8);
	x28 = splat(t247);
	let t248 = ceq_r(t1, t2);
	let t249: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x1 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t248[r])));
	{
		let t250 = splat(x2);
		let t251 = t250 + x7;
		let t252: R<2>;
		let t253 = bits(&t249);
		let t254 = words2(t251);
		let t255 = words2(x28);
		let mut t256 = [0u32; 8];
		let mut t257 = t253;
		while t257 != 0 {
			let j = t257.trailing_zeros() as usize;
			t257 &= t257 - 1;
			let t258 = ic5de1b2bef998174(l, lid0, x1, t254[j], (t255[j] as usize).wrapping_mul(1) as u64);
			t256[j] = t258;
		}
		t252 = regs2(t256);
		x30 = t252;
		if x25 {
			let t259: R<4>;
			let t260 = bits(&t249);
			let mut t261 = [0u32; 16];
			let mut t262 = t260;
			while t262 != 0 {
				let j = t262.trailing_zeros() as usize;
				t262 &= t262 - 1;
				let t263 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
				let t264: u64 = t263;
				t261[j] = t264 as u32;
				t261[8 + j] = (t264 >> 32) as u32;
			}
			t259 = regs4(t261);
			let t265: R<2>;
			let t266 = bits(&t249);
			let t267 = words2(x30);
			let t268 = words4(t259);
			let mut t269 = [0u32; 8];
			let mut t270 = t266;
			while t270 != 0 {
				let j = t270.trailing_zeros() as usize;
				t270 &= t270 - 1;
				let t271 = ic5de1b2bef998174(l, lid0, x1, t267[j], (t268[8 + j] as u64) << 32 | t268[j] as u64);
				t269[j] = t271;
			}
			t265 = regs2(t269);
		}
	}
	let t272 = cat_w(lo(x28), Z2);
	let t273 = iccde66a80b979156(l, lid0, splat(u32::MAX), t272);
	let t274: u32;
	if x25 {
		let t275 = i421b93e78ad0d1d4(l, lid0, (x0.wrapping_add(24usize) as *const i64).read_unaligned());
		t274 = i9aad63a0f8b8847a(l, lid0, splat(u32::MAX), t275);
	} else {
		t274 = 0u32;
	}
	let t276 = splat(t274);
	let t277 = t273 + t276;
	x7 = x7 + t277;
	res = ia4c3a1814736d2f9(l, lid0, x26, x27, x1, x2, x7, x3, x4, arg8);
	return res;
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `src_diff`.
pub(super) unsafe fn ief14ea44ae8deec8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let [mut x2, mut x3, mut x4_44, mut x4_64] = [Z2; 4];
	let mut x4_0 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = live & t3;
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 40);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words4(t6);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = t13 as u32;
			}
			t7 = regs2(t11);
		} else {
			t7 = i3a9a1e2bf6fa96be(l, lid0, t4, t6, x1);
		}
		res = bsl_r(t4, t7, res);
		live = live & !t4;
	}
	if any(&live) {
		let t14 = i936d551614ac20db(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let t15 = iota(0u32);
		let t16 = ix_on(live, t15);
		x4_0 = ld_u64((t14.as_ptr() as *const u8) as *const u8, t16, 80);
		let t17 = addrs_w(x4_0, live);
		let t18 = ix_on(live, t15);
		x4_44 = ld_u32((t14.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 80);
		let t19 = ix_on(live, t15);
		let t20 = ld_u8((t14.as_ptr() as *const u8).wrapping_add(64) as *const u8, t19, 80);
		x4_64 = tst_r(t20, t20);
		let mut t21 = Z2;
		let t22 = live & x3;
		let t23 = live & !x3;
		{
			let t24 = splat((-1i32) as u32);
			t21 = bsl_r(t22, t24, t21);
		}
		if any(&t23) {
			let mut t25 = Z2;
			let t26 = t23 & x4_64;
			let t27 = t23 & !x4_64;
			if any(&t26) {
				let t28 = x2 - x4_44;
				let t29: R<2>;
				let t30 = bits(&t26);
				if t30.count_ones() <= 2 {
					let t31 = words4(x4_0);
					let t32 = words2(t28);
					let mut t33 = [0u32; 8];
					let mut t34 = t30;
					while t34 != 0 {
						let j = t34.trailing_zeros() as usize;
						t34 &= t34 - 1;
						let t35 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j]);
						t33[j] = t35 as u32;
					}
					t29 = regs2(t33);
				} else {
					t29 = i3a9a1e2bf6fa96be(l, lid0, t26, x4_0, t28);
				}
				t25 = bsl_r(t26, t29, t25);
			}
			{
				let t36 = splat(1i32 as u32);
				t25 = bsl_r(t27, t36, t25);
			}
			t21 = bsl_r(t23, t25, t21);
		}
		res = bsl_r(live, t21, res);
		live = live & !live;
	}
	res
}

/// `clif_col_at`.
pub(super) unsafe fn ief37e0268e2e6fe0(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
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
	x12 = i99da79998611ed9f(l, lid0, live, x11);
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

/// `clif_f16_end`.
pub(super) unsafe fn ief8c10e3a5df0f8b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = id421588afdbe737e(l, lid0, live, x0, x1, x2);
	let t0 = ia56642b7aee7f135(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `layer_of`.
pub(super) unsafe fn ief9a5e5d927dcf60(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 80]; 8] {
	let mut x3 = [[0u8; 80]; 8];
	let mut x2 = Z4;
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	x2 = i09ae6b003498f218(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i2f5f39f1efc582e8(l, lid0, live, x0);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = idf1bf0d3e4699a50(l, lid0, live, x2);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t7 = words2(t2);
		stj_u8(t5, t6, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t7[j] as usize * 80));
		let t8 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words2(t2);
		stj_u64(t5, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11: R<2>;
		let t12 = bits(&t5);
		if t12.count_ones() <= 2 {
			let t13 = words4(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ia1d39e564367d042(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = i6f108149736d4ed5(l, lid0, t5, x2);
		}
		let t17 = words2(t2);
		stj_u32(t5, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(t5, t2);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t18, 80);
		let t20: R<2>;
		let t21 = bits(&t5);
		if t21.count_ones() <= 2 {
			let t22 = words4(x0);
			let t23 = words2(t19);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i66b3d4aeaecfe11a(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j]);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = ic22eaedf5ac4dfc6(l, lid0, t5, x0, t19);
		}
		let t27 = words2(t2);
		stj_u32(t5, t20, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t27[j] as usize * 80));
		let t28 = ix_on(t5, t2);
		let t29 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t28, 80);
		let t30: R<2>;
		let t31 = bits(&t5);
		if t31.count_ones() <= 2 {
			let t32 = words4(x2);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = ib982d6185cf64269(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8);
				t33[j] = t35;
			}
			t30 = regs2(t33);
		} else {
			t30 = ibac6f3f262721009(l, lid0, t5, x2);
		}
		let t36 = t29 + t30;
		let t37 = words2(t2);
		stj_u32(t5, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = x2 + splat64(344u64);
		let t39: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t40 = ldj_u32(|j| (t39[j] as *const u8) as *const u8);
		let t41 = words2(t2);
		stj_u32(t5, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t41[j] as usize * 80));
		let t42 = x2 + splat64(348u64);
		let t43: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t44 = ldj_u32(|j| (t43[j] as *const u8) as *const u8);
		let t45 = words2(t2);
		stj_u32(t5, t44, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t45[j] as usize * 80));
		let t46 = x2 + splat64(344u64);
		let t47: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t48 = t46 + splat64(48u64);
		let t49: [usize; 8] = core::array::from_fn(|j| t47[j].wrapping_add(48u64 as u64 as usize));
		let t50 = words2(t2);
		stj_u64(t5, t48, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t50[j] as usize * 80));
		let t51 = splat64(0u64);
		let t52 = words2(t2);
		stj_u64(t5, t51, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t52[j] as usize * 80));
		let t53 = Z2;
		let t54 = words2(t2);
		stj_u32(t5, t53, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t54[j] as usize * 80));
		let t55 = words2(t5);
		for j in 0..8 { if t55[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !t5;
	}
	if any(&live) {
		let t56 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t57 = words2(t2);
		stj_u8(live, t56, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t57[j] as usize * 80));
		let t58 = x2 + splat64(336u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
		let t60 = ldj_u64(|j| (t59[j] as *const u8) as *const u8);
		let t61 = x2 + t60;
		let t62 = words2(t2);
		stj_u64(live, t61, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t62[j] as usize * 80));
		let t63 = x2 + splat64(344u64);
		let t64: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t65 = ldj_u64(|j| (t64[j] as *const u8) as *const u8);
		let t66 = x2 + t65;
		let t67 = words2(t2);
		stj_u64(live, t66, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t67[j] as usize * 80));
		let t68 = x2 + splat64(352u64);
		let t69: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
		let t70 = ldj_u64(|j| (t69[j] as *const u8) as *const u8);
		let t71 = x2 + t70;
		let t72 = words2(t2);
		stj_u64(live, t71, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t72[j] as usize * 80));
		let t73 = ix_on(live, t2);
		let t74 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t73, 80);
		let t75: R<2>;
		let t76 = bits(&live);
		if t76.count_ones() <= 2 {
			let t77 = words4(t74);
			let mut t78 = [0u32; 8];
			let mut t79 = t76;
			while t79 != 0 {
				let j = t79.trailing_zeros() as usize;
				t79 &= t79 - 1;
				let t80 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8);
				t78[j] = t80;
			}
			t75 = regs2(t78);
		} else {
			t75 = ied1a1717c6a5b3c8(l, lid0, live, t74);
		}
		let t81 = words2(t2);
		stj_u32(live, t75, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t81[j] as usize * 80));
		let t82 = x2 + splat64(444u64);
		let t83: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
		let t84 = ldj_u32(|j| (t83[j] as *const u8) as *const u8);
		let t85 = words2(t2);
		stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t85[j] as usize * 80));
		let t86 = ix_on(live, t2);
		let t87 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t86, 80);
		let t88 = Z2;
		let t89 = cne_r(t87, t88);
		let t90 = x2 + splat64(392u64);
		let t91: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t92 = ldj_u64(|j| (t91[j] as *const u8) as *const u8);
		let t93 = ne64(t92, splat64(0u64));
		let t94 = t89 & t93;
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		{
			let t98 = x2 + splat64(392u64);
			let t99: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
			let t100 = ldj_u64(|j| (t99[j] as *const u8) as *const u8);
			let t101 = x2 + t100;
			t95 = bsl_w(t96, t101, t95);
		}
		{
			let t102 = splat64(0u64);
			t95 = bsl_w(t97, t102, t95);
		}
		let t103 = words2(t2);
		stj_u64(live, t95, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t103[j] as usize * 80));
		let t104: R<2>;
		let t105 = bits(&live);
		if t105.count_ones() <= 2 {
			let t106 = words4(x2);
			let mut t107 = [0u32; 8];
			let mut t108 = t105;
			while t108 != 0 {
				let j = t108.trailing_zeros() as usize;
				t108 &= t108 - 1;
				let t109 = i6660b36bab760404(l, lid0, splat(u32::MAX), ((t106[8 + j] as u64) << 32 | t106[j] as u64) as usize as *const u8);
				t107[j] = t109;
			}
			t104 = regs2(t107);
		} else {
			t104 = i46ef57e543a83427(l, lid0, live, x2);
		}
		let t110 = words2(t2);
		stj_u32(live, t104, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t110[j] as usize * 80));
		let t111 = ix_on(live, t2);
		let t112 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t111, 80);
		let t113 = t112 + splat64(4u64);
		let t114 = lda_u32(t113, live);
		let t115 = splat(64u32);
		let t116 = t114 & t115;
		let t117 = cne_r(t116, t88);
		let mut t118 = Z2;
		let t119 = live & t117;
		let t120 = live & !t117;
		if any(&t119) {
			let t121 = ix_on(t119, t2);
			let t122 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t121, 80);
			let t123 = t122 + splat64(208u64);
			let t124 = lda_u32(t123, t119);
			t118 = bsl_r(t119, t124, t118);
		}
		{
			let t125 = splat(4294967295u32);
			t118 = bsl_r(t120, t125, t118);
		}
		let t126 = words2(t2);
		stj_u32(live, t118, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t126[j] as usize * 80));
		let t127 = x2 + splat64(432u64);
		let t128: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t129 = ldj_u32(|j| (t128[j] as *const u8) as *const u8);
		let t130 = words2(t2);
		stj_u32(live, t129, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t130[j] as usize * 80));
		let t131 = x2 + splat64(436u64);
		let t132: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
		let t133 = ldj_u32(|j| (t132[j] as *const u8) as *const u8);
		let t134 = words2(t2);
		stj_u32(live, t133, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t134[j] as usize * 80));
		let t135 = x2 + splat64(432u64);
		let t136: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
		let t137 = t135 + splat64(48u64);
		let t138: [usize; 8] = core::array::from_fn(|j| t136[j].wrapping_add(48u64 as u64 as usize));
		let t139 = words2(t2);
		stj_u64(live, t137, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t139[j] as usize * 80));
		let t140 = words2(live);
		for j in 0..8 { if t140[j] != 0 { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		live = live & !live;
	}
	res
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `fx_own`.
pub(super) unsafe fn iefb6063232ccadc4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = iac98e9ce7091c25a(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32(-3))));
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t4, 88);
	let t6 = ceq_r(t2, t5);
	let t7 = t1 & t6;
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		let t11: R<2> = R(core::array::from_fn(|r| vandq_u32(x3[r], vdupq_n_u32(7u32))));
		t8 = bsl_r(t9, t11, t8);
	}
	{
		t8 = bsl_r(t10, t0, t8);
	}
	res = t8;
	return res;
}

/// `wv_writes`.
pub(super) unsafe fn ieff45cb2eb5b3c2b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x0, t0);
	let t2 = splat(4294967294u32);
	let t3 = cne_r(x0, t2);
	let t4 = t1 & t3;
	let t5 = splat(4294967293u32);
	let t6 = cne_r(x0, t5);
	let t7 = t4 & t6;
	let t8 = splat(4294967292u32);
	let t9 = cne_r(x0, t8);
	res = t7 & t9;
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn if01c0561c98fa0d0(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i35bc10ea8643afa1(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `wv_of_stratum`.
pub(super) unsafe fn if025995964fe273d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> bool {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x3 = (x1.wrapping_add(328usize) as *const u32).read_unaligned();
	let mut t0: bool = x3 == 4294967295u32;
	if !t0 {
		let t1 = i62155d9512bf46fa(l, lid0, live, x0, x2);
		t0 = (x0.wrapping_add((t1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == x3;
	}
	res = t0;
	return res;
}

/// `state_end`.
pub(super) unsafe fn if026991bc18d4f25(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = Z2;
		t2 = bsl_r(t3, t5, t2);
	}
	if any(&t4) {
		let t6 = i65a42414a609f36e(l, lid0, t4, x0, x1);
		let t7 = iota(0u32);
		let t8 = ix_on(t4, t7);
		let t9 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		t2 = bsl_r(t4, t9, t2);
	}
	res = t2;
	return res;
}

/// `text_len`.
pub(super) unsafe fn if07a14d06792504b(l: &Launch, lid0: u32, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = idfd99ab8a85b85a5(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn if08e35f1cfba5c48(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ib18d3d1961d02e55(l, lid0, live, x0, x1, x2);
	let t1 = ief9a5e5d927dcf60(l, lid0, live, x0, t0);
	res = id32b86ce211559fa(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `st_op`.
#[inline]
pub(super) unsafe fn if0a5a4c89b79c623(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `layer_entries`.
pub(super) unsafe fn if0d8b5b59f0be40f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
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
	{
		let t7 = Z2;
		t4 = bsl_r(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, t6);
		t4 = bsl_r(t6, t11, t4);
	}
	res = t4;
	return res;
}

/// `wv_end`.
pub(super) unsafe fn if13544873f84bf1e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = i72803df6c5acb82f(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = i57573a10148c7564(l, lid0, live, t6, x7);
	let t8 = i9bf1d2051ef4eca5(l, lid0, live, t7);
	let t9 = !t8;
	let t10 = live & t9;
	{
		let t11 = splat(4294967295u32);
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12: R<2>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = words2(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = if0a5a4c89b79c623(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = i57573a10148c7564(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20 = ceq_r(t12, t19);
		let t21 = live & t20;
		{
			let t22 = splat(4294967294u32);
			res = bsl_r(t21, t22, res);
			live = live & !t21;
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<2>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = words2(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = regs2(t27);
			} else {
				t24 = i5ea6efd146c1e7fe(l, lid0, live, x0, x6);
			}
			let t30 = ceq_r(t24, t1);
			let t31 = live & t30;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = words2(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = regs2(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3235ebf0dfd9f4aa(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40 = t32 + t39;
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = bsl_r(t31, t42, x8);
			}
			let t43 = live & !t30;
			if any(&t43) {
				let t44: R<2>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = words2(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = regs2(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = id903ea0259d66032(l, lid0, t43, t50, x7);
				}
				let t51: R<2>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = words2(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = regs2(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1a46d011370c78c3(l, lid0, t43, t57, t44);
				}
				x9 = bsl_r(t43, t51, x9);
				let t58 = ceq_r(x9, t23);
				let t59 = t43 & !t58;
				let mut t60: R<2> = t58;
				if any(&t59) {
					let t61: R<2>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = words2(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = regs2(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = iac98e9ce7091c25a(l, lid0, t59, t67, x9, 4u32);
					}
					let t68 = ceq_r(t61, t23);
					t60 = bsl_r(t59, t68, t60);
				}
				let t69 = t43 & t60;
				{
					let t70 = splat(4294967293u32);
					res = bsl_r(t69, t70, res);
					live = live & !t69;
				}
				let t71 = t43 & live;
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = words2(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = regs2(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = iac98e9ce7091c25a(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = bsl_r(t71, t72, x8);
				}
			}
			if any(&live) {
				let t79 = ceq_r(x8, t23);
				let t80: R<2> = R(core::array::from_fn(|r| vshlq_u32(x8[r], vdupq_n_s32(-3))));
				let t81 = splat(x5);
				let t82 = cne_r(t80, t81);
				let t83 = t79 | t82;
				let t84 = live & t83;
				{
					res = bsl_r(t84, t23, res);
					live = live & !t84;
				}
				if any(&live) {
					let t85 = cne_r(x9, t23);
					let t86 = live & t85;
					let mut t87: R<2> = t85;
					if any(&t86) {
						let t88: R<2>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = words2(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = regs2(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ib20786128e90e4c4(l, lid0, t86, t94, x7);
						}
						t87 = bsl_r(t86, t88, t87);
					}
					let t95 = live & t87;
					if any(&t95) {
						let t96: R<2>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = words2(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = regs2(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = iac98e9ce7091c25a(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103 = ceq_r(x10, t23);
						let mut t104 = Z2;
						let t105 = t95 & t103;
						let t106 = t95 & !t103;
						{
							t104 = bsl_r(t105, t23, t104);
						}
						if any(&t106) {
							let t107: R<2>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = words2(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = regs2(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = iac98e9ce7091c25a(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = bsl_r(t106, t107, t104);
						}
						x11 = t104;
						let t114 = ceq_r(x11, t23);
						let t115: R<2> = R(core::array::from_fn(|r| vshlq_u32(x11[r], vdupq_n_s32(-3))));
						let t116 = splat(x5);
						let t117 = cne_r(t115, t116);
						let t118 = t114 | t117;
						let t119 = t95 & t118;
						{
							let t120 = splat(4294967292u32);
							res = bsl_r(t119, t120, res);
							live = live & !t119;
						}
					}
					if any(&live) {
						let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(x8[r], vdupq_n_u32(7u32))));
						res = bsl_r(live, t121, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `sk_bucket`.
#[inline]
pub(super) unsafe fn if13626cb31185d47(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (x0.wrapping_shr(8u64 as u32) & 255u64) as u32;
	return res;
}

