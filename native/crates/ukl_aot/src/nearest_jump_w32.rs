//! `nearest_jump` at 32 lanes (8 NEON registers), written by rerail-ukl-vec's Rust of its SSA (`rsa.rs`): do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-ukl-vec _kernels_rust_is` writes it again.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w32::*;

/// Each lane's 64-bit value of its halves' registers, and back.
#[inline(always)]
unsafe fn l64(a: R<16>) -> [u64; 32] {
	let x = words16(a);
	core::array::from_fn(|j| x[j] as u64 | (x[j + 32] as u64) << 32)
}
#[inline(always)]
unsafe fn r64(a: [u64; 32]) -> R<16> {
	regs16(core::array::from_fn(|j| if j < 32 { a[j] as u32 } else { (a[j - 32] >> 32) as u32 }))
}
/// The first lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn first(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { b.trailing_zeros() as usize }
}
/// The last lane mask `k` has on (none: 0).
#[inline(always)]
unsafe fn last(k: &R<8>) -> usize {
	let b = bits(k);
	if b == 0 { 0 } else { 31 - b.leading_zeros() as usize }
}
/// Where a lane that does not run reads: the uniform base `b`, or with no lane of `k` on, `NO_LANE`.
#[inline(always)]
unsafe fn base_on(k: &R<8>, b: u64) -> *const u8 {
	if any(k) { b as *const u8 } else { NO_LANE.as_ptr() }
}

/// What a function of the kernel reads of its launch: its group's, its chunk's first thread, its lanes' frame, the
/// group's threadgroup memory, the kernel's arguments.
#[derive(Clone, Copy)]
struct Cx<'a> {
	l: &'a Launch,
	lid0: u32,
	fp: *mut u8,
	tg: *mut u8,
	argv: *const *const u8,
}

