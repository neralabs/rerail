//! The CPU device's kernels run on the vector path (decision 0567), always: its SSA compiled by Cranelift (the JIT
//! decision 0753 measured, the default), with `RERAIL_CPU_EXEC=vec` by its interpreter (step 2), with
//! `RERAIL_CPU_EXEC=jit` its code tape compiled (step 3). The source is preprocessed as OpenCL C (`rerail_ukl_vec`),
//! lowered to its kernel tape, each kernel vectorized on its first launch (refused there if it breaks the barrier
//! rule) and each launch run at 32 lanes. A run never compiles C++: the host's compiler builds the kernels ahead of
//! time only (the AOT Rust, `rerail_ukl_rust`, runs in place of a kernel that has it). Its kernels' arguments are
//! their rows, as a compiled library's are (`rerail_device::rows`), read from the kernel tape's constants and types.

use crate::compute_kernel_cpu::{CpuComputeFunctionLibrary, CpuInterpreter};
use crate::device::{ComputeFunctionLibrary, Device};
use rerail_ukl_vec::lower::Program;
use rerail_ukl_vec::run::ArgRef;
use rerail_ukl_vec::ty::Ty;
use rerail_ukl_vec::vector::Kernel;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Whether `device`'s kernels run on the vector path: every CPU device's. A run starts no compiler: a spawn of one
/// that searched the path held the store's atoms lock past its release (decision 0765).
pub fn on(device: &Device) -> bool {
    matches!(device, Device::Cpu(_))
}

/// The CPU SIMD group width (`rerail_ukl_rust::cpu_group`: 16 on AVX-512, 8 on NEON/AVX2/WASM).
pub fn cpu_group() -> u32 {
    rerail_ukl_rust::cpu_group()
}

/// How the vector path runs kernel `kernel`'s code tape: `RERAIL_CPU_EXEC` (`vec`, `jit` or `ssa`), else its SSA
/// compiled. A debugging aid: the kernels `RERAIL_CPU_EXEC_VEC` names (by commas) are interpreted, the rest as above,
/// to find the kernel a compiled form gets wrong.
fn exec(kernel: &str) -> rerail_ukl_vec::run::Exec {
    if std::env::var("RERAIL_CPU_EXEC_VEC").is_ok_and(|v| v.split(',').any(|k| k == kernel)) {
        return rerail_ukl_vec::run::Exec::Interpret;
    }
    match std::env::var("RERAIL_CPU_EXEC").as_deref() {
        Ok("vec") => rerail_ukl_vec::run::Exec::Interpret,
        Ok("jit") => rerail_ukl_vec::run::Exec::Jit,
        Ok("ssa") | Err(_) => rerail_ukl_vec::run::Exec::Ssa,
        Ok(other) => panic!("RERAIL_CPU_EXEC={other}: vec, jit or ssa"),
    }
}

/// The program `text` at `path`, specialized by `defines`, as an interpreted library named `name`.
pub fn library(name: &str, path: &str, text: &str, defines: &[(&str, &str)]) -> Result<ComputeFunctionLibrary, String> {
    // A development hook: each library's text, its defines first, written to the directory `RERAIL_UKL_VEC_SOURCES`
    // names, for `rerail-ukl-vec`'s `the_written_sources_lower_and_vectorize` to lower and vectorize apart.
    if let Ok(dir) = std::env::var("RERAIL_UKL_VEC_SOURCES") {
        let defs: String = defines.iter().map(|(n, v)| format!("#define {n} {v}\n")).collect();
        let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{name}.uglykl")), format!("{defs}{text}"));
    }
    let mut p = rerail_ukl_vec::preprocess().file(path, text);
    if rerail_ukl_vec::has_cpu_matrix_unit() && !defines.iter().any(|(n, _)| *n == "UKL_CPU_MATRIX_UNIT") {
        p = p.define("UKL_CPU_MATRIX_UNIT", Some("1"));
    }
    for (n, v) in defines {
        p = p.define(n, Some(v));
    }
    let (program, text) = rerail_ukl_vec::program_and_text(&p, path).map_err(|e| format!("{name}: {e}"))?;
    let key = rerail_device::store::key(&[b"vec", rerail_ukl_vec::BUILD.as_bytes(), text.as_bytes()]);
    Ok(ComputeFunctionLibrary::Cpu(CpuComputeFunctionLibrary::interpreted(Arc::new(Interpreted { program, key, kernels: Mutex::default() }), name)))
}

