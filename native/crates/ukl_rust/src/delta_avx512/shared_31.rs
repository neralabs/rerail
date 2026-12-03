//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_sort_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i905aad1461437ddc(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i413d76ab743ee4d6(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i413d76ab743ee4d6(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `ic_run_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9093d58b20966ed4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(12u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(16u64);
	let t2 = lda_u32(t1, live);
	let t3: R<1> = R([vcgeq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic222c997abfacc75(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i2e9b44fd035b876b(l, lid0, t5, x0);
		}
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t13: R<2>;
		let t14 = bits(&t6);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t16 = [0u32; 32];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ibe3b12774145c74b(l, lid0, splat(u32::MAX), ((t15[16 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8);
				let t19: u64 = t18 as usize as u64;
				t16[j] = t19 as u32;
				t16[16 + j] = (t19 >> 32) as u32;
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			t13 = ibb3056cac68f2731(l, lid0, t6, x0);
		}
		let t20: R<1> = R([x1[0]]);
		let t21: R<1> = R([x2[0]]);
		let t22 = cat_w(t20, Z1) * cat_w(t21, Z1);
		let t23: R<2>;
		let t24 = bits(&t6);
		if t24.count_ones() <= 2 {
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t26 = [0u32; 32];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = i889334a4d0167dda(l, lid0, splat(u32::MAX), t25[j]);
				let t29: u64 = t28;
				t26[j] = t29 as u32;
				t26[16 + j] = (t29 >> 32) as u32;
			}
			t23 = core::mem::transmute::<[u32; 32], R<2>>(t26);
		} else {
			t23 = i5ea57dfc800e1234(l, lid0, t6, x2);
		}
		let t30: R<2>;
		let t31 = bits(&t6);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 32]>(t13);
			let t33 = core::mem::transmute::<R<2>, [u32; 32]>(t22);
			let t34 = core::mem::transmute::<R<2>, [u32; 32]>(t23);
			let mut t35 = [0u32; 32];
			let mut t36 = t31;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i8c3f977d400ef2df(l, lid0, splat(u32::MAX), ((t32[16 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, (t33[16 + j] as u64) << 32 | t33[j] as u64, (t34[16 + j] as u64) << 32 | t34[j] as u64);
				let t38: u64 = t37;
				t35[j] = t38 as u32;
				t35[16 + j] = (t38 >> 32) as u32;
			}
			t30 = core::mem::transmute::<[u32; 32], R<2>>(t35);
		} else {
			t30 = i800022d4b7c7e079(l, lid0, t6, t13, t22, t23);
		}
		let t39: R<1> = R([t30[0]]);
		t4 = R([vbslq_u32(t6[0], t39[0], t4[0])]);
	}
	res = t4;
	return res;
}

/// `r64`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a502af94061c4f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(63u32) & (!63u32);
	return res;
}

