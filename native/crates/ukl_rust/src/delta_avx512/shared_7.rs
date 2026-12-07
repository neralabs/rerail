//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i142ab68c755211de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> R<1> {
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
			    (x0.wrapping_add(160usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t11)[j]);
			}
			let t13 = splat64(x0 as usize as u64);
			let t14 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
			let t15 = i72b07e6ed00a2552(l, lid0, t3, t13, x0.wrapping_add(16usize), x2, t14);
			let t16 = splat(0i32 as u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vbicq_u32(t3[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20 = splat64(x0 as usize as u64);
				let t21 = i2f7687a6a1b3ff86(l, lid0, t18, t20, x0.wrapping_add(16usize), x2);
				t19 = R([vbslq_u32(t18[0], t21[0], t19[0])]);
			}
			let t22: R<1> = R([vandq_u32(t3[0], t19[0])]);
			if any(&t22) {
				t6 = R([vorrq_u32(t6[0], t22[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
			if any(&t23) {
				let t24 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
				let t25 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
				let t26 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
				let t27 = i019cd5da567ca065(l, lid0, t23, t24, t25, t26, x0.wrapping_add(16usize), x2);
				let t28: R<1> = R([vandq_u32(t23[0], t27[0])]);
				if any(&t28) {
					let t29: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i21203812a1f9c2ac(l, lid0, t28, t29, 1u32);
					res = R([vbslq_u32(t28[0], x2[0], res[0])]);
					live = R([vbicq_u32(live[0], t28[0])]);
				}
				let t30: R<1> = R([vbicq_u32(vandq_u32(t23[0], live[0]), t6[0])]);
				if any(&t30) {
					let t31: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
					i0186ffa9e6534cc4(l, lid0, t30, t31, 1u32);
				}
			}
			t3 = R([vandq_u32(t3[0], live[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t0[0], live[0]), t2[0])]);
		if any(&t32) {
			let mut t33 = t32;
			loop {
				let t34 = splat(if (x0.wrapping_add(160usize) as *const u32).read_unaligned() < (x0.wrapping_add(164usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
				t33 = R([vandq_u32(t33[0], t34[0])]);
				if !any(&t33) { break; }
				let mut t35 = Z1;
				let t36: R<1>;
				if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (1u32)) {
					let t37: R<1>;
					let t38 = bits(&t33);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t39[j] = t41;
						}
						t37 = core::mem::transmute::<[u32; 16], R<1>>(t39);
					} else {
						let t42 = i865fa900732b7e2f(l, lid0, t33, (x0.wrapping_add(16usize) as *const *const u8).read_unaligned(), 0u32, (x0.wrapping_add(156usize) as *const u32).read_unaligned(), (x0.wrapping_add(160usize) as *const u32).read_unaligned());
						t37 = splat(t42);
					}
					t36 = t37;
				} else {
					let t43: R<1>;
					if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (4u32)) {
						let t44: R<1>;
						let t45 = bits(&t33);
						if t45.count_ones() <= 2 {
							let mut t46 = [0u32; 16];
							let mut t47 = t45;
							while t47 != 0 {
								let j = t47.trailing_zeros() as usize;
								t47 &= t47 - 1;
								let t48 = i46bbd718f10b34e1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t46[j] = t48;
							}
							t44 = core::mem::transmute::<[u32; 16], R<1>>(t46);
						} else {
							let t49 = i46bbd718f10b34e1(l, lid0, t33, x0, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
							t44 = splat(t49);
						}
						t43 = t44;
					} else {
						let t50: R<1>;
						if (((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (5u32)) {
							let t51: R<2>;
							let t52 = bits(&t33);
							if t52.count_ones() <= 2 {
								let mut t53 = [0u32; 32];
								let mut t54 = t52;
								while t54 != 0 {
									let j = t54.trailing_zeros() as usize;
									t54 &= t54 - 1;
									let t55: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
									let t56 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), t55, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
									let t57: u64 = t56 as u64;
									t53[j] = t57 as u32;
									t53[16 + j] = (t57 >> 32) as u32;
								}
								t51 = core::mem::transmute::<[u32; 32], R<2>>(t53);
							} else {
								let t58: *const u8 = (x0.wrapping_add(16usize).wrapping_add(32usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned() as u64) as usize);
								let t59 = i69b7e33750a67faf(l, lid0, t33, t58, (x0.wrapping_add(160usize) as *const u32).read_unaligned());
								t51 = splat64(t59 as u64);
							}
							let t60: R<1> = R([t51[0]]);
							let t61 = splat((x0.wrapping_add(16usize).wrapping_add(44usize) as *const u32).read_unaligned());
							t50 = R([vaddq_u32(t61[0], t60[0])]);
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
				let t64: R<1> = R([vcltq_u32(x3[0], t63[0])]);
				let t65 = splat((x0.wrapping_add(16usize).wrapping_add(48usize) as *const u32).read_unaligned());
				let t66: R<1> = R([vcgeq_u32(x3[0], t65[0])]);
				let t67: R<1> = R([vorrq_u32(t64[0], t66[0])]);
				let t68: R<1> = R([vandq_u32(t33[0], t67[0])]);
				if any(&t68) {
					t35 = R([vorrq_u32(t35[0], t68[0])]);
				}
				let t69: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t35[0])]);
				if any(&t69) {
					let mut t70 = splat(if (x0.wrapping_add(152usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if ((((x0.wrapping_add(152usize) as *const u32).read_unaligned()) == (0u32))) {
						let t71 = splat64(x0 as usize as u64);
						let t72 = splat((x0.wrapping_add(168usize) as *const u32).read_unaligned());
						let t73 = i72b07e6ed00a2552(l, lid0, t69, t71, x0.wrapping_add(16usize), x3, t72);
						let t74 = splat(0i32 as u32);
						t70 = R([vcneq_u32(t73[0], t74[0])]);
					}
					let t75: R<1> = R([vandq_u32(t69[0], t70[0])]);
					if any(&t75) {
						if any(&t75) { (x0.wrapping_add(160usize) as *mut u32).write_unaligned((x0.wrapping_add(164usize) as *const u32).read_unaligned()); }
						t35 = R([vorrq_u32(t35[0], t75[0])]);
					}
					let t76: R<1> = R([vbicq_u32(vandq_u32(t69[0], live[0]), t35[0])]);
					if any(&t76) {
						let t77 = splat64(x0 as usize as u64);
						let t78 = splat((x0.wrapping_add(136usize) as *const u32).read_unaligned());
						let t79 = i72b07e6ed00a2552(l, lid0, t76, t77, x0.wrapping_add(16usize), x3, t78);
						let t80 = splat(0i32 as u32);
						let t81: R<1> = R([vcneq_u32(t79[0], t80[0])]);
						let t82: R<1> = R([vbicq_u32(t76[0], t81[0])]);
						let mut t83: R<1> = t81;
						if any(&t82) {
							let t84 = splat64(x0 as usize as u64);
							let t85 = i2f7687a6a1b3ff86(l, lid0, t82, t84, x0.wrapping_add(16usize), x3);
							t83 = R([vbslq_u32(t82[0], t85[0], t83[0])]);
						}
						let t86: R<1> = R([vandq_u32(t76[0], t83[0])]);
						if any(&t86) {
							let t87: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
							i21203812a1f9c2ac(l, lid0, t86, t87, 1u32);
							t35 = R([vorrq_u32(t35[0], t86[0])]);
						}
						let t88: R<1> = R([vbicq_u32(vandq_u32(t76[0], live[0]), t35[0])]);
						if any(&t88) {
							let t89 = splat64((x0 as *const *const u8).read_unaligned() as usize as u64);
							let t90 = splat((x0.wrapping_add(140usize) as *const u32).read_unaligned());
							let t91 = splat((x0.wrapping_add(144usize) as *const u32).read_unaligned());
							let t92 = i019cd5da567ca065(l, lid0, t88, t89, t90, t91, x0.wrapping_add(16usize), x3);
							let t93: R<1> = R([vandq_u32(t88[0], t92[0])]);
							if any(&t93) {
								let t94: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i21203812a1f9c2ac(l, lid0, t93, t94, 1u32);
								res = R([vbslq_u32(t93[0], x3[0], res[0])]);
								live = R([vbicq_u32(live[0], t93[0])]);
							}
							let t95: R<1> = R([vbicq_u32(vandq_u32(t88[0], live[0]), t35[0])]);
							if any(&t95) {
								let t96: *const u8 = (x0.wrapping_add(16usize).wrapping_add(72usize) as *const *const u8).read_unaligned();
								i0186ffa9e6534cc4(l, lid0, t95, t96, 1u32);
							}
						}
					}
				}
				t33 = R([vandq_u32(t33[0], live[0])]);
			}
			let t97: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t2[0])]);
			if any(&t97) {
				if (((x0.wrapping_add(148usize) as *const u32).read_unaligned()) == (4294967295u32)) {
					let t98 = splat(4294967295u32);
					res = R([vbslq_u32(t97[0], t98[0], res[0])]);
					live = R([vbicq_u32(live[0], t97[0])]);
				}
				let t99: R<1> = R([vbicq_u32(vandq_u32(t97[0], live[0]), t2[0])]);
				if any(&t99) {
					i4333025d231f4581(l, lid0, t99, x0, (x0.wrapping_add(148usize) as *const u32).read_unaligned());
				}
			}
		}
		let t100: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `ch_pv_kind`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1467b72aca7ebddf(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = ibb1f684c5def415d(l, lid0, t2, x0, x1, x3);
		t3 = R([vbslq_u32(t2[0], t4[0], t3[0])]);
	}
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t6: R<2>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
			let mut t9 = [0u32; 32];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t8[16 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 24u32);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[16 + j] = (t12 >> 32) as u32;
			}
			t6 = core::mem::transmute::<[u32; 32], R<2>>(t9);
		} else {
			t6 = i3101405974d17494(l, lid0, t5, x1, 24u32);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t6[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t13 = splat64(a0 as usize as u64);
		let t14 = splat(a1);
		let t15 = splat(4u32);
		let t16 = i35c2d45e0abb7129(l, lid0, live, t13, t14, x3, t15);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_runs_slots`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i146fdf561b41165f(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `st_view`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1501218a68f73c85(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5 = splat(255u32);
	res = R([vandq_u32(t4[0], t5[0])]);
	return res;
}

/// `chains_finish_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1508ef21ccdc0a39(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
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
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: bool = false;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x48: u32 = 0;
	let mut x49: bool = false;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let mut x53: u32 = 0;
	let mut x54: u32 = 0;
	let mut x55: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x61: u32 = 0;
	let mut x62: u32 = 0;
	let mut x63: u32 = 0;
	let mut x64: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x67: u32 = 0;
	let mut x68: u32 = 0;
	let mut x69: u32 = 0;
	let mut x70: u32 = 0;
	let mut x71: u32 = 0;
	let mut x72: u32 = 0;
	let mut x73: u32 = 0;
	let mut x74: u32 = 0;
	let mut x75: u32 = 0;
	let mut x76: u32 = 0;
	let mut x79: bool = false;
	let mut x80: u32 = 0;
	let mut x81: u32 = 0;
	let mut x82: u32 = 0;
	let mut x83: u32 = 0;
	let mut x84: u32 = 0;
	let mut x85: u32 = 0;
	let mut x86: u32 = 0;
	let mut x87: u32 = 0;
	let mut x88: u32 = 0;
	let mut x11_8: u32 = 0;
	let [mut x18, mut x22, mut x77, mut x78] = [Z1; 4];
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
		let t11 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
		x11_8 = (t11.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i66cbcdea38c251b5(l, lid0, live, arg0, arg2);
		x14 = (x12.wrapping_add(520usize) as *const u32).read_unaligned();
		x15 = (x12.wrapping_add(536usize) as *const u32).read_unaligned();
		x16 = 0u32;
		x17 = 0u32;
		x18 = Z1;
		x19 = 0u32;
		x20 = 0u32;
		x21 = 0u32;
		x22 = splat(0i32 as u32);
		x23 = 0u32;
		x24 = 0u32;
		x25 = 0u32;
		x26 = 0u32;
		x27 = 0u32;
		x28 = 0u32;
		x29 = 0u32;
		x30 = 0u32;
		x31 = 0u32;
		x32 = 0u32;
		x33 = 0u32;
		loop {
			if !(x33 < x13) { break; }
			x34 = 2560u32.wrapping_add(24u32.wrapping_mul(x33));
			x35 = (x12.wrapping_add((x34 as u64) as usize) as *const u32).read_unaligned();
			x36 = (x12.wrapping_add((x34.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			x37 = 0i32 != 0;
			let mut t12: bool = (x12.wrapping_add((x34.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() == 0u32;
			if t12 {
				t12 = x36 > 0u32;
			}
			if t12 {
				x38 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x35)) as u64) as usize) as *const u32).read_unaligned();
				let mut t13: bool = (x12.wrapping_add((x38.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t13 {
					t13 = ifdddf35f4f4a4756(l, lid0, live, x12, x38);
				}
				x37 = t13;
			}
			let t14: u32;
			if x37 {
				t14 = 1u32;
			} else {
				t14 = 0u32;
			}
			(x12.wrapping_add((x34.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(t14);
			let t15 = x33;
			x33 = x33.wrapping_add(1u32);
		}
		x39 = 0u32;
		loop {
			if !(x39 < x13) { break; }
			x40 = 2560u32.wrapping_add(24u32.wrapping_mul(x39));
			let mut t16: bool = ((x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() & 1u32) != 0u32;
			if t16 {
				t16 = iecc563f244c0ce2c(l, lid0, live, x12, x13, x14, x39);
			}
			if t16 {
				(x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x40.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 2u32);
			}
			let t17 = x39;
			x39 = x39.wrapping_add(1u32);
		}
		x41 = 0u32;
		loop {
			if !(x41 < x13) { break; }
			x42 = 2560u32.wrapping_add(24u32.wrapping_mul(x41));
			let t18 = ic077ab10d12695df(l, lid0, live, x12, x41);
			let mut t19: bool = t18;
			if t19 {
				t19 = i0cfd33062042dfec(l, lid0, live, x12, x13, x14, x41);
			}
			if t19 {
				(x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 8u32);
			}
			let t20 = ic077ab10d12695df(l, lid0, live, x12, x41);
			let mut t21 = splat(if t20 { u32::MAX } else { 0 });
			if (t20) {
				t21 = i74bfbad4f2c5e655(l, lid0, live, x12, x13, x14, x41);
			}
			let t22: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t22) {
				(x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x42.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() | 16u32);
			}
			let t23 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		x43 = 0u32;
		loop {
			if !(x43 < x13) { break; }
			x44 = 2560u32.wrapping_add(24u32.wrapping_mul(x43));
			if (((((x12.wrapping_add((((x44).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (8u32))) != (0u32)) {
				(x12.wrapping_add((x44.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(9u32);
			} else {
				if (((((x12.wrapping_add((((x44).wrapping_add(8u32)) as u64) as usize) as *const u32).read_unaligned()) & (16u32))) != (0u32)) {
					(x12.wrapping_add((x44.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(12u32);
				}
			}
			let t24 = x43;
			x43 = x43.wrapping_add(1u32);
		}
		x45 = 0u32;
		't25: loop {
			if !(x45 < x13) { break; }
			't26: {
				x46 = 2560u32.wrapping_add(24u32.wrapping_mul(x45));
				x47 = (x12.wrapping_add((x46 as u64) as usize) as *const u32).read_unaligned();
				x48 = (x12.wrapping_add((x46.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				if (((x12.wrapping_add((((x46).wrapping_add(12u32)) as u64) as usize) as *const u32).read_unaligned()) != (0u32)) {
					break 't26;
				}
				x49 = i4a13cdeecdf789cf(l, lid0, live, x12, x13, x14, x45);
				x50 = 0u32;
				't27: loop {
					if !(x50 < x48) { break; }
					't28: {
						x51 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x47.wrapping_add(x50))) as u64) as usize) as *const u32).read_unaligned();
						x52 = i0701a9981d1e5c0a(l, lid0, live, x12, x51);
						let mut t29: bool = x49;
						if t29 {
							t29 = x52 == 3u32;
						}
						if t29 {
							break 't28;
						}
						if ((x52) == (0u32)) {
							let t30 = x23;
							x23 = x23.wrapping_add(1u32);
						} else {
							if ((x52) == (1u32)) {
								let t31 = x24;
								x24 = x24.wrapping_add(1u32);
							} else {
								if ((x52) == (2u32)) {
									let t32 = x25;
									x25 = x25.wrapping_add(1u32);
								} else {
									if ((x52) == (3u32)) {
										let t33 = x26;
										x26 = x26.wrapping_add(1u32);
									} else {
										if ((x52) == (4u32)) {
											let t34 = x27;
											x27 = x27.wrapping_add(1u32);
										} else {
											if ((x52) == (5u32)) {
												let t35 = x28;
												x28 = x28.wrapping_add(1u32);
											} else {
												if ((x52) == (6u32)) {
													let t36 = x29;
													x29 = x29.wrapping_add(1u32);
												} else {
													if ((x52) == (7u32)) {
														let t37 = x30;
														x30 = x30.wrapping_add(1u32);
													} else {
														let t38 = x31;
														x31 = x31.wrapping_add(1u32);
													}
												}
											}
										}
									}
								}
							}
						}
						let mut t39: bool = x52 == 2u32;
						if t39 {
							t39 = ib0b7fdbff4e1e1ab(l, lid0, live, x12, x13, x14, x51);
						}
						if t39 {
							let t40 = x32;
							x32 = x32.wrapping_add(1u32);
						}
					}
					let t41 = x50;
					x50 = x50.wrapping_add(1u32);
				}
			}
			let t42 = x45;
			x45 = x45.wrapping_add(1u32);
		}
		x53 = x15;
		x54 = x53.wrapping_add(4u32.wrapping_mul(x23));
		x55 = x54.wrapping_add(4u32.wrapping_mul(x24));
		x56 = x55.wrapping_add(4u32.wrapping_mul(x25));
		x57 = x56.wrapping_add(4u32.wrapping_mul(x26));
		x58 = x57.wrapping_add(4u32.wrapping_mul(x27));
		x59 = x58.wrapping_add(4u32.wrapping_mul(x28));
		x60 = x59.wrapping_add(4u32.wrapping_mul(x29));
		x61 = x60.wrapping_add(4u32.wrapping_mul(x30));
		x62 = 0u32;
		x63 = 0u32;
		x64 = x32;
		x65 = 0u32;
		x66 = 0u32;
		x67 = 0u32;
		x68 = 0u32;
		x69 = 0u32;
		x70 = 0u32;
		x71 = 0u32;
		x72 = 0u32;
		't43: loop {
			if !(x72 < x13) { break; }
			't44: {
				x73 = 2560u32.wrapping_add(24u32.wrapping_mul(x72));
				x74 = (x12.wrapping_add((x73 as u64) as usize) as *const u32).read_unaligned();
				x75 = (x12.wrapping_add((x73.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
				x76 = (x12.wrapping_add((x73.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x76) != (0u32)) {
					let t45 = x16;
					x16 = x16.wrapping_add(1u32);
					let t46 = i4b6dd2b37eb7f785(l, lid0, live, arg0, x11_8, x72, 0u32);
					x77 = R([t46[0]]);
					let t47 = i4b6dd2b37eb7f785(l, lid0, live, arg0, x11_8, x72, 1u32);
					x78 = R([t47[0]]);
					let t48: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x77[0]), vreinterpretq_s32_u32(x22[0]))]);
					let t49: R<1> = R([vorrq_u32(vdupq_n_u32(if x17 == 0u32 { u32::MAX } else { 0 }), t48[0])]);
					let t50: R<1> = R([vceqq_u32(x77[0], x22[0])]);
					let t51: R<1> = R([vcltq_u32(x78[0], x18[0])]);
					let t52: R<1> = R([vandq_u32(t50[0], t51[0])]);
					let t53: R<1> = R([vorrq_u32(t49[0], t52[0])]);
					let t54: R<1> = R([vandq_u32(t53[0], live[0])]);
					if any(&t54) {
						x22 = x77;
						x18 = x78;
						x17 = x76;
					}
					break 't44;
				}
				x79 = i4a13cdeecdf789cf(l, lid0, live, x12, x13, x14, x72);
				x80 = 0u32;
				't55: loop {
					if !(x80 < x75) { break; }
					't56: {
						x81 = (x12.wrapping_add((x14.wrapping_add(4u32.wrapping_mul(x74.wrapping_add(x80))) as u64) as usize) as *const u32).read_unaligned();
						x82 = (x12.wrapping_add((x81.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
						x83 = x81.wrapping_add(48u32);
						x84 = i0701a9981d1e5c0a(l, lid0, live, x12, x81);
						let mut t57: bool = x79;
						if t57 {
							t57 = x84 == 3u32;
						}
						if t57 {
							break 't56;
						}
						x85 = (x12.wrapping_add((x81.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
						x86 = 4294967295u32;
						x87 = 0u32;
						loop {
							let mut t58: bool = x87 < 8u32;
							if t58 {
								t58 = x86 == 4294967295u32;
							}
							if !t58 { break; }
							let mut t59: bool = x85 != 0u32;
							if t59 {
								t59 = (x12.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(x87))) as u64) as usize) as *const u32).read_unaligned() == x85;
							}
							if t59 {
								x86 = x87;
							}
							let t60 = x87;
							x87 = x87.wrapping_add(1u32);
						}
						(x12.wrapping_add((x81.wrapping_add(44u32) as u64) as usize) as *mut u32).write_unaligned(x86);
						let mut t61: bool = x86 == 4294967295u32;
						if t61 {
							t61 = x84 == 0u32;
						}
						if t61 {
							let t62 = x20;
							x20 = x20.wrapping_add(1u32);
						}
						if (((x12.wrapping_add((((x81).wrapping_add(28u32)) as u64) as usize) as *const u32).read_unaligned()) > (x19)) {
							x19 = (x12.wrapping_add((x81.wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
						}
						let t63 = i2ade6d11fee12c5d(l, lid0, live, x12, x81);
						x21 = x21.wrapping_add(t63);
						if ((x84) == (0u32)) {
							let t64 = x62;
							x62 = x62.wrapping_add(1u32);
							(x12.wrapping_add((x53.wrapping_add(4u32.wrapping_mul(t64)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
						} else {
							if ((x84) == (1u32)) {
								let t65 = x63;
								x63 = x63.wrapping_add(1u32);
								(x12.wrapping_add((x54.wrapping_add(4u32.wrapping_mul(t65)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
							} else {
								let mut t66: bool = x84 == 2u32;
								if t66 {
									t66 = ib0b7fdbff4e1e1ab(l, lid0, live, x12, x13, x14, x81);
								}
								if t66 {
									let t67 = x71;
									x71 = x71.wrapping_add(1u32);
									(x12.wrapping_add((x55.wrapping_add(4u32.wrapping_mul(t67)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
								} else {
									if ((x84) == (2u32)) {
										let t68 = x64;
										x64 = x64.wrapping_add(1u32);
										(x12.wrapping_add((x55.wrapping_add(4u32.wrapping_mul(t68)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
									} else {
										if ((x84) == (3u32)) {
											let t69 = x65;
											x65 = x65.wrapping_add(1u32);
											(x12.wrapping_add((x56.wrapping_add(4u32.wrapping_mul(t69)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
										} else {
											if ((x84) == (4u32)) {
												let t70 = x66;
												x66 = x66.wrapping_add(1u32);
												(x12.wrapping_add((x57.wrapping_add(4u32.wrapping_mul(t70)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
											} else {
												if ((x84) == (5u32)) {
													let t71 = x67;
													x67 = x67.wrapping_add(1u32);
													(x12.wrapping_add((x58.wrapping_add(4u32.wrapping_mul(t71)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
												} else {
													if ((x84) == (6u32)) {
														let t72 = x68;
														x68 = x68.wrapping_add(1u32);
														(x12.wrapping_add((x59.wrapping_add(4u32.wrapping_mul(t72)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
													} else {
														if ((x84) == (7u32)) {
															let t73 = x69;
															x69 = x69.wrapping_add(1u32);
															(x12.wrapping_add((x60.wrapping_add(4u32.wrapping_mul(t73)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
														} else {
															let t74 = x70;
															x70 = x70.wrapping_add(1u32);
															(x12.wrapping_add((x61.wrapping_add(4u32.wrapping_mul(t74)) as u64) as usize) as *mut u32).write_unaligned(x74.wrapping_add(x80));
														}
													}
												}
											}
										}
									}
								}
							}
						}
						x88 = 0u32;
						loop {
							if !(x88 < x82) { break; }
							x83 = x83.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x12.wrapping_add((x83.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
							let t75 = x88;
							x88 = x88.wrapping_add(1u32);
						}
						let mut t76: bool = x84 < 4u32;
						if t76 {
							t76 = x79;
						}
						let mut t77: bool = t76;
						if !t77 {
							let mut t78: bool = x84 >= 4u32;
							if t78 {
								t78 = idc19dbed593e3931(l, lid0, live, x12, x81);
							}
							t77 = t78;
						}
						if t77 {
							(x12.wrapping_add((x83.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add((x83.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() | 16777216u32);
						}
					}
					let t79 = x80;
					x80 = x80.wrapping_add(1u32);
				}
			}
			let t80 = x72;
			x72 = x72.wrapping_add(1u32);
		}
		let t81 = i6383a6d15f228bdc(l, lid0, live, x12, x13);
		(x12.wrapping_add(508usize) as *mut u32).write_unaligned(t81);
		(x12.wrapping_add(492usize) as *mut u32).write_unaligned(x16);
		(x12.wrapping_add(528usize) as *mut u32).write_unaligned(x19);
		(x12.wrapping_add(532usize) as *mut u32).write_unaligned(x23);
		(x12.wrapping_add(536usize) as *mut u32).write_unaligned(x53);
		(x12.wrapping_add(544usize) as *mut u32).write_unaligned(x24);
		(x12.wrapping_add(548usize) as *mut u32).write_unaligned(x54);
		(x12.wrapping_add(552usize) as *mut u32).write_unaligned(x25);
		(x12.wrapping_add(556usize) as *mut u32).write_unaligned(x55);
		(x12.wrapping_add(560usize) as *mut u32).write_unaligned(x26);
		(x12.wrapping_add(564usize) as *mut u32).write_unaligned(x56);
		(x12.wrapping_add(540usize) as *mut u32).write_unaligned(x20);
		(x12.wrapping_add(568usize) as *mut u32).write_unaligned(x32);
		(x12.wrapping_add(572usize) as *mut u32).write_unaligned(x21);
		(x12.wrapping_add(576usize) as *mut u32).write_unaligned(x27.wrapping_add(x28));
		(x12.wrapping_add(580usize) as *mut u32).write_unaligned(x57);
		(x12.wrapping_add(592usize) as *mut u32).write_unaligned(x29.wrapping_add(x30));
		(x12.wrapping_add(596usize) as *mut u32).write_unaligned(x59);
		(x12.wrapping_add(600usize) as *mut u32).write_unaligned(x31);
		(x12.wrapping_add(604usize) as *mut u32).write_unaligned(x61);
		if ((x17) != (0u32)) {
			(x12.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
			let t82 = bits(&live);
			if t82 != 0 {
			    let j = 31 - t82.leading_zeros() as usize;
			    (x12.wrapping_add(500usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x22)[j]);
			}
			let t83 = bits(&live);
			if t83 != 0 {
			    let j = 31 - t83.leading_zeros() as usize;
			    (x12.wrapping_add(504usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x18)[j]);
			}
		}
		(arg5.wrapping_add(103u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x12.wrapping_add(524usize) as *const u32).read_unaligned().wrapping_sub(320u32));
		if ((x16) != (0u32)) {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | x17);
		}
	}
}

/// `hp_up_far`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1520fd7f51fd6cce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, mut x2: u32) {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	't0: loop {
		if !(x2.checked_div(2u32).unwrap_or(0) > 0u32) { break; }
		x3 = 2u32.wrapping_mul(x2.checked_div(2u32).unwrap_or(0).wrapping_sub(1u32).checked_div(2u32).unwrap_or(0)).wrapping_add(1u32);
		let t1: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *const i64).read_unaligned();
		let t2: i64 = (x0.wrapping_add((a1.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
		let t3 = i683642ad3f58906b(l, lid0, live, a0, t1, t2);
		if !(t3) {
			break 't0;
		}
		i0fddecb4ff05f357(l, lid0, live, x0, x1, x2, x3);
		x2 = x3;
	}
}

/// `ukl_tg_barrier_device`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1524a186ede64168(l: &Launch, lid0: u32, k: R<1>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `scan_marked`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i154086c9c65c061e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, mut x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vcltq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1> = R([vaddq_u32(x2[0], t0[0])]);
		x3 = R([vsubq_u32(x3[0], t5[0])]);
		let t6: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-1))]);
		let t7: R<2>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(t6);
			let mut t10 = [0u32; 32];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i1a98d90487dd19e9(l, lid0, splat(u32::MAX), x0, t9[j]);
				let t13: u64 = t12;
				t10[j] = t13 as u32;
				t10[16 + j] = (t13 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 32], R<2>>(t10);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t7 = ie94bf0d23aeb4259(l, lid0, live, t14, t6);
		}
		let t15: R<1> = R([t7[0]]);
		let t16: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t17 = splat(4u32);
		let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
		let t19: R<1> = R([vaddq_u32(t15[0], t18[0])]);
		let t20 = ix_on(live, t19);
		x4 = ld_u32(x1 as *const u8, t20, 1);
		let t21: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(1u32))]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vceqq_u32(t21[0], t22[0])]);
		let mut t24 = Z1;
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		let t26: R<1> = R([vbicq_u32(live[0], t23[0])]);
		{
			let t27 = splat(4294967295u32);
			let t28: R<1> = R([vceqq_u32(x4[0], t27[0])]);
			let t29: R<1> = R([vshrq_n_u32::<31>(t28[0])]);
			t24 = R([vbslq_u32(t25[0], t29[0], t24[0])]);
		}
		{
			let t30 = splat(4294967295u32);
			let t31: R<1> = R([vceqq_u32(x4[0], t30[0])]);
			let t32 = splat(4294967294u32);
			let t33: R<1> = R([vceqq_u32(x4[0], t32[0])]);
			let t34: R<1> = R([vorrq_u32(t31[0], t33[0])]);
			let t35: R<1> = R([vshrq_n_u32::<31>(t34[0])]);
			t24 = R([vbslq_u32(t26[0], t35[0], t24[0])]);
		}
		let t36: R<1> = R([vtstq_u32(t24[0], t24[0])]);
		res = R([vbslq_u32(live[0], t36[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_sort_start`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15b47feaab53df79(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add((x1 as u64) as usize) as *mut u32).write_unaligned(64u32);
	(x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15d5ebf7e0b2edb3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 208);
		let t4 = splat(x4);
		let t5: R<1> = R([vcltq_u32(t4[0], t3[0])]);
		t0 = R([vandq_u32(t0[0], t5[0])]);
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = i281cbd7100125034(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x3);
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let mut t12 = [0u32; 32];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[16 + j] as u64) << 32 | t10[j] as u64, (t11[16 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t8 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = i9746db4fcee249a6(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t8[r], x3[r])));
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t28[0], x6[0])]);
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let t31: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t32: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<1>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = core::mem::transmute::<R<2>, [u32; 32]>(t34);
			let mut t38 = [0u32; 16];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t37[16 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
		} else {
			t35 = i37864869d0862691(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z1;
		let t42: R<1> = R([vceqq_u32(x8[0], t41[0])]);
		let t43: R<1> = R([vandq_u32(t29[0], t42[0])]);
		{
			let t44 = splat(0i32 as u32);
			res = R([vbslq_u32(t43[0], t44[0], res[0])]);
			live = R([vbicq_u32(live[0], t43[0])]);
		}
		let t45: R<1> = R([vandq_u32(t29[0], live[0])]);
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 208);
				let t50 = splat(x10);
				let t51: R<1> = R([vcltq_u32(t50[0], t49[0])]);
				let t52: R<1> = R([vandq_u32(t51[0], x9[0])]);
				t46 = R([vandq_u32(t46[0], t52[0])]);
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56: R<1> = R([vsubq_u32(x8[0], t55[0])]);
				let t57: R<2>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t60 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
					let mut t61 = [0u32; 32];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[16 + j] = (t64 >> 32) as u32;
					}
					t57 = core::mem::transmute::<[u32; 32], R<2>>(t61);
				} else {
					let t65 = splat(x10);
					t57 = ida10d64194e4ab8c(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = i281cbd7100125034(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = R([vbslq_u32(t46[0], t68[0], x9[0])]);
				let t69: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71: R<1> = R([vandq_u32(t45[0], x9[0])]);
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<1>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
					let t77 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t78 = [0u32; 16];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t76[16 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = core::mem::transmute::<[u32; 16], R<1>>(t78);
				} else {
					t74 = icf1759c879d72208(l, lid0, t71, t73, x7);
				}
				res = R([vbslq_u32(t71[0], t74[0], res[0])]);
				live = R([vbicq_u32(live[0], t71[0])]);
			}
		}
		let t81: R<1> = R([vandq_u32(t29[0], live[0])]);
		let t82 = splat(1u32);
		let t83: R<1> = R([vaddq_u32(x7[0], t82[0])]);
		x7 = R([vandq_u32(t83[0], x6[0])]);
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	res
}

/// `wv_xown`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15e28b13586d169e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t0);
		let t11 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t10, 144);
		let t12: R<1>;
		let t13 = bits(&t8);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t11);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t13;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j]);
				t16[j] = t18;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			t12 = i4e7f85ed6c92bde8(l, lid0, t8, t11, x1);
		}
		let t19 = splat(2u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		t9 = R([vbslq_u32(t8[0], t20[0], t9[0])]);
	}
	let t21 = ix_on(live, t0);
	let t22 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t21, 144);
	let t23 = splat(12u32);
	let t24: R<1> = R([vaddq_u32(x1[0], t23[0])]);
	let t25: R<1> = R([t24[0]]);
	let t26 = t22 + cat_w(t25, Z1);
	let t27 = lda_u32(t26, live);
	let t28 = splat(536870912u32);
	let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
	let t30 = Z1;
	let t31: R<1> = R([vcneq_u32(t29[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t9[0], t31[0])]);
	let t33: R<1> = R([vbicq_u32(live[0], t32[0])]);
	let mut t34: R<1> = t32;
	if any(&t33) {
		let t35 = ix_on(t33, t0);
		let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 144);
		let t37: R<1>;
		let t38 = bits(&t33);
		if t38.count_ones() <= 2 {
			let t39 = core::mem::transmute::<R<2>, [u32; 32]>(t36);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144));
				let t44 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t39[16 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t43, t40[j]);
				t41[j] = t44;
			}
			t37 = core::mem::transmute::<[u32; 16], R<1>>(t41);
		} else {
			t37 = i9de3ebb6eb66c3a8(l, lid0, t33, t36, x0b.wrapping_add(40u64 as usize), x0i, x2);
		}
		let t45: R<1> = R([vcneq_u32(t37[0], t6[0])]);
		t34 = R([vbslq_u32(t33[0], t45[0], t34[0])]);
	}
	res = t34;
	return res;
}

/// `wv_room_value`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i161679ae21517bdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(384u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	res = lda_u64(t5, live);
	return res;
}

/// `room_of_room_of_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1649b9b82d2b8ab2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x19: [R<1>; 9] = [Z1; 9];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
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
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x20 = 0u32;
	x21 = 0u32;
	loop {
		if !(x21 < 9u32) { break; }
		let t15 = (x21 as u64).wrapping_mul(4u64) as usize / 4;
		let t16 = Z1;
		x19[t15] = t16;
		let t17 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	x22 = i2f8ba3661375c634(l, lid0, x16);
	x23 = x9;
	loop {
		let t18 = iota(x23);
		let t19 = splat(x22);
		let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
		if !all(&t20) { break; }
		let t21 = i76edd25a652fc16c(l, lid0, splat(u32::MAX), x16, x23);
		let t22: R<1> = R([t21[0]]);
		let t23 = splat(u32::MAX);
		i622a2942edaca56e(l, lid0, t23, x15, t22, &mut x19);
		x23 = x23.wrapping_add(x10);
	}
	let mut t24 = live;
	loop {
		let t25 = iota(x23);
		let t26 = splat(x22);
		let t27: R<1> = R([vcltq_u32(t25[0], t26[0])]);
		t24 = R([vandq_u32(t24[0], t27[0])]);
		if !any(&t24) { break; }
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let mut t30 = [0u32; 32];
			let mut t31 = t29;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ic7474d6b40a5db1b(l, lid0, x16, x23.wrapping_add(j as u32));
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[16 + j] = (t33 >> 32) as u32;
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			t28 = i76edd25a652fc16c(l, lid0, t24, x16, x23);
		}
		let t34: R<1> = R([t28[0]]);
		i622a2942edaca56e(l, lid0, t24, x15, t34, &mut x19);
		let t35: R<1> = R([vandq_u32(t24[0], live[0])]);
		x23 = x23.wrapping_add(x10);
	}
	x20 = (x17.wrapping_add(344usize) as *const u64).read_unaligned() as u32;
	x24 = 0u32;
	loop {
		if !(x24 < 9u32) { break; }
		let t36 = (x24 as u64).wrapping_mul(4u64) as usize / 4;
		x25 = i1900aeba042390b3(l, lid0, splat(u32::MAX), x19[t36], x9, x10, arg8);
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t37 = iota(x9);
			let t38 = Z1;
			let t39: R<1> = R([vceqq_u32(t37[0], t38[0])]);
			let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
			{
				if any(&t40) { (x18.wrapping_add((320u32.wrapping_add(8u32.wrapping_mul(x24)) as u64) as usize) as *mut u64).write_unaligned((x25 as u64).wrapping_add(x20 as u64)); }
			}
		}
		let t41 = x24;
		x24 = x24.wrapping_add(1u32);
	}
}

/// `ukl_tg_exclusive_sum_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16636c0fa9e87949(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8_x3: *const u8) -> [[u8; 16]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u64 = 0;
	let mut x11: u64 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14_8: u64 = 0;
	let [mut x7, mut x9, mut x14_0] = [Z2; 3];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = i72b9daacfd9152c7(l, lid0, x7, x8);
		if ((x4) as u64 + 15) < ((x8) as u64) {
		} else if (((x4) as u64 + 15) <= u32::MAX as u64 && ((x4) as u64) >= ((x8) as u64)) {
			x7 = x7 + x9;
		} else {
			let t0 = iota(x4);
			let t1 = splat(x8);
			let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
			let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
			{
				let t4 = x7 + x9;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t4[r], x7[r])));
			}
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = splat(15u32);
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			let t9: R<1> = R([x7[0]]);
			let t10 = bits(&t8);
			if t10 != 0 {
			    let j = 31 - t10.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t9)[j]);
			}
			let t11 = shr64(x7, 32u64 as u32);
			let t12: R<1> = R([t11[0]]);
			let t13 = bits(&t8);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8_x3.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t12)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x10 = 0u64;
	x11 = 0u64;
	x12 = 0u32;
	loop {
		if !(x12 < x6) { break; }
		x13 = ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x3.wrapping_add((2u32.wrapping_mul(x12) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t14: u64;
		if ((x12) < (x5)) {
			t14 = x13;
		} else {
			t14 = 0u64;
		}
		x10 = x10.wrapping_add(t14);
		x11 = x11.wrapping_add(x13);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat64(x10) + x7;
	x14_0 = t16 - x0;
	x14_8 = x11;
	let mut t17 = [[0u8; 16]; 16];
	let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x14_0);
	for j in 0..16 { (t17[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t18[16 + j] as u64) << 32 | t18[j] as u64); (t17[j].as_mut_ptr().add(8) as *mut u64).write_unaligned(x14_8); }
	for j in 0..16 { { res[j] = (((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `wv_xhash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i167a69648861e6e6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x11 = Z1;
	let mut x13 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x11 = R([veorq_u32(t0[0], x10[0])]);
	x12 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x12);
		let t3: R<1> = R([vcltq_u32(t2[0], x9[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = splat(x12);
		x13 = i39879a43683195ef(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, t4);
		let t5: R<1> = R([x13[0]]);
		let t6: R<1> = R([veorq_u32(x11[0], t5[0])]);
		let t7 = splat(2246822519u32);
		let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
		x11 = R([vbslq_u32(t1[0], t8[0], x11[0])]);
		let t9 = shr64(x13, 32u64 as u32);
		let t10: R<1> = R([t9[0]]);
		let t11: R<1> = R([veorq_u32(x11[0], t10[0])]);
		let t12 = splat(3266489917u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		x11 = R([vbslq_u32(t1[0], t13[0], x11[0])]);
		let t14: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t15 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t16: R<1> = R([vshlq_u32(x11[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x11[0], t16[0])]);
	return res;
}

/// `ch_pv_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i167ff31b3d97da28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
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
				let t24 = i83083c61baf2b6f8(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[16 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t22);
		} else {
			t16 = ifbedab3d7341ba02(l, lid0, live, x1, t12, t14, t15);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16fe01d6e29a032a(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 16] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	x4 = x1 & 15u32;
	x5 = x1 >> 4;
	x6 = x2.checked_div(16u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 16u32) { break; }
		x9 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = icf257d22f1f2ed3a(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((15u32) as u64) < ((x4) as u64) || ((15u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(15u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 16];
	let t22 = core::mem::transmute::<R<1>, [u32; 16]>(x15_0);
	for j in 0..16 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..16 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `wave_seed_seed_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i171ea249febf099e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i8969a1015fadead2(l, lid0, live, t0, t1, t2, t3, t4, (x2.wrapping_add(8usize) as *const u32).read_unaligned());
	return res;
}

/// `ch_pv_head_agg`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17236c10fd1039f5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t5, 56);
	let t7 = Z1;
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t4[0], t8[0])]);
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	if any(&t11) {
		let t13 = ix_on(t11, t0);
		let t14 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t13, 56);
		let t15: R<1>;
		let t16 = bits(&t11);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
			let mut t18 = [0u32; 16];
			let mut t19 = t16;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x0, t17[j], 4u32);
				t18[j] = t20;
			}
			t15 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x0 as usize as u64);
			t15 = ie9dee7158312ecf0(l, lid0, t11, t21, t14, 4u32);
		}
		let t22: R<1> = R([vshlq_u32(t15[0], vdupq_n_s32((25u32 & 31) as i32))]);
		t10 = R([vbslq_u32(t11[0], t22[0], t10[0])]);
	}
	{
		t10 = R([vbslq_u32(t12[0], t7[0], t10[0])]);
	}
	res = t10;
	return res;
}

/// `anti_rows_header_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17353eb9127ef998(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = idce2665280f603ee(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = idce2665280f603ee(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_wide`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17446045e25d06db(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8) -> *const u8 {
    let a0: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = splat(u32::MAX);
	let mut res: *const u8 = core::ptr::null();
	res = arg5.wrapping_add((a0.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize).wrapping_add((a1.wrapping_mul(36u32) as u64).wrapping_mul(4u64) as usize);
	return res;
}

/// `text_ok`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i177fc53c00029a23(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let [mut x1, mut x2, mut x3] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		let t3 = i5dd5b04ed9453936(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = Z1;
		let t5: R<1> = R([vcneq_u32(t3[0], t4[0])]);
		t2 = R([vandq_u32(t2[0], t5[0])]);
		if !any(&t2) { break; }
		let t6 = splat(4294967295u32);
		let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(t2[0], t7[0])]);
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t8[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t8[0])]);
		}
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t10 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_grows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1791c545340dcbe1(l: &Launch, lid0: u32, k: R<1>, x0: i64, x1: i64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (x1)) {
		t0 = 0u32;
	} else {
		let t1: u32;
		if ((x0) != (0i64)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		let t2: u32;
		if ((x1) != (0i64)) {
			t2 = 1u32;
		} else {
			t2 = 0u32;
		}
		t0 = t1.wrapping_add(t2);
	}
	res = t0;
	return res;
}

/// `wave_map_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17a1d7658e802398(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i496d369d5d4343ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i496d369d5d4343ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ic_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b04bd68410dd2f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) >= ((x0.wrapping_add(16usize) as *const u32).read_unaligned())) {
		t0 = ic222c997abfacc75(l, lid0, live, x0);
	} else {
		let t1 = ibe3b12774145c74b(l, lid0, live, x0);
		let t2 = i889334a4d0167dda(l, lid0, live, x2);
		let t3 = i8c3f977d400ef2df(l, lid0, live, t1, (x1 as u64).wrapping_mul(x2 as u64), t2);
		t0 = t3 as u32;
	}
	res = t0;
	return res;
}

/// `layer_part`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17ca2dbdc74675fe(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<1> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 80);
	x2 = i802454d4e888592b(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 80);
	x3 = i4ea0ba58beddf592(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6: R<1> = R([vcltq_u32(x2[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7: R<1> = R([vaddq_u32(x2[0], x3[0])]);
		x5 = R([vshlq_u32(t7[0], vdupq_n_s32(-1))]);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 80);
		let t10: R<2>;
		let t11 = bits(&t5);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t14 = [0u32; 32];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], 0u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
				t14[16 + j] = vgetq_lane_u32::<0>(t16[1]);
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t14);
		} else {
			let t17 = Z1;
			t10 = ifcc406ae282bdf4e(l, lid0, t5, t9, x5, t17);
		}
		let t18 = lt64s(t10, x1);
		let t19: R<1> = R([vandq_u32(t5[0], t18[0])]);
		{
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
			x2 = R([vbslq_u32(t19[0], t21[0], x2[0])]);
		}
		let t22: R<1> = R([vbicq_u32(t5[0], t18[0])]);
		{
			x3 = R([vbslq_u32(t22[0], x5[0], x3[0])]);
		}
	}
	let t23: R<1> = R([vcltq_u32(x2[0], x4[0])]);
	let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
	let mut t25: R<1> = t23;
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t26, 80);
		let t28: R<2>;
		let t29 = bits(&t24);
		if t29.count_ones() <= 2 {
			let t30 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
			let t31 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t32 = [0u32; 32];
			let mut t33 = t29;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t30[16 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], 0u32);
				t32[j] = vgetq_lane_u32::<0>(t34[0]);
				t32[16 + j] = vgetq_lane_u32::<0>(t34[1]);
			}
			t28 = core::mem::transmute::<[u32; 32], R<2>>(t32);
		} else {
			let t35 = Z1;
			t28 = ifcc406ae282bdf4e(l, lid0, t24, t27, x2, t35);
		}
		let t36 = eq64(t28, x1);
		t25 = R([vbslq_u32(t24[0], t36[0], t25[0])]);
	}
	let mut t37 = Z1;
	let t38: R<1> = R([vandq_u32(live[0], t25[0])]);
	let t39: R<1> = R([vbicq_u32(live[0], t25[0])]);
	{
		t37 = R([vbslq_u32(t38[0], x2[0], t37[0])]);
	}
	{
		let t40 = splat(4294967295u32);
		t37 = R([vbslq_u32(t39[0], t40[0], t37[0])]);
	}
	res = t37;
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17fc8fd2b6bee53b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t5, 80);
		x3 = R([vcleq_u32(x2[0], t6[0])]);
		x4 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = bits(&t7);
			if t8.count_ones() <= 2 {
				let mut t9 = t8;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
					let mut x1_j: u64 = (t10[16 + j] as u64) << 32 | t10[j] as u64;
					let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut x2_j: u32 = t11[j];
					let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
					let mut x3_j: bool = t12[j] != 0;
					let mut x4_j: u32 = x4;
					loop {
						let mut t13: bool = x4_j < x2_j;
						if t13 {
							t13 = x3_j;
						}
						if !t13 { break; }
						x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
						let t14 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t15 = words1(x3);
					t15[j] = if x3_j { u32::MAX } else { 0 };
					x3 = regs1(t15);
				}
				break;
			}
			let t16 = splat(x4);
			let t17: R<1> = R([vcltq_u32(t16[0], x2[0])]);
			let t18: R<1> = R([vandq_u32(t17[0], x3[0])]);
			t7 = R([vandq_u32(t7[0], t18[0])]);
			if !any(&t7) { break; }
			let t19 = ix_on(t7, t4);
			let t20 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t19, 80);
			let t21 = t20 + splat64(x4 as u64);
			let t22 = lda_u8(t21, t7);
			let t23 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
			let t24: R<1> = R([t23[0]]);
			let t25 = splat(15u32);
			let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vceqq_u32(t22[0], t26[0])]);
			x3 = R([vbslq_u32(t7[0], t27[0], x3[0])]);
			let t28: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t29 = x4;
			x4 = x4.wrapping_add(1u32);
		}
		let t30: R<1> = R([vandq_u32(live[0], x3[0])]);
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t30[0], t31[0], res[0])]);
			live = R([vbicq_u32(live[0], t30[0])]);
		}
		if any(&live) {
			let t32 = splat(1u32);
			let t33: R<1> = R([vceqq_u32(x2[0], t32[0])]);
			let t34 = ix_on(live, t4);
			let t35 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t34, 80);
			let t36 = ne64(t35, splat64(0u64));
			let t37: R<1> = R([vandq_u32(t33[0], t36[0])]);
			let t38 = ix_on(live, t4);
			let t39 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t38, 80);
			let t40 = splat(2u32);
			let t41: R<1> = R([vcneq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([vandq_u32(t37[0], t41[0])]);
			let t43: R<1> = R([vandq_u32(live[0], t42[0])]);
			let mut t44: R<1> = t42;
			if any(&t43) {
				let t45 = ix_on(t43, t4);
				let t46 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([x1[0]]);
				let t48 = splat(15u32);
				let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
				let t50: R<2>;
				let t51 = bits(&t43);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<2>, [u32; 32]>(t46);
					let t53 = core::mem::transmute::<R<1>, [u32; 16]>(t49);
					let mut t54 = [0u32; 32];
					let mut t55 = t51;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t52[16 + j] as u64) << 32 | t52[j] as u64) as usize as *const u8, t53[j]);
						let t57: u64 = t56 as usize as u64;
						t54[j] = t57 as u32;
						t54[16 + j] = (t57 >> 32) as u32;
					}
					t50 = core::mem::transmute::<[u32; 32], R<2>>(t54);
				} else {
					t50 = i227c51ba3514b5aa(l, lid0, t43, t46, t49);
				}
				let t58 = ne64(t50, splat64(0u64));
				t44 = R([vbslq_u32(t43[0], t58[0], t44[0])]);
			}
			let t59: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t59[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], t59[0])]);
			}
			if any(&live) {
				x5 = 0u32;
				let t61: R<1>;
				let t62 = bits(&live);
				if t62.count_ones() <= 2 {
					let mut t63 = [0u32; 16];
					let mut t64 = t62;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
						t63[j] = t65;
					}
					t61 = core::mem::transmute::<[u32; 16], R<1>>(t63);
				} else {
					t61 = i1d154bedb7f4de09(l, lid0, live, x0b, x0i);
				}
				x6 = t61;
				let mut t66 = live;
				loop {
					let t67 = splat(x5);
					let t68: R<1> = R([vcltq_u32(t67[0], x6[0])]);
					t66 = R([vandq_u32(t66[0], t68[0])]);
					if !any(&t66) { break; }
					let t69: R<2>;
					let t70 = bits(&t66);
					if t70.count_ones() <= 2 {
						let mut t71 = [0u32; 32];
						let mut t72 = t70;
						while t72 != 0 {
							let j = t72.trailing_zeros() as usize;
							t72 &= t72 - 1;
							let t73 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
							let t74: u64 = t73 as usize as u64;
							t71[j] = t74 as u32;
							t71[16 + j] = (t74 >> 32) as u32;
						}
						t69 = core::mem::transmute::<[u32; 32], R<2>>(t71);
					} else {
						t69 = i8c672693af5a6bcf(l, lid0, t66, x0b, x0i, x5);
					}
					x7 = t69;
					let t75 = addrs_w(x7, t66);
					let t76 = x7 + splat64(0u64);
					let t77: [usize; 16] = core::array::from_fn(|j| t75[j].wrapping_add(0u64 as u64 as usize));
					x8 = ldj_u32(|j| (t77[j] as *const u8) as *const u8);
					let t78 = x7 + splat64(4u64);
					let t79: [usize; 16] = core::array::from_fn(|j| t75[j].wrapping_add(4u64 as u64 as usize));
					x9 = ldj_u32(|j| (t79[j] as *const u8) as *const u8);
					let t80: R<1> = R([vceqq_u32(x9[0], t40[0])]);
					let t81 = splat(3u32);
					let t82: R<1> = R([vceqq_u32(x9[0], t81[0])]);
					let t83: R<1> = R([vorrq_u32(t80[0], t82[0])]);
					let mut t84 = Z1;
					let t85: R<1> = R([vandq_u32(t66[0], t83[0])]);
					let t86: R<1> = R([vbicq_u32(t66[0], t83[0])]);
					{
						let t87: R<1> = R([vcgeq_u32(x8[0], x2[0])]);
						let t88: R<1> = R([vshrq_n_u32::<31>(t87[0])]);
						t84 = R([vbslq_u32(t85[0], t88[0], t84[0])]);
					}
					{
						let t89: R<1> = R([vceqq_u32(x9[0], t0[0])]);
						let t90: R<1> = R([vceqq_u32(x8[0], x2[0])]);
						let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
						let t92: R<1> = R([vshrq_n_u32::<31>(t91[0])]);
						t84 = R([vbslq_u32(t86[0], t92[0], t84[0])]);
					}
					x10 = R([vtstq_u32(t84[0], t84[0])]);
					x11 = 0u32;
					let mut t93 = t66;
					loop {
						let t94 = splat(x11);
						let t95: R<1> = R([vcltq_u32(t94[0], x2[0])]);
						let t96: R<1> = R([vandq_u32(t95[0], x10[0])]);
						t93 = R([vandq_u32(t93[0], t96[0])]);
						if !any(&t93) { break; }
						let t97: R<1>;
						let t98 = bits(&t93);
						if t98.count_ones() <= 2 {
							let t99 = core::mem::transmute::<R<2>, [u32; 32]>(x7);
							let mut t100 = [0u32; 16];
							let mut t101 = t98;
							while t101 != 0 {
								let j = t101.trailing_zeros() as usize;
								t101 &= t101 - 1;
								let t102 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t99[16 + j] as u64) << 32 | t99[j] as u64) as usize as *const u8, x11);
								t100[j] = t102;
							}
							t97 = core::mem::transmute::<[u32; 16], R<1>>(t100);
						} else {
							let t103 = splat(x11);
							t97 = i71630803d8011a34(l, lid0, t93, x7, t103);
						}
						let t104 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
						let t105: R<1> = R([t104[0]]);
						let t106 = splat(15u32);
						let t107: R<1> = R([vandq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vceqq_u32(t97[0], t107[0])]);
						x10 = R([vbslq_u32(t93[0], t108[0], x10[0])]);
						let t109: R<1> = R([vandq_u32(t93[0], live[0])]);
						let t110 = x11;
						x11 = x11.wrapping_add(1u32);
					}
					let t111: R<1> = R([vandq_u32(t66[0], x10[0])]);
					{
						let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t111[0], t112[0], res[0])]);
						live = R([vbicq_u32(live[0], t111[0])]);
					}
					let t113: R<1> = R([vandq_u32(t66[0], live[0])]);
					let t114 = x5;
					x5 = x5.wrapping_add(1u32);
					t66 = R([vandq_u32(t66[0], live[0])]);
				}
				if any(&live) {
					let t115 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(live[0], t115[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17ff651b8f259c45(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i0ea53484ad1218db(l, lid0, t1, t2, t3);
	}
}

/// `wv_list`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18020c1d9e92c5db(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat((x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = ix_on(live, t3);
	res = ld_u32(x0 as *const u8, t4, 1);
	return res;
}

/// `rg_ranges`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18340aa222b4db56(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vcgeq_u32(x0[0], t0[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vcleq_u32(x0[0], t2[0])]);
	res = R([vandq_u32(t1[0], t3[0])]);
	return res;
}

/// `wv_key_hash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1834a27b3dbcfa12(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x3 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = R([veorq_u32(t0[0], x0[0])]);
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut x2_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut x3_j: u32 = t5[j];
				let mut x4_j: u32 = x4;
				let t6 = core::mem::transmute::<R<2>, [u32; 32]>(x5);
				let mut x5_j: u64 = (t6[16 + j] as u64) << 32 | t6[j] as u64;
				loop {
					if !(x4_j < x2_j) { break; }
					x5_j = ((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(128)).wrapping_add((x4_j as u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					x3_j = (x3_j ^ (x5_j as u32)).wrapping_mul(2246822519u32);
					x3_j = (x3_j ^ (x5_j.wrapping_shr(32u64 as u32) as u32)).wrapping_mul(3266489917u32);
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x3);
				t8[j] = x3_j as u32;
				x3 = regs1(t8);
				let mut t9 = words2(x5);
				t9[j] = x5_j as u32;
				t9[16 + j] = (x5_j as u64 >> 32) as u32;
				x5 = regs2(t9);
			}
			break;
		}
		let t10 = splat(x4);
		let t11: R<1> = R([vcltq_u32(t10[0], x2[0])]);
		t1 = R([vandq_u32(t1[0], t11[0])]);
		if !any(&t1) { break; }
		let t12 = iota(x1i);
		let t13 = ix_on(t1, t12);
		x5 = ld_u64(x1b.wrapping_add((x4 as u64).wrapping_mul(8u64) as usize) as *const u8, t13, 128);
		let t14: R<1> = R([x5[0]]);
		let t15: R<1> = R([veorq_u32(x3[0], t14[0])]);
		let t16 = splat(2246822519u32);
		let t17: R<1> = R([vmulq_u32(t15[0], t16[0])]);
		x3 = R([vbslq_u32(t1[0], t17[0], x3[0])]);
		let t18 = shr64(x5, 32u64 as u32);
		let t19: R<1> = R([t18[0]]);
		let t20: R<1> = R([veorq_u32(x3[0], t19[0])]);
		let t21 = splat(3266489917u32);
		let t22: R<1> = R([vmulq_u32(t20[0], t21[0])]);
		x3 = R([vbslq_u32(t1[0], t22[0], x3[0])]);
		let t23: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t24 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t25: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x3[0], t25[0])]);
	return res;
}

/// `enc_slope`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183e8f1f6f98dd0f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<2> {
	let mut x4 = Z1;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x3_0, mut x3_8] = [Z2; 9];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2u32);
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat64(0i64 as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = i1e400aeec2aaaa2b(l, lid0, live, x1);
		let t5 = i1e400aeec2aaaa2b(l, lid0, live, x0);
		let t6 = i37750850ca7a666a(l, lid0, live, t4.as_ptr() as *const u8, 0u32, t5.as_ptr() as *const u8, 0u32);
		let t7 = iota(0u32);
		let t8 = ix_on(live, t7);
		x3_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t8, 16);
		let t9 = ix_on(live, t7);
		x3_8 = ld_u64((t6.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 16);
		x4 = lt64s(x3_8, splat64(0i64 as u64));
		let t10 = i0c3af27f6c67a55e(l, lid0, live, 0i64);
		let mut t11 = [[0u8; 16]; 16];
		let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t13 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[16 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[16 + j] as u64) << 32 | t13[j] as u64) as i64); }
		let t14 = ib29e4f83c8341f90(l, lid0, live, t10.as_ptr(), t11.as_ptr() as *const u8, 0u32);
		let mut t15 = [[0u8; 16]; 16];
		let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
		let t17 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
		for j in 0..16 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[16 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[16 + j] as u64) << 32 | t17[j] as u64) as i64); }
		let t18 = ibd10874c239b7478(l, lid0, live, x4, t14.as_ptr() as *const u8, 0u32, t15.as_ptr() as *const u8, 0u32);
		let t19 = ix_on(live, t7);
		x3_0 = ld_u64((t18.as_ptr() as *const u8) as *const u8, t19, 16);
		let t20 = ix_on(live, t7);
		x3_8 = ld_u64((t18.as_ptr() as *const u8).wrapping_add(8) as *const u8, t20, 16);
		let t21 = splat(1u32);
		let t22: R<1> = R([vsubq_u32(x2[0], t21[0])]);
		x5 = cat_w(lo(t22), Z1);
		x6 = shl64(x3_0, 16u64 as u32);
		x7 = shr64(x3_0, 48u64 as u32);
		let (mut t23xl, mut t23xh, mut t23yl, mut t23yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t23xl.as_mut_ptr().add(0), x7[0]); vst1q_u32(t23xh.as_mut_ptr().add(0), x7[1]); vst1q_u32(t23yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t23yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t23xh[j] as u64) << 32 | t23xl[j] as u64) as u64).checked_rem(((t23yh[j] as u64) << 32 | t23yl[j] as u64) as u64).unwrap_or(0) as u64; t23xl[j] = q as u32; t23xh[j] = (q >> 32) as u32; }
		let t24: R<1> = R([vld1q_u32(t23xl.as_ptr().add(0))]);
		let t25: R<1> = R([vld1q_u32(t23xh.as_ptr().add(0))]);
		x8 = cat_w(t24, t25);
		let t26 = shl64(x8, 32u64 as u32);
		let t27 = shr64(x6, 32u64 as u32);
		x9 = t26 | t27;
		let (mut t28xl, mut t28xh, mut t28yl, mut t28yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t28xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t28xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t28yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t28yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t28xh[j] as u64) << 32 | t28xl[j] as u64) as u64).checked_div(((t28yh[j] as u64) << 32 | t28yl[j] as u64) as u64).unwrap_or(0) as u64; t28xl[j] = q as u32; t28xh[j] = (q >> 32) as u32; }
		let t29: R<1> = R([vld1q_u32(t28xl.as_ptr().add(0))]);
		let t30: R<1> = R([vld1q_u32(t28xh.as_ptr().add(0))]);
		x10 = cat_w(t29, t30);
		let (mut t31xl, mut t31xh, mut t31yl, mut t31yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t31xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t31xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t31yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t31yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t31xh[j] as u64) << 32 | t31xl[j] as u64) as u64).checked_rem(((t31yh[j] as u64) << 32 | t31yl[j] as u64) as u64).unwrap_or(0) as u64; t31xl[j] = q as u32; t31xh[j] = (q >> 32) as u32; }
		let t32: R<1> = R([vld1q_u32(t31xl.as_ptr().add(0))]);
		let t33: R<1> = R([vld1q_u32(t31xh.as_ptr().add(0))]);
		x8 = cat_w(t32, t33);
		let t34 = shl64(x8, 32u64 as u32);
		let t35 = splat(4294967295u32);
		let t36: R<1> = R([vandq_u32(x6[0], t35[0])]);
		x9 = t34 | cat_w(t36, Z1);
		let t37 = shl64(x10, 32u64 as u32);
		let (mut t38xl, mut t38xh, mut t38yl, mut t38yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
		vst1q_u32(t38xl.as_mut_ptr().add(0), x9[0]); vst1q_u32(t38xh.as_mut_ptr().add(0), x9[1]); vst1q_u32(t38yl.as_mut_ptr().add(0), x5[0]); vst1q_u32(t38yh.as_mut_ptr().add(0), x5[1]);
		for j in 0..16 { let q = (((t38xh[j] as u64) << 32 | t38xl[j] as u64) as u64).checked_div(((t38yh[j] as u64) << 32 | t38yl[j] as u64) as u64).unwrap_or(0) as u64; t38xl[j] = q as u32; t38xh[j] = (q >> 32) as u32; }
		let t39: R<1> = R([vld1q_u32(t38xl.as_ptr().add(0))]);
		let t40: R<1> = R([vld1q_u32(t38xh.as_ptr().add(0))]);
		let t41 = cat_w(t39, t40);
		x11 = t37 | t41;
		let mut t42 = Z2;
		let t43: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t44: R<1> = R([vbicq_u32(live[0], x4[0])]);
		{
			let t45 = splat64(0u64) - x11;
			t42 = R(core::array::from_fn(|r| vbslq_u32(t43[0], t45[r], t42[r])));
		}
		{
			t42 = R(core::array::from_fn(|r| vbslq_u32(t44[0], x11[r], t42[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t42[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ukl_ld_window`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18532676ed254490(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<2> {
	let mut x4 = Z1;
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x2) == (8u32)) {
		let t0 = x0 + x1;
		res = lda_u64(t0, live);
		return res;
	}
	if ((x2) == (4u32)) {
		let t1 = x0 + x1;
		let t2 = lda_u32(t1, live);
		res = cat_w(lo(t2), Z1);
		return res;
	}
	if ((x2) == (2u32)) {
		let t3 = x0 + x1;
		let t4 = lda_u16(t3, live);
		res = cat_w(lo(t4), Z1);
		return res;
	}
	if ((x2) == (1u32)) {
		let t5 = x0 + x1;
		let t6 = lda_u8(t5, live);
		res = cat_w(lo(t6), Z1);
		return res;
	}
	let t7 = x0 + x1;
	let t8 = x0 + x1;
	let t9 = splat(7u32);
	let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([t10[0]]);
	x3 = t7 - cat_w(t11, Z1);
	let t12 = addrs_w(x3, live);
	let t13 = x0 + x1;
	let t14: R<1> = R([vandq_u32(t13[0], t9[0])]);
	let t15 = splat(8u32);
	x4 = R([vmulq_u32(t14[0], t15[0])]);
	let t16 = ldj_u64(|j| (t12[j] as *const u8) as *const u8);
	let t17: R<1> = R([x4[0]]);
	x5 = shrv64(t16, t17);
	let t18 = Z1;
	let t19: R<1> = R([vcneq_u32(x4[0], t18[0])]);
	let t20 = splat(x2.wrapping_mul(8u32));
	let t21: R<1> = R([vaddq_u32(x4[0], t20[0])]);
	let t22 = splat(64u32);
	let t23: R<1> = R([vcgtq_u32(t21[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(t19[0], t23[0])]);
	let mut t25 = Z2;
	let t26: R<1> = R([vandq_u32(live[0], t24[0])]);
	let t27: R<1> = R([vbicq_u32(live[0], t24[0])]);
	{
		let t28 = x3 + splat64(1u64.wrapping_mul(8u64));
		let t29: [usize; 16] = core::array::from_fn(|j| t12[j].wrapping_add(1u64.wrapping_mul(8u64) as u64 as usize));
		let t30 = ldj_u64(|j| (t29[j] as *const u8) as *const u8);
		let t31: R<1> = R([vsubq_u32(t22[0], x4[0])]);
		let t32: R<1> = R([t31[0]]);
		let t33 = shlv64(t30, t32);
		let t34 = x5 | t33;
		t25 = R(core::array::from_fn(|r| vbslq_u32(t26[0], t34[r], t25[r])));
	}
	{
		t25 = R(core::array::from_fn(|r| vbslq_u32(t27[0], x5[r], t25[r])));
	}
	res = t25;
	return res;
}

/// `wn_cap`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i185d9732d95c0e91(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 4u32;
	} else {
		t0 = 16u32;
	}
	res = i5f297755dbfa6683(l, lid0, live, x0, t0);
	return res;
}

/// `ukl_atomic_exchange`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18748cbb1bc0f8a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
	let mut t2 = [0u32; 16];
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[16 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0))]);
	return res;
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i189c520515c550b7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = if2f2803e12d54078(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18a1b3b9a4907977(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 16] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 16] = [[0u8; 64]; 16];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 16];
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[16 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[16 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..16 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = i2ce8e3cd9b29000f(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = i2ce8e3cd9b29000f(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 16];
		let t20 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
		for j in 0..16 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[16 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[16 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..16 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 16];
	let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 32]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 32]>(x2_56);
	for j in 0..16 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[16 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[16 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..16 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