/// Lowered SSA listing of every kernel in `text` for the CPU vector backend (R7 native unit inspection).
pub fn native_code(name: &str, path: &str, text: &str, defines: &[(&str, &str)]) -> Result<Option<String>, String> {
    let mut p = rerail_ukl_vec::preprocess().file(path, text);
    if rerail_ukl_vec::has_cpu_matrix_unit() && !defines.iter().any(|(n, _)| *n == "UKL_CPU_MATRIX_UNIT") {
        p = p.define("UKL_CPU_MATRIX_UNIT", Some("1"));
    }
    for (n, v) in defines {
        p = p.define(n, Some(v));
    }
    let (program, _) = rerail_ukl_vec::program_and_text(&p, path).map_err(|e| format!("{name}: {e}"))?;
    let mut out = String::new();
    for (id, f) in program.funcs.iter().enumerate() {
        if !f.kernel {
            continue;
        }
        let vk = rerail_ukl_vec::vector::vectorize(&program, id as u32).map_err(|e| format!("{name}: {}: {}", f.name, e.0))?;
        let ssa = rerail_ukl_vec::rsa::jit_ssa(&program, &vk, rerail_ukl_vec::exec::kept_inline()).map_err(|e| format!("{name}: {}: {}", f.name, e.0))?;
        out.push_str(&ssa.listing());
    }
    Ok(Some(out))
}

struct PreparedKernel {
    vk: Arc<Kernel>,
    /// For each bound argument (in kernel parameter order), whether it is `RWLOCAL`/`LOCAL` (`true`) or `Bytes` (`false`).
    is_local: Vec<bool>,
}

struct Interpreted {
    program: Program,
    /// The store's key of its source (`crate::store`): with a kernel's name, its code tape's.
    key: String,
    /// Each kernel's vector tape and parsed argument kinds, made on its first launch, or why it is refused.
    kernels: Mutex<HashMap<String, Result<Arc<PreparedKernel>, String>>>,
}

impl Interpreted {
    /// Kernel `k`'s code tape: the store's (`crate::store`, as every backend keeps its compiled form there), else
    /// vectorized, and kept there. A refusal is not kept: it is found again.
    fn vectorized(&self, name: &str, k: u32) -> Result<Arc<Kernel>, String> {
        let key = rerail_device::store::key(&[self.key.as_bytes(), name.as_bytes()]);
        if let Some(vk) = rerail_device::store::load("vec", &key, "tape").and_then(|b| Kernel::from_bytes(&b)).filter(|vk| vk.name == name) {
            return Ok(Arc::new(vk));
        }
        let vk = rerail_ukl_vec::vector::vectorize(&self.program, k).map_err(|e| e.0)?;
        rerail_device::store::save("vec", &key, "tape", &vk.to_bytes());
        Ok(Arc::new(vk))
    }
}

/// A type's size, alignment and code (`ukl_type_code`: `u`, `i`, `f`, `d`, `b`; another for a structure).
fn code(p: &Program, t: &Ty) -> [u64; 3] {
    let (size, align) = t.layout(&p.structs);
    let c = match t {
        Ty::Bool => b'b',
        Ty::Int { signed: true, .. } => b'i',
        Ty::Int { .. } => b'u',
        Ty::Float(32) => b'f',
        Ty::Float(_) => b'd',
        _ => b's',
    };
    [size, align, u64::from(c)]
}