/// `wv_level`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90a7752f1c9ce374(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let [mut x9, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i8b008846a4031683(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = i5e2fdd4b63d9a0fa(l, lid0, live, x0, x1, x2, x4, t1, x3);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t11 = live;
	let mut t12 = Z1;
	loop {
		let t13 = splat(x10);
		let t14: R<1> = R([vcltq_u32(t13[0], x7[0])]);
		t11 = R([vandq_u32(vbicq_u32(t11[0], t12[0]), t14[0])]);
		if !any(&t11) { break; }
		let mut t15 = Z1;
		let t16: R<1>;
		let t17 = bits(&t11);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
			let mut t19 = [0u32; 16];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = iefafc038501827ae(l, lid0, splat(u32::MAX), x1, t18[j], x10);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
		} else {
			let t22 = splat64(x1 as usize as u64);
			let t23 = splat(x10);
			t16 = ib2368cf0b08a1b61(l, lid0, t11, t22, x6, t23);
		}
		x11 = t16;
		let t24: R<1>;
		let t25 = bits(&t11);
		if t25.count_ones() <= 2 {
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
			let mut t27 = [0u32; 16];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t26[j]);
				t27[j] = t29;
			}
			t24 = core::mem::transmute::<[u32; 16], R<1>>(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			t24 = ie3f59bb709e17b41(l, lid0, t11, t30, x11);
		}
		let t31: R<1>;
		let t32 = bits(&t11);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 16]>(t24);
			let mut t34 = [0u32; 16];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i094ffa6fb960e195(l, lid0, splat(u32::MAX), t33[j]);
				t34[j] = if t36 { u32::MAX } else { 0 };
			}
			t31 = core::mem::transmute::<[u32; 16], R<1>>(t34);
		} else {
			t31 = i432ee795c44c84ee(l, lid0, t11, t24);
		}
		let t37: R<1> = R([vandq_u32(t11[0], t31[0])]);
		if any(&t37) {
			t12 = R([vorrq_u32(t12[0], t37[0])]);
		}
		let t38: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t11[0], live[0]), t12[0]), t15[0])]);
		if any(&t38) {
			let t39: R<1>;
			let t40 = bits(&t38);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t41[j]);
					t42[j] = t44;
				}
				t39 = core::mem::transmute::<[u32; 16], R<1>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				t39 = iad5df55d7c5124bd(l, lid0, t38, t45, x11);
			}
			let t46 = splat(4294967295u32);
			let t47: R<1> = R([vceqq_u32(t39[0], t46[0])]);
			let t48: R<1> = R([vbicq_u32(t38[0], t47[0])]);
			let mut t49: R<1> = t47;
			if any(&t48) {
				let t50: R<1>;
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let t52 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t53 = [0u32; 16];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x1, t52[j]);
						t53[j] = t55;
					}
					t50 = core::mem::transmute::<[u32; 16], R<1>>(t53);
				} else {
					let t56 = splat64(x1 as usize as u64);
					t50 = i1501218a68f73c85(l, lid0, t48, t56, x11);
				}
				let t57 = splat(255u32);
				let t58: R<1> = R([vcneq_u32(t50[0], t57[0])]);
				t49 = R([vbslq_u32(t48[0], t58[0], t49[0])]);
			}
			let t59: R<1> = R([vbicq_u32(t38[0], t49[0])]);
			let mut t60: R<1> = t49;
			if any(&t59) {
				let t61: R<1>;
				let t62 = bits(&t59);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t64 = [0u32; 16];
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						let t66 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t63[j]);
						t64[j] = t66;
					}
					t61 = core::mem::transmute::<[u32; 16], R<1>>(t64);
				} else {
					let t67 = splat64(x1 as usize as u64);
					t61 = ie3f59bb709e17b41(l, lid0, t59, t67, x11);
				}
				let t68 = splat(7u32);
				let t69: R<1> = R([vceqq_u32(t61[0], t68[0])]);
				t60 = R([vbslq_u32(t59[0], t69[0], t60[0])]);
			}
			let t70: R<1> = R([vandq_u32(t38[0], t60[0])]);
			if any(&t70) {
				t15 = R([vorrq_u32(t15[0], t70[0])]);
			}
			let t71: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t38[0], live[0]), t12[0]), t15[0])]);
			if any(&t71) {
				let t72: R<1>;
				let t73 = bits(&t71);
				if t73.count_ones() <= 2 {
					let t74 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t75 = [0u32; 16];
					let mut t76 = t73;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x1, t74[j]);
						t75[j] = t77;
					}
					t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
				} else {
					let t78 = splat64(x1 as usize as u64);
					t72 = i7c06c1558ed043dc(l, lid0, t71, t78, x11);
				}
				let t79: R<1>;
				let t80 = bits(&t71);
				if t80.count_ones() <= 2 {
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(t72);
					let mut t82 = [0u32; 16];
					let mut t83 = t80;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84 = ia84cdeba6a5c086c(l, lid0, splat(u32::MAX), x2, t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t84[0]);
					}
					t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
				} else {
					let t85 = splat64(x2 as usize as u64);
					t79 = id498eff907f92423(l, lid0, t71, t85, t72);
				}
				x12 = t79;
				let t86: R<1> = R([vceqq_u32(x12[0], t46[0])]);
				let t87: R<1> = R([vbicq_u32(t71[0], t86[0])]);
				let mut t88: R<1> = t86;
				if any(&t87) {
					let t89: R<1>;
					let t90 = bits(&t87);
					if t90.count_ones() <= 2 {
						let t91 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t92 = [0u32; 16];
						let mut t93 = t90;
						while t93 != 0 {
							let j = t93.trailing_zeros() as usize;
							t93 &= t93 - 1;
							let t94 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t91[j], 4u32);
							t92[j] = t94;
						}
						t89 = core::mem::transmute::<[u32; 16], R<1>>(t92);
					} else {
						let t95 = splat64(x2 as usize as u64);
						t89 = i5fc9e3d704c246fd(l, lid0, t87, t95, x12, 4u32);
					}
					let t96: R<1> = R([vceqq_u32(t89[0], t46[0])]);
					t88 = R([vbslq_u32(t87[0], t96[0], t88[0])]);
				}
				let t97: R<1> = R([vbicq_u32(t71[0], t88[0])]);
				let mut t98: R<1> = t88;
				if any(&t97) {
					let t99: R<1>;
					let t100 = bits(&t97);
					if t100.count_ones() <= 2 {
						let t101 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t102 = [0u32; 16];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t101[j], 4u32);
							t102[j] = t104;
						}
						t99 = core::mem::transmute::<[u32; 16], R<1>>(t102);
					} else {
						let t105 = splat64(x2 as usize as u64);
						t99 = i5fc9e3d704c246fd(l, lid0, t97, t105, x12, 4u32);
					}
					let t106: R<1>;
					let t107 = bits(&t97);
					if t107.count_ones() <= 2 {
						let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t99);
						let mut t109 = [0u32; 16];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x2, t108[j]);
							t109[j] = if t111 { u32::MAX } else { 0 };
						}
						t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
					} else {
						let t112 = splat64(x2 as usize as u64);
						t106 = i34384edc517d1117(l, lid0, t97, t112, t99);
					}
					let t113: R<1> = R([vmvnq_u32(t106[0])]);
					t98 = R([vbslq_u32(t97[0], t113[0], t98[0])]);
				}
				let t114: R<1> = R([vandq_u32(t71[0], t98[0])]);
				if any(&t114) {
					t15 = R([vorrq_u32(t15[0], t114[0])]);
				}
				let t115: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t71[0], live[0]), t12[0]), t15[0])]);
				if any(&t115) {
					let t116: R<1>;
					let t117 = bits(&t115);
					if t117.count_ones() <= 2 {
						let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t119 = [0u32; 16];
						let mut t120 = t117;
						while t120 != 0 {
							let j = t120.trailing_zeros() as usize;
							t120 &= t120 - 1;
							let t121 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t118[j]);
							t119[j] = t121;
						}
						t116 = core::mem::transmute::<[u32; 16], R<1>>(t119);
					} else {
						let t122 = splat64(x1 as usize as u64);
						t116 = iad5df55d7c5124bd(l, lid0, t115, t122, x11);
					}
					let t123 = splat(4u32);
					let t124: R<1> = R([vaddq_u32(t123[0], t116[0])]);
					let t125: R<1>;
					let t126 = bits(&t115);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(t124);
						let mut t128 = [0u32; 16];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t127[j]);
							t128[j] = t130;
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t128);
					} else {
						let t131 = splat64(x4 as usize as u64);
						t125 = i5eb6b67aede8ef98(l, lid0, t115, t131, t1, t124);
					}
					let t132 = ix_on(t115, t125);
					x13 = ld_u32(x4 as *const u8, t132, 1);
					let t133: R<1>;
					let t134 = bits(&t115);
					if t134.count_ones() <= 2 {
						let t135 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
						let mut t136 = [0u32; 16];
						let mut t137 = t134;
						while t137 != 0 {
							let j = t137.trailing_zeros() as usize;
							t137 &= t137 - 1;
							let t138 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t135[j]);
							t136[j] = t138;
						}
						t133 = core::mem::transmute::<[u32; 16], R<1>>(t136);
					} else {
						let t139 = splat64(x1 as usize as u64);
						t133 = i4e7f85ed6c92bde8(l, lid0, t115, t139, x11);
					}
					let t140 = splat(2u32);
					let t141: R<1> = R([vceqq_u32(t133[0], t140[0])]);
					let mut t142 = Z1;
					let t143: R<1> = R([vandq_u32(t115[0], t141[0])]);
					let t144: R<1> = R([vbicq_u32(t115[0], t141[0])]);
					if any(&t143) {
						let t145: R<1>;
						let t146 = bits(&t143);
						if t146.count_ones() <= 2 {
							let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t148 = [0u32; 16];
							let mut t149 = t146;
							while t149 != 0 {
								let j = t149.trailing_zeros() as usize;
								t149 &= t149 - 1;
								let t150 = icdb8a3469405e6fc(l, lid0, splat(u32::MAX), x2, x3, t147[j]);
								t148[j] = t150;
							}
							t145 = core::mem::transmute::<[u32; 16], R<1>>(t148);
						} else {
							let t151 = splat64(x2 as usize as u64);
							t145 = i65c44fa4aefaaf28(l, lid0, t143, t151, x3, x12);
						}
						t142 = R([vbslq_u32(t143[0], t145[0], t142[0])]);
					}
					{
						t142 = R([vbslq_u32(t144[0], t46[0], t142[0])]);
					}
					x14 = t142;
					let t152: R<1> = R([vceqq_u32(x14[0], t46[0])]);
					let t153 = splat(2147483648u32);
					let t154: R<1> = R([vandq_u32(x13[0], t153[0])]);
					let t155: R<1> = R([vcneq_u32(t154[0], t2[0])]);
					let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
					let t157: R<1> = R([vandq_u32(t115[0], t156[0])]);
					let mut t158: R<1> = t156;
					if any(&t157) {
						let t159: R<1>;
						let t160 = bits(&t157);
						if t160.count_ones() <= 2 {
							let t161 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t162 = [0u32; 16];
							let mut t163 = t160;
							while t163 != 0 {
								let j = t163.trailing_zeros() as usize;
								t163 &= t163 - 1;
								let t164 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, x3, t161[j]);
								t162[j] = t164;
							}
							t159 = core::mem::transmute::<[u32; 16], R<1>>(t162);
						} else {
							let t165 = splat64(x2 as usize as u64);
							t159 = i3a7e3e0f15190c05(l, lid0, t157, t165, x3, x12);
						}
						let t166: R<1> = R([vcneq_u32(t159[0], t46[0])]);
						t158 = R([vbslq_u32(t157[0], t166[0], t158[0])]);
					}
					let t167: R<1> = R([vandq_u32(t115[0], t158[0])]);
					if any(&t167) {
						let t168: R<1>;
						let t169 = bits(&t167);
						if t169.count_ones() <= 2 {
							let t170 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t171 = [0u32; 16];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, x3, t170[j]);
								t171[j] = t173;
							}
							t168 = core::mem::transmute::<[u32; 16], R<1>>(t171);
						} else {
							let t174 = splat64(x2 as usize as u64);
							t168 = i3a7e3e0f15190c05(l, lid0, t167, t174, x3, x12);
						}
						let t175: R<1>;
						let t176 = bits(&t167);
						if t176.count_ones() <= 2 {
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
							let mut t178 = [0u32; 16];
							let mut t179 = t176;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180 = iee2fb2b318d67f17(l, lid0, splat(u32::MAX), x2, x3, t177[j]);
								t178[j] = t180;
							}
							t175 = core::mem::transmute::<[u32; 16], R<1>>(t178);
						} else {
							let t181 = splat64(x2 as usize as u64);
							t175 = i3a7e3e0f15190c05(l, lid0, t167, t181, x3, x12);
						}
						let t182: R<2>;
						let t183 = bits(&t167);
						if t183.count_ones() <= 2 {
							let t184 = core::mem::transmute::<R<1>, [u32; 16]>(t175);
							let mut t185 = [0u32; 32];
							let mut t186 = t183;
							while t186 != 0 {
								let j = t186.trailing_zeros() as usize;
								t186 &= t186 - 1;
								let t187 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, x3, t184[j]);
								let t188: u64 = t187 as usize as u64;
								t185[j] = t188 as u32;
								t185[16 + j] = (t188 >> 32) as u32;
							}
							t182 = core::mem::transmute::<[u32; 32], R<2>>(t185);
						} else {
							t182 = i61dbbb1bb7f3ea5f(l, lid0, t167, x0, x3, t175);
						}
						let t189: R<1>;
						let t190 = bits(&t167);
						if t190.count_ones() <= 2 {
							let t191 = core::mem::transmute::<R<2>, [u32; 32]>(t182);
							let mut t192 = [0u32; 16];
							let mut t193 = t190;
							while t193 != 0 {
								let j = t193.trailing_zeros() as usize;
								t193 &= t193 - 1;
								let t194 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t191[16 + j] as u64) << 32 | t191[j] as u64) as usize as *const u8);
								t192[j] = t194;
							}
							t189 = core::mem::transmute::<[u32; 16], R<1>>(t192);
						} else {
							t189 = i6cd760f636978dbc(l, lid0, t167, t182);
						}
						let t195 = splat(1u32);
						let t196: R<1> = R([vsubq_u32(t189[0], t195[0])]);
						let t197: R<2>;
						let t198 = bits(&t167);
						if t198.count_ones() <= 2 {
							let t199 = core::mem::transmute::<R<1>, [u32; 16]>(t168);
							let t200 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
							let t201 = core::mem::transmute::<R<1>, [u32; 16]>(t196);
							let mut t202 = [0u32; 32];
							let mut t203 = t198;
							while t203 != 0 {
								let j = t203.trailing_zeros() as usize;
								t203 &= t203 - 1;
								let t204 = i25e1400d01b3b8af(l, lid0, splat(u32::MAX), x0, x3, t199[j], t200[j], t201[j]);
								let t205: u64 = t204 as u64;
								t202[j] = t205 as u32;
								t202[16 + j] = (t205 >> 32) as u32;
							}
							t197 = core::mem::transmute::<[u32; 32], R<2>>(t202);
						} else {
							t197 = ib8ccad89a763bd52(l, lid0, t167, x0, x3, t168, x13, t196);
						}
						x15 = R(core::array::from_fn(|r| vbslq_u32(t167[0], t197[r], x15[r])));
					}
					let t206: R<1> = R([vbicq_u32(t115[0], t158[0])]);
					if any(&t206) {
						let t207: R<1> = R([vcneq_u32(x14[0], t46[0])]);
						let t208: R<1> = R([vandq_u32(t206[0], t207[0])]);
						if any(&t208) {
							let t209: R<2>;
							let t210 = bits(&t208);
							if t210.count_ones() <= 2 {
								let t211 = core::mem::transmute::<R<1>, [u32; 16]>(x14);
								let mut t212 = [0u32; 32];
								let mut t213 = t210;
								while t213 != 0 {
									let j = t213.trailing_zeros() as usize;
									t213 &= t213 - 1;
									let t214 = i2c7db2cdd5a0dede(l, lid0, splat(u32::MAX), x0, x3, t211[j]);
									let t215: u64 = t214 as usize as u64;
									t212[j] = t215 as u32;
									t212[16 + j] = (t215 >> 32) as u32;
								}
								t209 = core::mem::transmute::<[u32; 32], R<2>>(t212);
							} else {
								t209 = i61dbbb1bb7f3ea5f(l, lid0, t208, x0, x3, x14);
							}
							x16 = t209;
							let t216 = addrs_w(x16, t208);
							let t217: R<1>;
							let t218 = bits(&t208);
							if t218.count_ones() <= 2 {
								let t219 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let mut t220 = [0u32; 16];
								let mut t221 = t218;
								while t221 != 0 {
									let j = t221.trailing_zeros() as usize;
									t221 &= t221 - 1;
									let t222 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t219[16 + j] as u64) << 32 | t219[j] as u64) as usize as *const u8);
									t220[j] = t222;
								}
								t217 = core::mem::transmute::<[u32; 16], R<1>>(t220);
							} else {
								t217 = i6cd760f636978dbc(l, lid0, t208, x16);
							}
							let t223 = splat(1u32);
							let t224: R<1> = R([vsubq_u32(t217[0], t223[0])]);
							let t225: R<2>;
							let t226 = bits(&t208);
							if t226.count_ones() <= 2 {
								let t227 = core::mem::transmute::<R<2>, [u32; 32]>(x16);
								let t228 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
								let t229 = core::mem::transmute::<R<1>, [u32; 16]>(t224);
								let mut t230 = [0u32; 32];
								let mut t231 = t226;
								while t231 != 0 {
									let j = t231.trailing_zeros() as usize;
									t231 &= t231 - 1;
									let t232 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t227[16 + j] as u64) << 32 | t227[j] as u64) as usize as *const u8, t228[j], t229[j]);
									let t233: u64 = t232 as u64;
									t230[j] = t233 as u32;
									t230[16 + j] = (t233 >> 32) as u32;
								}
								t225 = core::mem::transmute::<[u32; 32], R<2>>(t230);
							} else {
								t225 = ida10d64194e4ab8c(l, lid0, t208, x16, x13, t224);
							}
							x15 = R(core::array::from_fn(|r| vbslq_u32(t208[0], t225[r], x15[r])));
						}
						let t234: R<1> = R([vbicq_u32(t206[0], t207[0])]);
						if any(&t234) {
							let t235: R<1>;
							let t236 = bits(&t234);
							if t236.count_ones() <= 2 {
								let t237 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
								let mut t238 = [0u32; 16];
								let mut t239 = t236;
								while t239 != 0 {
									let j = t239.trailing_zeros() as usize;
									t239 &= t239 - 1;
									let t240 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t237[j]);
									t238[j] = t240;
								}
								t235 = core::mem::transmute::<[u32; 16], R<1>>(t238);
							} else {
								let t241 = splat64(x1 as usize as u64);
								t235 = i4e7f85ed6c92bde8(l, lid0, t234, t241, x11);
							}
							let t242: R<1>;
							let t243 = bits(&t234);
							if t243.count_ones() <= 2 {
								let mut t244 = [0u32; 16];
								let mut t245 = t243;
								while t245 != 0 {
									let j = t245.trailing_zeros() as usize;
									t245 &= t245 - 1;
									let t246 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t244[j] = t246;
								}
								t242 = core::mem::transmute::<[u32; 16], R<1>>(t244);
							} else {
								let t247 = splat64(x4 as usize as u64);
								t242 = i5eb6b67aede8ef98(l, lid0, t234, t247, t1, t140);
							}
							let t248 = ix_on(t234, t242);
							let t249 = ld_u32(x4 as *const u8, t248, 1);
							let t250: R<1>;
							let t251 = bits(&t234);
							if t251.count_ones() <= 2 {
								let t252 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
								let t253 = core::mem::transmute::<R<1>, [u32; 16]>(t235);
								let t254 = core::mem::transmute::<R<1>, [u32; 16]>(t249);
								let mut t255 = [0u32; 16];
								let mut t256 = t251;
								while t256 != 0 {
									let j = t256.trailing_zeros() as usize;
									t256 &= t256 - 1;
									let t257: *const u8 = ((t10.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(256));
									let t258 = i1bd9421cf38d5430(l, lid0, splat(u32::MAX), t257, t252[j], t253[j], t254[j] as i32);
									t255[j] = t258;
								}
								t250 = core::mem::transmute::<[u32; 16], R<1>>(t255);
							} else {
								t250 = i3a2ca23612121d7f(l, lid0, t234, t10.as_ptr() as *const u8, 0u32, x12, t235, t249);
							}
							let t259: R<1>;
							let t260 = bits(&t234);
							if t260.count_ones() <= 2 {
								let t261 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
								let mut t262 = [0u32; 16];
								let mut t263 = t260;
								while t263 != 0 {
									let j = t263.trailing_zeros() as usize;
									t263 &= t263 - 1;
									let t264 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t261[j], 1u32);
									t262[j] = t264;
								}
								t259 = core::mem::transmute::<[u32; 16], R<1>>(t262);
							} else {
								let t265 = splat64(x2 as usize as u64);
								t259 = i5fc9e3d704c246fd(l, lid0, t234, t265, x12, 1u32);
							}
							let t266 = splat(1u32);
							let t267: R<1> = R([vsubq_u32(t259[0], t266[0])]);
							let t268 = i1c165f4b51a4f777(l, lid0, t234, x0, t250, x13, t267);
							x15 = R(core::array::from_fn(|r| vbslq_u32(t234[0], t268[r], x15[r])));
						}
					}
					let t269 = lt64s(x9, x15);
					let t270: R<1> = R([vandq_u32(t115[0], t269[0])]);
					{
						x9 = R(core::array::from_fn(|r| vbslq_u32(t270[0], x15[r], x9[r])));
					}
				}
			}
		}
		let t271: R<1> = R([vbicq_u32(vandq_u32(t11[0], live[0]), t12[0])]);
		let t272 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90b7b4e4cfcb64c5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90e02a5949902a02(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 352);
	let t3 = i224deda631a1b958(l, lid0, live, x0b, x0i, t2);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = R([vsubq_u32(t9[0], t11[0])]);
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = i5778e131cb2a4e89(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t12 = i5e5a5c9e6162db6c(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t19: R<1> = R([vcltq_u32(x1[0], t18[0])]);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 352);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23: R<1> = R([vceqq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vorrq_u32(t19[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t5[0], t24[0])]);
		if any(&t25) {
			let t26: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t25[0], t26[0], (*x3)[0])]);
			let mut t27 = Z1;
			let t28: R<1> = R([vandq_u32(t25[0], (*x3)[0])]);
			let t29: R<1> = R([vbicq_u32(t25[0], (*x3)[0])]);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<1>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i802454d4e888592b(l, lid0, t28, t33);
				}
				let t40: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				let t41: R<1> = R([vsubq_u32(t40[0], x6[0])]);
				let t42: R<2>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
					let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
					let mut t46 = [0u32; 32];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[16 + j] = (t49 >> 32) as u32;
					}
					t42 = core::mem::transmute::<[u32; 32], R<2>>(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i2d573bf9f58babea(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<1> = R([t42[0]]);
				t27 = R([vbslq_u32(t28[0], t51[0], t27[0])]);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54: R<1> = R([vaddq_u32(t53[0], x1[0])]);
				t27 = R([vbslq_u32(t29[0], t54[0], t27[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t27[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			for j in 0..16 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		let t56: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t56) {
			let t57: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t57[0])]);
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i224deda631a1b958(l, lid0, t56, x0b, x0i, t59);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			for j in 0..16 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	res
}

/// `wave_retract_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91156ffd1b01b6ab(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_open_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9124c207d24a4801(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i288d0eea45a14127(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i288d0eea45a14127(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `text_char`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i917c19a67cad7346(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(55296u32);
	let t1: R<1> = R([vcltq_u32(x0[0], t0[0])]);
	let t2 = splat(57344u32);
	let t3: R<1> = R([vcgeq_u32(x0[0], t2[0])]);
	let t4 = splat(1114111u32);
	let t5: R<1> = R([vcleq_u32(x0[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
	res = R([vorrq_u32(t1[0], t6[0])]);
	return res;
}

/// `clif_f17_end_of`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i918d9aa03d341b39(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = icafcd1bce6875212(l, lid0, live, x0, &mut (*x1), x2, x3);
	res = if19b921e7ba2c3e0(l, lid0, live, x0, &mut (*x1), x2, x3, t0);
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91bdfddec1eeb600(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 352);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 352);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 352);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i3c168152f64f11b3(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t10 = ia753b3d7000d7a5e(l, lid0, live, t9, x2);
		}
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t18: R<1> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 352);
			let t21: R<1>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
				let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t25 = [0u32; 16];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i25cb169f4e441ea2(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = vgetq_lane_u32::<0>(t27[0]);
				}
				t21 = core::mem::transmute::<[u32; 16], R<1>>(t25);
			} else {
				t21 = ic058af8fee966a2d(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
			t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
		}
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_place_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91e2d43ee203b68a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i04413c2151f27d1a(l, lid0, live, x0, x1, x2, 1i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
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

/// `rr_kind`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i925df3a2d2868c91(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ide152e2646c320f4(l, lid0, live, x0, x1);
	let t1 = splat(65535u32);
	res = R([vandq_u32(t0[0], t1[0])]);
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

/// `clif_f16_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92ca30a4bd2b894a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let [mut x4, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x3[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
	let t1 = ia74546467c0ccf69(l, lid0, live, x0, &mut (*x1), x2, 0u32, t0);
	let t2 = splat(1023u32);
	let t3: R<1> = R([vandq_u32(x3[0], t2[0])]);
	let t4 = ie0cbc76e7f5bb6b6(l, lid0, live, x0, &mut (*x1), x2, t1, t3, 1u32);
	x4 = R([t4[0]]);
	x5 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 76u32);
	let t5: R<1> = R([vcltq_u32(x4[0], x5[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		res = R([vbslq_u32(t6[0], x4[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t7 = if7d09b2069b20c50(l, lid0, live, x0, &mut (*x1), x2, 0u32, x3);
		x6 = R([t7[0]]);
		let t8: R<1> = R([vsubq_u32(x4[0], x5[0])]);
		let t9 = ie875493852b66e2b(l, lid0, live, x0, &mut (*x1), x2, 80u32);
		let t10: R<1> = R([vmulq_u32(t8[0], t9[0])]);
		let t11: R<1> = R([vaddq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vaddq_u32(t11[0], x6[0])]);
		res = R([vbslq_u32(live[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `merge_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92cbc6c76969ac84(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 16];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 16], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 16];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ia746519cfb43e950(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 16], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ia746519cfb43e950(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 16]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					idc2664276807d1d5(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `consolidate_seal_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i930a9e575e9a5761(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_t_hop`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93106c2f3c4efde2(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vaddq_u32(x3[0], x4[0])]);
	let t1 = splat(1u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t2)))));
	let t4 = x1 + splat64((4u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t5 = lda_u32(t4, live);
	let t6 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t3)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t5)))));
	let t7: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	res = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t6)), ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(t7)))));
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i934729109d25be14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = 0u32;
		return res;
	}
	let t0 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x3 = (a1.wrapping_add((t0 as u64) as usize) as *const u8).read_unaligned() as u32;
	let mut t1: bool = !a2;
	if !t1 {
		t1 = x3 != 92u32;
	}
	if t1 {
		let t2: u32;
		if ((x3) < (128u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x3) < (224u32)) {
				t3 = 2u32;
			} else {
				let t4: u32;
				if ((x3) < (240u32)) {
					t4 = 3u32;
				} else {
					t4 = 4u32;
				}
				t3 = t4;
			}
			t2 = t3;
		}
		x4 = t2;
		(x2 as *mut u32).write_unaligned(x3);
		x5 = 1u32;
		loop {
			let mut t5: bool = x5 < x4;
			if t5 {
				t5 = (x1 as *const u32).read_unaligned() < a0;
			}
			if !t5 { break; }
			let t6 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
			(x2 as *mut u32).write_unaligned((x2 as *const u32).read_unaligned() | ((a1.wrapping_add((t6 as u64) as usize) as *const u8).read_unaligned() as u32).wrapping_shl(8u32.wrapping_mul(x5) as u32));
			let t7 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	if (((x1 as *const u32).read_unaligned()) >= (a0)) {
		res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
		return res;
	}
	let t8 = (x1 as *const u32).read_unaligned();
	(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_add(1u32));
	x6 = (a1.wrapping_add((t8 as u64) as usize) as *const u8).read_unaligned() as u32;
	let t9: u32 = match x6 { 34u32 => 0u32, 92u32 => 1u32, 110u32 => 2u32, 116u32 => 3u32, 114u32 => 4u32, 117u32 => 5u32, _ => 6u32 };
	't10: {
		if t9 <= 0u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 34u32, x2);
			return res;
		}
		if t9 <= 1u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
		if t9 <= 2u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 10u32, x2);
			return res;
		}
		if t9 <= 3u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 9u32, x2);
			return res;
		}
		if t9 <= 4u32 {
			res = id3f687ad0e2f3038(l, lid0, live, 13u32, x2);
			return res;
		}
		if t9 <= 5u32 {
			x7 = i21474ae777e5271c(l, lid0, live, x0, x1);
			let t11: u32;
			if ((x7) == (4294967295u32)) {
				t11 = 4294967295u32;
			} else {
				t11 = id3f687ad0e2f3038(l, lid0, live, x7, x2);
			}
			res = t11;
			return res;
		}
		if t9 <= 6u32 {
			let t12 = (x1 as *const u32).read_unaligned();
			(x1 as *mut u32).write_unaligned((x1 as *const u32).read_unaligned().wrapping_sub(1u32));
			res = id3f687ad0e2f3038(l, lid0, live, 92u32, x2);
			return res;
		}
	}
	res
}

/// `house_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i93b54c78339a1efc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_tape_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i94cbde6382f2335e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 21], x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = (12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	let t1 = splat(17u32);
	let t2: R<1> = R([vceqq_u32((*((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 1) as *mut R<1>)).0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = i76ac0119611a50b6(l, lid0, t3, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i8aadaeb906155f57(l, lid0, live, x0, &mut (*x1), x2, x3);
		res = R([vbslq_u32(live[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9569f2c8ce27f257(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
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
				let t8 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i365feb83d7ee1fe2(l, lid0, t0, x0, t9);
		}
		x5 = idf1aaa5d8dc05065(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = i3d4c7d75747b51e4(l, lid0, t0, x0, x4);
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

/// `wave_source_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i958c7feaf9864632(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let [mut x35, mut x37] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i658c08ff96545426(l, lid0, live, x33, t12, x34, x32, (arg2 as *const u32).read_unaligned(), 1u32);
		let t13 = splat(4294967295u32);
		let t14: R<1> = R([vceqq_u32(x35[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t18 = i556270d6317fc0ac(l, lid0, live, arg1, t16, t17, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t21 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t23 = splat64(0u64);
			let t24 = Z1;
			x37 = id87ac933e858b9ad(l, lid0, live, t0.as_ptr(), x33, t19, t20, t21, t22, t18.as_ptr(), x34, x32, x35, 1u32, t23, t24);
			let t25 = splat(268435456u32);
			let t26: R<1> = R([vorrq_u32(t25[0], x37[0])]);
			let t27 = splat64(x34 as usize as u64);
			let t28 = splat(3u32);
			let t29 = i5eb6b67aede8ef98(l, lid0, live, t27, t1, t28);
			let t30 = words1(t29);
			stj_u32(live, t26, |j| (x34 as *mut u8).add(t30[j] as usize * 1));
		}
	}
}

/// `wave_head_size_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95de58e1c471ffd8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `phase_kill`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95e3c2e77ad49c1a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) {
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t3, 64);
	let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = t2 + cat_w(t7, Z1);
	x3 = lda_u32(t8, live);
	let t9 = iota(x0i);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x0b.wrapping_add(200u64 as usize) as *const u8, t10, 208);
	x4 = ic2397cabf65e8f3f(l, lid0, live, x0b, x0i, t11, x3);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x1b as *const u8, t12, 64);
	let t14 = ix_on(live, t0);
	let t15 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t14, 64);
	let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t17: R<1> = R([vaddq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([t17[0]]);
	let t19 = t13 + cat_w(t18, Z1);
	let t20 = lda_u32(t19, live);
	let t21 = splat(1u32);
	x5 = R([vcneq_u32(t20[0], t21[0])]);
	let t22 = splat(4294967295u32);
	let t23: R<1> = R([vceqq_u32(x4[0], t22[0])]);
	let t24: R<1> = R([vandq_u32(x5[0], t23[0])]);
	let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
	if any(&t25) {
		i0428a7fce19e4568(l, lid0, t25, x1b, x1i, 2u32);
	}
	let t26: R<1> = R([vmvnq_u32(x5[0])]);
	let t27: R<1> = R([vcneq_u32(x4[0], t22[0])]);
	let t28: R<1> = R([vandq_u32(t26[0], t27[0])]);
	let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
	if any(&t29) {
		i0428a7fce19e4568(l, lid0, t29, x1b, x1i, 3u32);
	}
	let t30: R<1> = R([vmvnq_u32(x5[0])]);
	let t31 = ix_on(live, t9);
	let t32 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t31, 208);
	let t33 = ne64(t32, splat64(0u64));
	let t34: R<1> = R([vandq_u32(t30[0], t33[0])]);
	let t35 = ix_on(live, t9);
	let t36 = ld_u64(x0b.wrapping_add(184u64 as usize) as *const u8, t35, 208);
	let t37 = t36 + splat64(8u64);
	let t38 = lda_u32(t37, live);
	let t39 = Z1;
	let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(t34[0], t40[0])]);
	let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
	let mut t43: R<1> = t41;
	if any(&t42) {
		let t44 = i225f1e856c2833e7(l, lid0, t42, x0b, x0i, x1b, x1i, x2);
		let t45: R<1> = R([vmvnq_u32(t44[0])]);
		t43 = R([vbslq_u32(t42[0], t45[0], t43[0])]);
	}
	let t46: R<1> = R([vandq_u32(live[0], t43[0])]);
	if any(&t46) {
		i0428a7fce19e4568(l, lid0, t46, x1b, x1i, 4u32);
	}
	let mut t47 = Z1;
	let t48: R<1> = R([vandq_u32(live[0], x5[0])]);
	let t49: R<1> = R([vbicq_u32(live[0], x5[0])]);
	{
		t47 = R([vbslq_u32(t48[0], x4[0], t47[0])]);
	}
	{
		t47 = R([vbslq_u32(t49[0], t22[0], t47[0])]);
	}
	let t50 = ix_on(live, t0);
	let t51 = ld_u64(x1b as *const u8, t50, 64);
	let t52 = ix_on(live, t0);
	let t53 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t52, 64);
	let t54: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t51 + cat_w(t56, Z1);
	sta_u32(t57, live, t47);
}

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95efd111a754557e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x1b.wrapping_add(20u64 as usize) as *const u8, t1, 24);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		res = x2;
		return res;
	}
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t5, 24);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t7, 24);
	let t9: R<1> = R([vsubq_u32(t6[0], t8[0])]);
	let t10: R<1> = R([vcltq_u32(x2[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		let t12 = ix_on(t11, t0);
		let t13 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14: R<1> = R([vaddq_u32(t13[0], x2[0])]);
		res = R([vbslq_u32(t11[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t15 = ix_on(live, t0);
		let t16 = ld_u32(x1b.wrapping_add(12u64 as usize) as *const u8, t15, 24);
		let t17 = ix_on(live, t0);
		let t18 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t17, 24);
		let t19: R<1> = R([vsubq_u32(t16[0], t18[0])]);
		x2 = R([vsubq_u32(x2[0], t19[0])]);
		let t20 = ix_on(live, t0);
		x3 = ld_u32(x1b.wrapping_add(4u64 as usize) as *const u8, t20, 24);
		let mut t21 = live;
		loop {
			let t22 = ix_on(t21, t0);
			let t23 = ld_u32(x1b as *const u8, t22, 24);
			let t24: R<1> = R([vcneq_u32(x3[0], t23[0])]);
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vcneq_u32(x3[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			t21 = R([vandq_u32(t21[0], t27[0])]);
			if !any(&t21) { break; }
			let t28 = i964b9c0816f26332(l, lid0, t21, x0, x3);
			let t29: R<1>;
			let t30 = bits(&t21);
			if t30.count_ones() <= 2 {
				let mut t31 = [0u32; 16];
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33: *const u8 = ((t28.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t34 = i699709ce2f8a9546(l, lid0, splat(u32::MAX), t33);
					t31[j] = t34;
				}
				t29 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t29 = iaa12a17f2374d4ed(l, lid0, t21, t28.as_ptr() as *const u8, 0u32);
			}
			x5 = t29;
			let t35: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t36: R<1> = R([vandq_u32(t21[0], t35[0])]);
			if any(&t36) {
				x6 = ida9ad150f720ec3c(l, lid0, t36, x0, t28.as_ptr() as *const u8, 0u32, x2);
				let t37 = ix_on(t36, t0);
				let t38 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t37, 24);
				let t39: R<1> = R([vcltq_u32(x6[0], t38[0])]);
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t36[0], t39[0])]);
				let t42: R<1> = R([vbicq_u32(t36[0], t39[0])]);
				{
					t40 = R([vbslq_u32(t41[0], x6[0], t40[0])]);
				}
				{
					t40 = R([vbslq_u32(t42[0], t25[0], t40[0])]);
				}
				res = R([vbslq_u32(t36[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t36[0])]);
			}
			let t43: R<1> = R([vandq_u32(t21[0], live[0])]);
			if any(&t43) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				let t44 = iota(0u32);
				let t45 = ix_on(t43, t44);
				x3 = ld_u32((t28.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t45, 80);
			}
			let t46: R<1> = R([vandq_u32(t21[0], live[0])]);
			t21 = R([vandq_u32(t21[0], live[0])]);
		}
		if any(&live) {
			let t47 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `clif_f16_end`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i961df2a4ad0b8e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i17e60bd85e07a556(l, lid0, live, x0, x1, x2, x3);
	let t0 = ieaa23d27a3b30db4(l, lid0, live, x0, x1, x2, x3);
	let t1 = ::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t0), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(x4)).0;
	res = ::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 16>(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(t1), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>((x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned())).0;
	return res;
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i964b9c0816f26332(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2 = Z2;
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = ida4573057e0cc25a(l, lid0, live, x0, x1);
	let t0 = addrs_w(x2, live);
	let t1 = i9b06c6fc5c7d5fe9(l, lid0, live, x0);
	let t2 = splat64(t1 as usize as u64);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u64(live, t2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t4[j] as usize * 80));
	let t5 = i4b7806d9e7fd4f05(l, lid0, live, x2);
	let t6: R<1> = R([vandq_u32(t5[0], live[0])]);
	if any(&t6) {
		let t7 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t8 = words1(t3);
		stj_u8(live, t7, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t8[j] as usize * 80));
		let t9 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t9[j] as usize * 80));
		let t10 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = words1(t3);
		stj_u64(live, x2, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t11[j] as usize * 80));
		let t12 = i096028717b329210(l, lid0, live, x2);
		let t13 = words1(t3);
		stj_u32(live, t12, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t13[j] as usize * 80));
		let t14 = ix_on(live, t3);
		let t15 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t14, 80);
		let t16 = ibce44b22d2faa0a5(l, lid0, live, x0, t15);
		let t17 = words1(t3);
		stj_u32(live, t16, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t17[j] as usize * 80));
		let t18 = ix_on(live, t3);
		let t19 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t18, 80);
		let t20 = ifffd04008e69d207(l, lid0, live, x2);
		let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
		let t22 = words1(t3);
		stj_u32(live, t21, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t22[j] as usize * 80));
		let t23 = x2 + splat64(344u64);
		let t24: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t25 = ldj_u32(|j| (t24[j] as *const u8) as *const u8);
		let t26 = words1(t3);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = x2 + splat64(348u64);
		let t28: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(348u64 as u64 as usize));
		let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
		let t30 = words1(t3);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = x2 + splat64(344u64);
		let t32: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
		let t33 = t31 + splat64(48u64);
		let t34: [usize; 16] = core::array::from_fn(|j| t32[j].wrapping_add(48u64 as u64 as usize));
		let t35 = words1(t3);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t35[j] as usize * 80));
		let t36 = splat64(0u64);
		let t37 = words1(t3);
		stj_u64(live, t36, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t37[j] as usize * 80));
		let t38 = Z1;
		let t39 = words1(t3);
		stj_u32(live, t38, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t39[j] as usize * 80));
		for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t40 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t41 = words1(t3);
	stj_u8(live, t40, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t41[j] as usize * 80));
	let t42 = x2 + splat64(336u64);
	let t43: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(336u64 as u64 as usize));
	let t44 = ldj_u64(|j| (t43[j] as *const u8) as *const u8);
	let t45 = x2 + t44;
	let t46 = words1(t3);
	stj_u64(live, t45, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t46[j] as usize * 80));
	let t47 = x2 + splat64(344u64);
	let t48: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(344u64 as u64 as usize));
	let t49 = ldj_u64(|j| (t48[j] as *const u8) as *const u8);
	let t50 = x2 + t49;
	let t51 = words1(t3);
	stj_u64(live, t50, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t51[j] as usize * 80));
	let t52 = x2 + splat64(352u64);
	let t53: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(352u64 as u64 as usize));
	let t54 = ldj_u64(|j| (t53[j] as *const u8) as *const u8);
	let t55 = x2 + t54;
	let t56 = words1(t3);
	stj_u64(live, t55, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t56[j] as usize * 80));
	let t57 = ix_on(live, t3);
	let t58 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t57, 80);
	let t59 = i802454d4e888592b(l, lid0, live, t58);
	let t60 = words1(t3);
	stj_u32(live, t59, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t60[j] as usize * 80));
	let t61 = x2 + splat64(444u64);
	let t62: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(444u64 as u64 as usize));
	let t63 = ldj_u32(|j| (t62[j] as *const u8) as *const u8);
	let t64 = words1(t3);
	stj_u32(live, t63, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t64[j] as usize * 80));
	let t65 = ix_on(live, t3);
	let t66 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t65, 80);
	let t67 = Z1;
	let t68: R<1> = R([vcneq_u32(t66[0], t67[0])]);
	let t69 = x2 + splat64(392u64);
	let t70: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
	let t71 = ldj_u64(|j| (t70[j] as *const u8) as *const u8);
	let t72 = ne64(t71, splat64(0u64));
	let t73: R<1> = R([vandq_u32(t68[0], t72[0])]);
	let mut t74 = Z2;
	let t75: R<1> = R([vandq_u32(live[0], t73[0])]);
	let t76: R<1> = R([vbicq_u32(live[0], t73[0])]);
	{
		let t77 = x2 + splat64(392u64);
		let t78: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(392u64 as u64 as usize));
		let t79 = ldj_u64(|j| (t78[j] as *const u8) as *const u8);
		let t80 = x2 + t79;
		t74 = R(core::array::from_fn(|r| vbslq_u32(t75[0], t80[r], t74[r])));
	}
	{
		let t81 = splat64(0u64);
		t74 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t81[r], t74[r])));
	}
	let t82 = words1(t3);
	stj_u64(live, t74, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t82[j] as usize * 80));
	let t83 = i46117121ce0466c8(l, lid0, live, x2);
	let t84 = words1(t3);
	stj_u32(live, t83, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t84[j] as usize * 80));
	let t85 = ix_on(live, t3);
	let t86 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t85, 80);
	let t87 = t86 + splat64(4u64);
	let t88 = lda_u32(t87, live);
	let t89 = splat(64u32);
	let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
	let t91: R<1> = R([vcneq_u32(t90[0], t67[0])]);
	let mut t92 = Z1;
	let t93: R<1> = R([vandq_u32(live[0], t91[0])]);
	let t94: R<1> = R([vbicq_u32(live[0], t91[0])]);
	if any(&t93) {
		let t95 = ix_on(t93, t3);
		let t96 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t95, 80);
		let t97 = t96 + splat64(208u64);
		let t98 = lda_u32(t97, t93);
		t92 = R([vbslq_u32(t93[0], t98[0], t92[0])]);
	}
	{
		let t99 = splat(4294967295u32);
		t92 = R([vbslq_u32(t94[0], t99[0], t92[0])]);
	}
	let t100 = words1(t3);
	stj_u32(live, t92, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t100[j] as usize * 80));
	let t101 = x2 + splat64(432u64);
	let t102: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t103 = ldj_u32(|j| (t102[j] as *const u8) as *const u8);
	let t104 = words1(t3);
	stj_u32(live, t103, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t104[j] as usize * 80));
	let t105 = x2 + splat64(436u64);
	let t106: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(436u64 as u64 as usize));
	let t107 = ldj_u32(|j| (t106[j] as *const u8) as *const u8);
	let t108 = words1(t3);
	stj_u32(live, t107, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t108[j] as usize * 80));
	let t109 = x2 + splat64(432u64);
	let t110: [usize; 16] = core::array::from_fn(|j| t0[j].wrapping_add(432u64 as u64 as usize));
	let t111 = t109 + splat64(48u64);
	let t112: [usize; 16] = core::array::from_fn(|j| t110[j].wrapping_add(48u64 as u64 as usize));
	let t113 = words1(t3);
	stj_u64(live, t111, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t113[j] as usize * 80));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `consolidate_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96c66d819bbf179f(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let [mut x34_16, mut x34_20] = [Z1; 2];
	let mut x34_0 = Z2;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(16u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = i7fb54eae4240f8ad(l, lid0, live, t0.as_ptr(), arg1, arg2, 1i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = i9f1df5d194b99a0f(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x34_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x34_0, live);
		let t20 = ix_on(live, t14);
		x34_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x34_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t22 = ix_on(live, t14);
		let t23 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t22, 208);
		i40f3bda52fcb50d0(l, lid0, live, t12.as_ptr() as *const u8, 0u32, x34_0, 12u32, x34_0, x34_16, x34_20, t23, x32);
	}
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

/// `src_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97a11bd172af529e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 16] {
	let mut x4 = [[0u8; 80]; 16];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(192u64 as usize) as *const u8, t1, 472);
	let t3 = i660dda3e40a87544(l, lid0, live, x0b, x0i, t2);
	let t4 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(if true { u32::MAX } else { 0 });
		t5 = R([vandq_u32(t5[0], t6[0])]);
		if !any(&t5) { break; }
		let t7 = iota(0u32);
		let t8 = ix_on(t5, t7);
		let t9 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t8, 80);
		let t10 = ix_on(t5, t7);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
		x6 = R([vsubq_u32(t9[0], t11[0])]);
		let t12: R<1>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let mut t14 = [0u32; 16];
			let mut t15 = t13;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t17 = i5778e131cb2a4e89(l, lid0, splat(u32::MAX), t16);
				t14[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 16], R<1>>(t14);
		} else {
			t12 = i5e5a5c9e6162db6c(l, lid0, t5, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t12;
		let t18: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t19: R<1> = R([vcltq_u32(x1[0], t18[0])]);
		let t20 = ix_on(t5, t0);
		let t21 = ld_u32(x0b.wrapping_add(196u64 as usize) as *const u8, t20, 472);
		let t22 = splat(x5.wrapping_add(1u32));
		let t23: R<1> = R([vceqq_u32(t22[0], t21[0])]);
		let t24: R<1> = R([vorrq_u32(t19[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(t5[0], t24[0])]);
		if any(&t25) {
			let t26: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t25[0], t26[0], (*x3)[0])]);
			let mut t27 = Z1;
			let t28: R<1> = R([vandq_u32(t25[0], (*x3)[0])]);
			let t29: R<1> = R([vbicq_u32(t25[0], (*x3)[0])]);
			if any(&t28) {
				let t30 = ix_on(t28, t7);
				let t31 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 80);
				let t32 = ix_on(t28, t7);
				let t33 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t32, 80);
				let t34: R<1>;
				let t35 = bits(&t28);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<2>, [u32; 32]>(t33);
					let mut t37 = [0u32; 16];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t36[16 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8);
						t37[j] = t39;
					}
					t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t34 = i802454d4e888592b(l, lid0, t28, t33);
				}
				let t40: R<1> = R([vaddq_u32(t34[0], x1[0])]);
				let t41: R<1> = R([vsubq_u32(t40[0], x6[0])]);
				let t42: R<2>;
				let t43 = bits(&t28);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<2>, [u32; 32]>(t31);
					let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t41);
					let mut t46 = [0u32; 32];
					let mut t47 = t43;
					while t47 != 0 {
						let j = t47.trailing_zeros() as usize;
						t47 &= t47 - 1;
						let t48 = ic3f61f5b54169e1f(l, lid0, splat(u32::MAX), ((t44[16 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 1u32);
						let t49: u64 = t48 as u64;
						t46[j] = t49 as u32;
						t46[16 + j] = (t49 >> 32) as u32;
					}
					t42 = core::mem::transmute::<[u32; 32], R<2>>(t46);
				} else {
					let t50 = splat(1u32);
					t42 = i2d573bf9f58babea(l, lid0, t28, t31, t41, t50);
				}
				let t51: R<1> = R([t42[0]]);
				t27 = R([vbslq_u32(t28[0], t51[0], t27[0])]);
			}
			if any(&t29) {
				let t52 = ix_on(t29, t7);
				let t53 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t52, 80);
				let t54: R<1> = R([vaddq_u32(t53[0], x1[0])]);
				t27 = R([vbslq_u32(t29[0], t54[0], t27[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t25[0], t27[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t55 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			for j in 0..16 { if t55[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		let t56: R<1> = R([vandq_u32(t5[0], live[0])]);
		if any(&t56) {
			let t57: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t57[0])]);
			let t58 = ix_on(t56, t7);
			let t59 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t58, 80);
			let t60 = i660dda3e40a87544(l, lid0, t56, x0b, x0i, t59);
			let t61 = core::mem::transmute::<R<1>, [u32; 16]>(t56);
			for j in 0..16 { if t61[j] != 0 { core::ptr::copy(((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t62: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t63 = x5;
		x5 = x5.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	res
}

/// `delta_net_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97e543a3a9d6b04a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4: R<1> = R([vcltq_u32(t3[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t4[0])]);
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = ifaa962c16f6ebaad(l, lid0, t0, x1b, x1i, x2, t5);
		let t7 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t0)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x3)), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(t6)))));
		x3 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t7[r], x3[r])));
		let t8: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t9 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x3 = core::mem::transmute::<[[u32; 16]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_reads::lanes::clif_rel_key_mix(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(live)), ::rerail_ukl_lanes::V::<usize, ::rerail_ukl_lanes::U, 16>((0u64 as u64 as usize as *const u8) as usize), ::rerail_ukl_lanes::V::<u32, ::rerail_ukl_lanes::U, 16>(0u32), ::rerail_ukl_lanes::of64::<u64, 16>(core::mem::transmute::<R<2>, [[u32; 16]; 2]>(x3)), ::rerail_ukl_lanes::V::<u64, ::rerail_ukl_lanes::U, 16>(24301u64))));
	x5 = i7c3f3de696de4968(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t10: R<1> = R([x3[0]]);
	let t11 = splat(x6);
	x7 = R([vandq_u32(t10[0], t11[0])]);
	let mut t12 = live;
	loop {
		let t13 = splat(if true { u32::MAX } else { 0 });
		t12 = R([vandq_u32(t12[0], t13[0])]);
		if !any(&t12) { break; }
		x8 = core::mem::transmute::<[u32; 16], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_atomic_load(::rerail_ukl_lanes::of_mask::<16>(core::mem::transmute::<R<1>, [u32; 16]>(t12)), ::rerail_ukl_lanes::addr::<::rerail_ukl_lanes::L, 4, false, 16>(x5 as usize, ::rerail_ukl_lanes::of32::<u32, 16>(core::mem::transmute::<R<1>, [u32; 16]>(x7))))));
		let t14 = Z1;
		let t15: R<1> = R([vceqq_u32(x8[0], t14[0])]);
		let t16: R<1> = R([vandq_u32(t12[0], t15[0])]);
		{
			let t17 = splat(0i32 as u32);
			res = R([vbslq_u32(t16[0], t17[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t18: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t18) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t19 = t18;
			loop {
				let t20 = ix_on(t19, x1i);
				let t21 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t20, 80);
				let t22 = splat(x10);
				let t23: R<1> = R([vcltq_u32(t22[0], t21[0])]);
				let t24: R<1> = R([vandq_u32(t23[0], x9[0])]);
				t19 = R([vandq_u32(t19[0], t24[0])]);
				if !any(&t19) { break; }
				let t25 = splat(1u32);
				let t26: R<1> = R([vsubq_u32(x8[0], t25[0])]);
				let t27: R<2>;
				let t28 = bits(&t19);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 16]>(t26);
					let mut t30 = [0u32; 32];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), a0, t29[j], x10);
						let t33: u64 = t32 as u64;
						t30[j] = t33 as u32;
						t30[16 + j] = (t33 >> 32) as u32;
					}
					t27 = core::mem::transmute::<[u32; 32], R<2>>(t30);
				} else {
					let t34 = splat64(a0 as usize as u64);
					let t35 = splat(x10);
					t27 = ida10d64194e4ab8c(l, lid0, t19, t34, t26, t35);
				}
				let t36 = splat(x10);
				let t37 = ifaa962c16f6ebaad(l, lid0, t19, x1b, x1i, x2, t36);
				let t38 = eq64(t27, t37);
				x9 = R([vbslq_u32(t19[0], t38[0], x9[0])]);
				let t39: R<1> = R([vandq_u32(t19[0], live[0])]);
				let t40 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t41: R<1> = R([vandq_u32(t18[0], x9[0])]);
			if any(&t41) {
				let t42: R<1>;
				let t43 = bits(&t41);
				if t43.count_ones() <= 2 {
					let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
					let mut t45 = [0u32; 16];
					let mut t46 = t43;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i735785c79ab25397(l, lid0, splat(u32::MAX), a0, t44[j]);
						t45[j] = vgetq_lane_u32::<0>(t47[0]);
					}
					t42 = core::mem::transmute::<[u32; 16], R<1>>(t45);
				} else {
					let t48 = splat64(a0 as usize as u64);
					t42 = i003b33ff69a946c1(l, lid0, t41, t48, x7);
				}
				res = R([vbslq_u32(t41[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t49: R<1> = R([vandq_u32(t12[0], live[0])]);
		let t50 = splat(1u32);
		let t51: R<1> = R([vaddq_u32(x7[0], t50[0])]);
		let t52 = splat(x6);
		x7 = R([vandq_u32(t51[0], t52[0])]);
		t12 = R([vandq_u32(t12[0], live[0])]);
	}
	res
}

/// `probe_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98612c1abeff0a00(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: R<2>) -> [[u8; 352]; 16] {
	let mut x4 = [[0u8; 352]; 16];
	let mut live = k;
	let mut res: [[u8; 352]; 16] = [[0u8; 352]; 16];
	if !any(&live) { return res; }
	let t0 = iebda15ba8f43e507(l, lid0, live, x0, x1);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words1(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(300u64 as usize) as *mut u8).add(t4[j] as usize * 352));
	let t5 = splat64(x2 as u64);
	let t6 = words1(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(280u64 as usize) as *mut u8).add(t6[j] as usize * 352));
	let t7 = words1(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(264u64 as usize) as *mut u8).add(t7[j] as usize * 352));
	for j in 0..16 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *const [u8; 352]).read_unaligned(); } }
	return res;
}