/// `nearest_jump`'s chunk of some lanes.
unsafe fn b0_nearest_jump_p(cx: Cx, k: R<8>) {
	let mut v0: u64;
	let mut v1: R<8>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: R<8>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v52: R<16>;
	let mut v53: R<16>;
	let mut v54: R<16>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v57: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: R<8>;
	let mut v63: bool;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: R<8>;
	let mut v76: bool;
	let mut v79: R<8>;
	let mut v80: R<16>;
	let mut v81: R<16>;
	let mut v82: R<16>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v88: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: R<8>;
	let mut v68: bool;
	let mut v91: u64;
	let mut v92: R<8>;
	'b5: {
		v0 = 0u64;
		v1 = k;
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as u64);
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v7 = 4u64;
		v8 = 1u32;
		v9 = 2u32;
		v10 = 0u32;
		v11 = 2147483648u32;
		v12 = v4.wrapping_add(v7);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		v14 = (((v4 as u64)) as *const u32).read_unaligned();
		v15 = (v5 != 0);
		if v15 {
			v17 = (if (v10 as usize) < 3 { cx.l.group[(v10 as usize)] } else { 0 }) as u32;
			v18 = (v6 as u64);
			v19 = v18.wrapping_mul(v7);
			v20 = v5.wrapping_add(v19);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (v17 >= v21);
			if v22 {
				return;
			} else {
				v26 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
				v27 = v6.wrapping_add(v8);
				v28 = (v27 as u64);
				v29 = v28.wrapping_mul(v7);
				v30 = v5.wrapping_add(v29);
				v31 = (((v30 as u64)) as *const u32).read_unaligned();
				v32 = (v26 >= v31);
				if v32 {
					return;
				} else {
					v35 = (if (v9 as usize) < 3 { cx.l.group[(v9 as usize)] } else { 0 }) as u32;
					v36 = v6.wrapping_add(v9);
					v37 = (v36 as u64);
					v38 = v37.wrapping_mul(v7);
					v39 = v5.wrapping_add(v38);
					v40 = (((v39 as u64)) as *const u32).read_unaligned();
					v41 = (v35 >= v40);
					if v41 {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v45, splat(v13 as u32));
	v47 = v46;
	v48 = and_r(v1, v47);
	v49 = bic_r(v1, v48);
	v50 = any(&v49);
	if v50 {
		v52 = cat_w(v45, R([vdupq_n_u32(0); 8]));
		v53 = mul64(v52, splat64(v7 as u64));
		v54 = add64(splat64(v2 as u64), v53);
		v55 = { let a = { let i = words8(v45); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v49); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
		v56 = bsl_r(v49, { let w0 = words8(v45); let w1 = words8(splat(v14 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 8]));
		v57 = mul_r(v56, splat(v14 as u32));
		(v60, v61, v62) = (v49, v55, splat(v10 as u32));
		'l12: loop {
			'b17: {
				v63 = any(&v60);
				if v63 {
					v70 = and_r(v61, splat(v11 as u32));
					v71 = ceq_r(v70, splat(v10 as u32));
					v72 = clt_r(v62, splat(v14 as u32));
					v73 = and_r(v71, v72);
					v74 = v73;
					v75 = and_r(v60, v74);
					v76 = any(&v75);
					if v76 {
						v79 = add_r(v57, v61);
						v80 = cat_w(v79, R([vdupq_n_u32(0); 8]));
						v81 = mul64(v80, splat64(v7 as u64));
						v82 = add64(splat64(v2 as u64), v81);
						v83 = { let a = { let i = words8(v79); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v75); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
						v84 = bsl_r(v75, v83, v61);
						v85 = add_r(v62, splat(v8 as u32));
						v86 = bsl_r(v75, v85, v62);
						{ let a = { let i = words8(v45); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v84); let ys = [0; 32]; let b = bits(&v75); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
						v88 = bic_r(v75, v48);
						(v60, v61, v62) = (v88, v84, v86);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v65 = cgt_r(v62, splat(v10 as u32));
			v66 = v65;
			v67 = and_r(v49, v66);
			v68 = any(&v67);
			if v68 {
				v91 = v3.wrapping_add(v0);
				{ let b = bits(&v67); let xs = words8(v62); let mut t = 0u32; for j in 0..32 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v91 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// `nearest_jump`'s chunk of every lane.
unsafe fn b0_nearest_jump_f(cx: Cx) {
	let mut v0: u64;
	let mut v1: R<8>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v45: R<8>;
	let mut v46: R<8>;
	let mut v47: R<8>;
	let mut v48: R<8>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v51: R<16>;
	let mut v52: R<16>;
	let mut v53: R<16>;
	let mut v54: R<8>;
	let mut v55: R<8>;
	let mut v56: R<8>;
	let mut v59: R<8>;
	let mut v60: R<8>;
	let mut v61: R<8>;
	let mut v62: bool;
	let mut v69: R<8>;
	let mut v70: R<8>;
	let mut v71: R<8>;
	let mut v72: R<8>;
	let mut v73: R<8>;
	let mut v74: R<8>;
	let mut v75: bool;
	let mut v78: R<8>;
	let mut v79: R<16>;
	let mut v80: R<16>;
	let mut v81: R<16>;
	let mut v82: R<8>;
	let mut v83: R<8>;
	let mut v84: R<8>;
	let mut v85: R<8>;
	let mut v86: R<8>;
	let mut v87: R<8>;
	let mut v64: R<8>;
	let mut v65: R<8>;
	let mut v66: R<8>;
	let mut v67: bool;
	let mut v90: u64;
	let mut v91: R<8>;
	'b5: {
		v0 = 0u64;
		v1 = R([vdupq_n_u32(u32::MAX); 8]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as u64);
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v7 = 4u64;
		v8 = 1u32;
		v9 = 2u32;
		v10 = 0u32;
		v11 = 2147483648u32;
		v12 = v4.wrapping_add(v7);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		v14 = (((v4 as u64)) as *const u32).read_unaligned();
		v15 = (v5 != 0);
		if v15 {
			v17 = (if (v10 as usize) < 3 { cx.l.group[(v10 as usize)] } else { 0 }) as u32;
			v18 = (v6 as u64);
			v19 = v18.wrapping_mul(v7);
			v20 = v5.wrapping_add(v19);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (v17 >= v21);
			if v22 {
				return;
			} else {
				v26 = (if (v8 as usize) < 3 { cx.l.group[(v8 as usize)] } else { 0 }) as u32;
				v27 = v6.wrapping_add(v8);
				v28 = (v27 as u64);
				v29 = v28.wrapping_mul(v7);
				v30 = v5.wrapping_add(v29);
				v31 = (((v30 as u64)) as *const u32).read_unaligned();
				v32 = (v26 >= v31);
				if v32 {
					return;
				} else {
					v35 = (if (v9 as usize) < 3 { cx.l.group[(v9 as usize)] } else { 0 }) as u32;
					v36 = v6.wrapping_add(v9);
					v37 = (v36 as u64);
					v38 = v37.wrapping_mul(v7);
					v39 = v5.wrapping_add(v38);
					v40 = (((v39 as u64)) as *const u32).read_unaligned();
					v41 = (v35 >= v40);
					if v41 {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v45, splat(v13 as u32));
	v47 = v46;
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v51 = cat_w(v45, R([vdupq_n_u32(0); 8]));
		v52 = mul64(v51, splat64(v7 as u64));
		v53 = add64(splat64(v2 as u64), v52);
		v54 = { let a = { let i = words8(v45); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v48); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
		v55 = bsl_r(v48, { let w0 = words8(v45); let w1 = words8(splat(v14 as u32)); regs8(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 8]));
		v56 = mul_r(v55, splat(v14 as u32));
		(v59, v60, v61) = (v48, v54, splat(v10 as u32));
		'l12: loop {
			'b17: {
				v62 = any(&v59);
				if v62 {
					v69 = and_r(v60, splat(v11 as u32));
					v70 = ceq_r(v69, splat(v10 as u32));
					v71 = clt_r(v61, splat(v14 as u32));
					v72 = and_r(v70, v71);
					v73 = v72;
					v74 = and_r(v59, v73);
					v75 = any(&v74);
					if v75 {
						v78 = add_r(v56, v60);
						v79 = cat_w(v78, R([vdupq_n_u32(0); 8]));
						v80 = mul64(v79, splat64(v7 as u64));
						v81 = add64(splat64(v2 as u64), v80);
						v82 = { let a = { let i = words8(v78); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = [0; 32]; let ys = [0; 32]; let b = bits(&v74); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs8(o) };
						v83 = bsl_r(v74, v82, v60);
						v84 = add_r(v61, splat(v8 as u32));
						v85 = bsl_r(v74, v84, v61);
						{ let a = { let i = words8(v45); core::array::from_fn::<u64, 32, _>(|j| 0u64.wrapping_add((v2 as u64)).wrapping_add(i[j] as u64 * 4)) }; let xs = words8(v83); let ys = [0; 32]; let b = bits(&v74); let mut o = [0; 32]; for j in 0..32 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs8(o) };
						v87 = bic_r(v74, v47);
						(v59, v60, v61) = (v87, v83, v85);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			v64 = cgt_r(v61, splat(v10 as u32));
			v65 = v64;
			v66 = and_r(v48, v65);
			v67 = any(&v66);
			if v67 {
				v90 = v3.wrapping_add(v0);
				{ let b = bits(&v66); let xs = words8(v61); let mut t = 0u32; for j in 0..32 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v90 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
				return;
			} else {
				return;
			}
		}
	} else {
		return;
	}
}

/// The group `l.group`'s threads, 32 at a time: `argv[j]` the address of argument `j`'s bytes (a buffer's address,
/// a value's bytes).
///
/// # Safety
///
/// `argv` holds the kernel's arguments, its buffers as large as it reads and writes; `l` is a 1-D group's launch.
pub unsafe fn nearest_jump_w32(argv: *const *const u8, l: &Launch) {
	let n = l.block[0] * l.block[1] * l.block[2];
	assert!(l.block[1] == 1 && l.block[2] == 1, "a 1-D group");
	let mut tgm = core::mem::MaybeUninit::<[u64; 1]>::uninit();
	let tg = tgm.as_mut_ptr() as *mut u8;
	thread_local! {
		static SCRATCH: core::cell::RefCell<Vec<u8>> = const { core::cell::RefCell::new(Vec::new()) };
	}
	let need = n.div_ceil(32) as usize * 0 + 5632;
	let frames: *mut u8 = SCRATCH.with(|s| {
		let mut s = s.borrow_mut();
		s.reserve(need);
		s.as_mut_ptr()
	});
	for c in 0..n.div_ceil(32) as usize {
		let lid0 = (c * 32) as u32;
		let fp = frames;
		
		let cx = Cx { l, lid0, fp: frames.wrapping_add(c * 0), tg, argv };
		if lid0 + 32 <= n {
			b0_nearest_jump_f(cx);
		} else {
			b0_nearest_jump_p(cx, clt_r(iota(lid0), splat(n)));
		}
	}
}