/// Whether a row of `access` is an argument (`rows::arguments`): its buffers, its `ARGS`, literals and threadgroup
/// rows.
fn is_argument(access: &str) -> bool {
    matches!(access, "ROBUFFER" | "CONSTBUFFER" | "RWBUFFER" | "WOBUFFER" | "OUTBUF" | "ROOM" | "WORD" | "SCRATCH" | "ARGS" | "LITERAL" | "TUNEABLE" | "RWLOCAL" | "LOCAL")
}

impl Interpreted {
    fn params(&self, kernel: &str) -> Result<&str, String> {
        self.program.string(&format!("{kernel}__ukl_params")).ok_or_else(|| format!("{kernel}: no rows ({kernel}__ukl_params)"))
    }
}

impl CpuInterpreter for Interpreted {
    fn rows(&self, kernel: &str) -> Result<(String, Vec<u64>), String> {
        let text = self.params(kernel)?;
        let fields = rerail_device::rows::split_top(text);
        let mut rows = Vec::new();
        for row in fields.chunks(4) {
            let ty = row.get(1).copied().unwrap_or("");
            let t = self.program.named(ty).ok_or_else(|| format!("{kernel}: a row's type {ty} is no type of the program"))?;
            rows.extend(code(&self.program, &t));
        }
        Ok((text.to_string(), rows))
    }

    fn layout(&self, ty: &str) -> Result<(String, Vec<u64>), String> {
        let names = self.program.string(&format!("{ty}__ukl_fields")).ok_or_else(|| format!("{ty} is an ARGS row's type with no UKL_REFLECT_STRUCT"))?;
        let Some(Ty::Struct(k)) = self.program.named(ty) else { return Err(format!("{ty} is not a structure")) };
        let s = &self.program.structs[k as usize];
        let mut l = vec![s.size, s.align];
        for n in rerail_device::rows::split_top(names) {
            let f = s.fields.iter().find(|f| f.0 == n).ok_or_else(|| format!("{ty} has no field {n}"))?;
            let [size, _, c] = code(&self.program, &f.1);
            l.extend([f.2, size, c]);
        }
        Ok((names.to_string(), l))
    }

    fn launch(&self, kernel: &str, params: &[Vec<u64>], grid: [u32; 3], block: [u32; 3], shared: u64) -> Result<(), String> {
        let refs: Vec<&[u64]> = params.iter().map(Vec::as_slice).collect();
        self.launch_refs(kernel, &refs, grid, block, shared)
    }