/// `bloom_x`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9868e50c257ca2a9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 16u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = x2;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `wv_put`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98747490a51aa722(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = i50f14941f585e4f8(l, lid0, live, x0);
	x8 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = ida1ddee9d697f8f3(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `stat_items`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98854e79d964f87d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
    let a0: u32 = (x0.wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(24usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a3: u32 = (x0.wrapping_add(24usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a4: u32 = (x0.wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
    let a5: u32 = (x0.wrapping_add(24usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_mul(a1).wrapping_add(a2.wrapping_mul(a3)).wrapping_add(a4.wrapping_mul(a5));
	return res;
}

/// `delta_refer`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c0c782d35841cc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, arg2_x1: *const u8, x2: u32) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	(x0.wrapping_add(64usize) as *mut u32).write_unaligned(809911634u32);
	x3 = 0u32;
	x4 = 0u32;
	't0: loop {
		if !(x4 < x2) { break; }
		't1: {
			let mut t2: bool = (arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 4294967295u32;
			if !t2 {
				t2 = x3 >= 30u32;
			}
			if t2 {
				break 't1;
			}
			(x0.wrapping_add((72u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			(x0.wrapping_add((76u32.wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut u32).write_unaligned((arg2_x1.wrapping_add((2u32.wrapping_mul(x4).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t3 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t4 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	(x0.wrapping_add(68usize) as *mut u32).write_unaligned(x3);
}