    fn launch_refs(&self, kernel: &str, params: &[&[u64]], grid: [u32; 3], block: [u32; 3], shared: u64) -> Result<(), String> {
        let prepared = {
            let mut map = self.kernels.lock().map_err(|_| "a kernel's vectorizing panicked".to_string())?;
            if let Some(res) = map.get(kernel) {
                res.clone()?
            } else {
                let res = (|| -> Result<Arc<PreparedKernel>, String> {
                    let k = self.program.kernel(kernel).ok_or_else(|| format!("no kernel {kernel}"))?;
                    let rows = rerail_device::rows::split_top(self.params(kernel)?);
                    let is_local: Vec<bool> = rows
                        .chunks(4)
                        .filter(|row| is_argument(row[0]))
                        .map(|row| matches!(row[0], "RWLOCAL" | "LOCAL"))
                        .collect();
                    let vk = self.vectorized(kernel, k)?;
                    Ok(Arc::new(PreparedKernel { vk, is_local }))
                })();
                map.insert(kernel.to_string(), res.clone());
                res?
            }
        };
        const ZERO8: [u8; 8] = [0; 8];
        const ZERO4: [u8; 4] = [0; 4];
        const INLINE_ARGS: usize = 24;
        let mut stack_args = [ArgRef::Bytes(&[]); INLINE_ARGS];
        let mut heap_args = Vec::new();
        let total = prepared.is_local.len() + 2;
        let args: &[ArgRef<'_>] = if total <= INLINE_ARGS {
            for (at, &local) in prepared.is_local.iter().enumerate() {
                let words = params.get(at).ok_or_else(|| format!("{kernel}: argument {at} not given"))?;
                stack_args[at] = if local {
                    ArgRef::Local(words[0])
                } else {
                    // SAFETY: `words` is a valid slice of `u64` on little-endian CPUs, reinterpreted as its LE bytes.
                    let bytes = unsafe { std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), std::mem::size_of_val(*words)) };
                    ArgRef::Bytes(bytes)
                };
            }
            stack_args[prepared.is_local.len()] = ArgRef::Bytes(&ZERO8);
            stack_args[prepared.is_local.len() + 1] = ArgRef::Bytes(&ZERO4);
            &stack_args[..total]
        } else {
            heap_args.reserve(total);
            for (at, &local) in prepared.is_local.iter().enumerate() {
                let words = params.get(at).ok_or_else(|| format!("{kernel}: argument {at} not given"))?;
                heap_args.push(if local {
                    ArgRef::Local(words[0])
                } else {
                    let bytes = unsafe { std::slice::from_raw_parts(words.as_ptr().cast::<u8>(), std::mem::size_of_val(*words)) };
                    ArgRef::Bytes(bytes)
                });
            }
            heap_args.push(ArgRef::Bytes(&ZERO8));
            heap_args.push(ArgRef::Bytes(&ZERO4));
            &heap_args
        };
        let vk = &prepared.vk;
        // The groups that run together: the coroutines' count (`compute_kernel_cpu::resident_groups`).
        let resident = crate::compute_kernel_cpu::resident_groups(block.iter().map(|&b| b as usize).product());
        let exec = exec(kernel);
        if exec == rerail_ukl_vec::run::Exec::Jit {
            // Its compiled code: the store's (the bytes are the code, `jit::load`), else compiled and kept there.
            let key = rerail_device::store::key(&[self.key.as_bytes(), kernel.as_bytes(), b"jit", rerail_ukl_vec::jit::host().as_bytes()]);
            rerail_ukl_vec::run::compiled_kept(vk, || rerail_device::store::load("vec", &key, "jit"), |b| rerail_device::store::save("vec", &key, "jit", b)).map_err(|e| e.0)?;
        }
        if exec == rerail_ukl_vec::run::Exec::Ssa {
            let sg_lanes = rerail_ukl_vec::exec::sg_lanes_for(block);
            if vk.cl_slot(sg_lanes).get().is_none() {
                static MEM_SSA: std::sync::OnceLock<Mutex<HashMap<String, Vec<u8>>>> = std::sync::OnceLock::new();
                let key = || {
                    let digest = rerail_ukl_vec::exec::kernel_digest(&self.program, vk);
                    let width = rerail_ukl_vec::exec::kept_width().to_string();
                    let sg = sg_lanes.to_string();
                    let budget = rerail_ukl_vec::exec::kept_inline().to_string();
                    rerail_device::store::key(&[b"ssa", digest.as_bytes(), width.as_bytes(), sg.as_bytes(), budget.as_bytes(), rerail_ukl_vec::cl::host().as_bytes()])
                };
                let saved = std::cell::RefCell::new(None);
                rerail_ukl_vec::exec::compiled_kept_sg(
                    &self.program,
                    vk,
                    sg_lanes,
                    || {
                        let k = key();
                        let mem = MEM_SSA.get_or_init(Default::default).lock().ok().and_then(|m| m.get(&k).cloned());
                        let b = mem.or_else(|| rerail_device::store::load("vec", &k, "ssa"));
                        *saved.borrow_mut() = Some(k);
                        b
                    },
                    |b| {
                        let k = saved.borrow().as_ref().expect("the key, made by the load").clone();
                        if let Ok(mut m) = MEM_SSA.get_or_init(Default::default).lock() {
                            m.insert(k.clone(), b.to_vec());
                        }
                        rerail_device::store::save("vec", &k, "ssa", b);
                    },
                )
                .map_err(|e| e.0)?;
            }
        }
        rerail_ukl_vec::run::run_with_pool_ref(
            &self.program,
            vk,
            args,
            rerail_ukl_vec::run::Launch { grid, block, local: shared, resident, exec },
            Some(&rerail_device::compute_kernel_cpu::cores_map),
        )
        .map_err(|e| e.0)
    }
}
