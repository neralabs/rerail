//! The device's tests: a launch's device descriptor table read by a kernel (E2), and UKL versions run by the
//! executor and checked against their twins (E3), in the host's memory domain and in a device domain of its own.
//!
//! They run on the CPU device's vector path (`RERAIL_GPU=cpu`, `RERAIL_CPU_EXEC=vec`: decision 0567's `ukl_vec`), as
//! the plan checks UKL versions, unless the process names a device itself (`RERAIL_GPU`).

use super::Gpu;
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table};
use rerail_blocks::region::pin_block;
use rerail_delta_exec::dir::{BlockId, Directory};
use rerail_delta_exec::op::*;
use rerail_delta_twins::NoParams;
use rerail_delta_twins::samples::{self, SQUARE};

/// The tests' device, chosen before the process opens one: the CPU's vector path, unless `RERAIL_GPU` names another.
pub(crate) fn device() {
    static CHOSEN: std::sync::Once = std::sync::Once::new();
    CHOSEN.call_once(|| {
        if std::env::var_os("RERAIL_GPU").is_none() {
            // SAFETY: before any device opens (every test asks here first), and every test sets the same values.
            unsafe {
                std::env::set_var("RERAIL_GPU", "cpu");
                std::env::set_var("RERAIL_CPU_EXEC", "vec");
            }
        }
        let d = Gpu::host().map(|g| g.devices());
        eprintln!("the tests' device: {d:?} (RERAIL_GPU={:?})", std::env::var_os("RERAIL_GPU"));
    });
}

fn values_block(dir: &mut Directory, v: &[i64]) -> BlockId {
    let id = dir.make(kind::FACTS, samples::vals_bytes(v.len()));
    {
        let b = dir.block(id).unwrap();
        let mut w = pin_block(&b, "fill", true).unwrap();
        samples::vals_mut(w.bytes_mut().unwrap(), v.len()).copy_from_slice(v);
    }
    dir.freeze(id).unwrap();
    id
}

/// A values block's facts: `(position, value)`.
fn values(_: &Table<'_>, _: usize, b: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    samples::vals(b).iter().enumerate().map(|(i, &v)| vec![i as i64, v]).collect()
}

/// `square`: each value squared, by index (the twin's `samples::SQUARE`).
fn square() -> &'static Signature {
    let slots = vec![SlotSpec { name: "in", mode: Mode::Read, kind: kind::FACTS }, SlotSpec { name: "out", mode: Mode::Write, kind: kind::FACTS }];
    let shape = vec![Phase::lanes("map", Found::Fixed, Across::Nothing, Output::ByIndex, &[])];
    Box::leak(Box::new(Signature::new("square", Box::leak(slots.into_boxed_slice()), ParamsLayout::of::<NoParams>(), Box::leak(shape.into_boxed_slice()), Independence::Along("items"), values)))
}

use rerail_delta_exec::ukl::square_ukl;

const EVERY_BACKEND: Devices = Devices(Devices::CPU.0 | Devices::METAL.0 | Devices::CUDA.0 | Devices::HIP.0 | Devices::OPENCL.0);

/// A launch of `square` over 1,000 values, its blocks placed in `gpu`'s domain.
fn square_case(gpu: &Gpu, dir: &mut Directory) -> Case {
    let v: Vec<i64> = (0..1000).map(|i| (i * 7919 % 5000) - 2500).collect();
    let (i, o) = (values_block(dir, &v), dir.make(kind::FACTS, samples::vals_bytes(v.len())));
    if gpu.domain() != 0 {
        gpu.replicate(dir, i).unwrap();
        gpu.replicate(dir, o).unwrap();
    }
    Case { slots: vec![i, o], params: vec![] }
}

/// E3 on a device: a UKL version is run by the executor (its launch pinned, its device table made, both handed to one
/// fence, its phase's kernels launched by tiles in any order) and checked against the twin at every tiling before it
/// is registered; a broken one is refused; the runner's `run_on` then runs the device's default version.
fn a_ukl_version_checked_in(gpu: &Gpu) {
    let sig = square();
    let mut reg = Registry::default();
    let op = reg.declare(sig).unwrap();
    reg.register_reference(Version::twin(op, "twin", SQUARE, sig.shape)).unwrap();
    let ukl = |name, power| Version { imp: Impl::Ukl { source: square_ukl(power), entry: "square" }, devices: EVERY_BACKEND, status: Status::Default, ..Version::twin(op, name, SQUARE, sig.shape) };
    let case = |dir: &mut Directory| square_case(gpu, dir);
    let tilings = [Tiling::WHOLE, Tiling { tile: 7, seed: 5 }, Tiling { tile: 64, seed: 3 }];
    let Err(e) = reg.check(&ukl("square ukl", 2), &case, &tilings) else { panic!("a UKL version checked with no device") };
    assert!(e.contains("no device was given"), "{e}");
    let Err(e) = reg.check_on(&ukl("cube ukl", 3), gpu, &case, &tilings) else { panic!("the cube checked as the square") };
    assert!(e.contains("wrote other facts than the reference"), "{e}");
    let checked = reg.check_on(&ukl("square ukl", 2), gpu, &case, &tilings).unwrap();
    reg.register(ukl("square ukl", 2), checked).unwrap();

    let mut dir = Directory::default();
    let c = square_case(gpu, &mut dir);
    Runner::of(reg).run_on(&dir, sig, gpu, &c.slots, &[], Tiling { tile: 100, seed: 9 }).unwrap();
    let got = written_facts(sig, &dir, &c.slots).unwrap();
    let want = Facts::of((0..1000).map(|i: i64| (i * 7919 % 5000) - 2500).enumerate().map(|(k, x)| vec![k as i64, x * x]));
    assert_eq!(got, vec![want], "run_on ran the device's version");
}

#[test]
fn a_ukl_version_is_checked_against_its_twin_on_the_device() {
    device();
    a_ukl_version_checked_in(&Gpu::host().expect("the tests' device"));
}

/// The same in a device domain of its own: every block a replica there, the table's own block too, uploaded at the
/// handoff and the written slot brought back after.
#[test]
fn a_ukl_version_runs_on_replicas_in_a_device_domain() {
    device();
    a_ukl_version_checked_in(&Gpu::discrete(1).expect("the tests' device"));
}

/// E2 on a device: a kernel follows references through a launch's device descriptor table, reading each reached
/// block where it lies (its header, its reference table, its values) as the CPU's table gives it; an id the launch
/// cannot reach has no row. On the tests' device (`device`).
#[test]
fn a_kernel_follows_references_through_the_device_table() {
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, read};
    device();
    let shared = rerail_gpu::shared::get().expect("the tests' device");
    let mut dir = Directory::default();
    let a = values_block(&mut dir, &(0..1000).map(|i| i * 3 + 1).collect::<Vec<_>>());
    let b = values_block(&mut dir, &(0..500).map(|i| -i).collect::<Vec<_>>());
    let ops = rerail_delta_exec::op::Runner::new().unwrap();
    let c = dir.make(kind::FACTS, 64);
    ops.refer(&mut dir, c, &[(a, BODY_AT), (b, BODY_AT)]).unwrap();
    dir.freeze(c).unwrap();
    let top = dir.make(kind::FACTS, 64);
    ops.refer(&mut dir, top, &[(c, BODY_AT)]).unwrap();
    let l = dir.read("device probe", &[top]).unwrap();
    let t = l.table();
    let dt = rerail_blocks::gens::device_table(&t, &l.pins(), &shared.device).unwrap();
    let ids = |rows: &[rerail_blocks::gens::Desc]| rows.iter().map(|d| (d.id, d.kind, d.version)).collect::<Vec<_>>();
    assert_eq!(ids(dt.rows()), ids(t.rows()), "the device's table names the blocks the CPU's does");

    // Each query: a block's id and a byte offset in it, of a word the kernel reads through the table.
    let vals_at = |id: BlockId, i: usize| {
        let bytes = t.block(id.0).unwrap();
        (samples::vals(bytes).as_ptr() as usize - bytes.as_ptr() as usize + i * 8) as u64
    };
    let mut queries: Vec<(u32, u64)> = vec![(a.0, vals_at(a, 0)), (a.0, vals_at(a, 999)), (b.0, vals_at(b, 0)), (b.0, vals_at(b, 499))];
    for id in [a, b, c, top] {
        queries.extend([(id.0, 0), (id.0, rerail_blocks::gens::REFS_AT as u64), (id.0, rerail_blocks::gens::BODY_AT as u64)]);
    }
    queries.push((u32::MAX - 1, 0));
    let n = queries.len();
    let q: Vec<u64> = queries.iter().flat_map(|&(id, off)| [u64::from(id), off]).collect();

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ProbeP {
        n: u32,
        pad: u32,
    }
    unsafe impl rerail_gpu::Pod for ProbeP {}
    const KERNEL: &str = r#"
typedef struct ProbeP { uint32_t n; uint32_t pad; } ProbeP;
UKL_REFLECT_STRUCT(ProbeP, n, pad)
UKL_DEFINE_KERNEL(delta_exec_tests, desc_probe, ROBUFFER, uint8_t, t, "[table]", ROBUFFER, uint64_t, q, "[n * 2]", ARGS, ProbeP, p, ,
               RWBUFFER, uint64_t, out, "[n * 3]", UKL_BLOCKS, GID0, uint32_t, i, )
{
    if (i >= p.n) return;
    UklBlocks B = UKL_BLOCKS_BOUND;
    CLIF_BLOCK_SPACE const DescRow* r = desc_row(t, (uint32_t)q[i * 2u]);
    UKL_GLOBAL uint64_t* o = out + i * 3u;
    if (r == 0) {
        o[0] = 0; o[1] = 0; o[2] = 0;
        return;
    }
    o[0] = (uint64_t)r->kind + 1u;
    o[1] = r->len;
    // The row's reference resolved against the launch's bound blocks (decision 0749).
    CLIF_BLOCK_SPACE const uint8_t* b = ukl_block_in(&B, (uint32_t)(r->ref >> 32)) + (uint32_t)r->ref;
    o[2] = *(CLIF_BLOCK_SPACE const uint64_t*)(b + q[i * 2u + 1u]);
}
"#;
    let src = format!("#include <ukl/backend.h>\n{}#include <ukl/blocks.h>\n{KERNEL}", rerail_blocks::gens::DESC_READS);
    let program = rerail_gpu::kernels::program("desc_probe.uglykl", Box::leak(src.into_boxed_str())).unwrap_or_else(|e| panic!("the kernel compiles: {e}"));
    let probe = program.function("desc_probe").unwrap();
    let qb = buffer_of(&q).unwrap();
    let out = alloc::<u64>(n * 3).unwrap();
    // What each query must read, from the CPU's table, before the launch is the device's.
    let want: Vec<[u64; 3]> = queries
        .iter()
        .map(|&(id, off)| match (t.row(id), dt.rows().iter().find(|d| d.id == id)) {
            (Some(d), Some(dd)) => {
                let bytes = t.block(id).unwrap();
                [u64::from(d.kind) + 1, dd.len, u64::from_le_bytes(bytes[off as usize..][..8].try_into().unwrap())]
            }
            _ => [0, 0, 0],
        })
        .collect();
    // E1: the launch's pins are the device's until its work completes (the engine's watched queue completes the fence
    // with the command buffer; here, after it).
    // The kernel binds the table's buffer and the blocks' as its slots (decision 0749), and their row.
    let (table_buffer, table_at, blocks) = (dt.buffer.clone(), dt.at, dt.slots.clone());
    let fence = rerail_blocks::ledger::Fence::new();
    dt.to_fence(&fence, "device probe").unwrap();
    l.to_fence(&fence, "device probe", 0).map_err(|b| b.1).unwrap();
    assert!(dir.launch("rival", &[(top, true)]).is_err(), "a block the device reads is not written meanwhile");
    let mut cq = ComputeQueue::new(&shared.queue);
    let mut run = launch(&cq, probe).buffer_at("t", &table_buffer, table_at).buffer("q", &qb).value("p", &ProbeP { n: n as u32, pad: 0 }).buffer("out", &out);
    for k in 0..rerail_blocks::descriptor::BLOCK_SLOTS {
        run = run.buffer(&format!("blk{k}"), blocks.buffers.get(k).or(blocks.buffers.first()).unwrap_or(&table_buffer));
    }
    let row = buffer_of(&blocks.row[..]).unwrap();
    run = run.buffer("blkd", &row);
    run.run(&[(n as u64).div_ceil(64)], &[64]).unwrap_or_else(|e| panic!("{e}"));
    cq.flush().await_().unwrap();
    fence.mark_committed();
    fence.complete();
    assert!(dir.launch("next", &[(top, true)]).is_ok(), "the device's pins end with its fence");
    let got: Vec<u64> = read(&out, n * 3);
    for (k, &(id, off)) in queries.iter().enumerate() {
        assert_eq!(&got[k * 3..][..3], &want[k], "block #{id}, byte {off}: read through the device's table as in place");
    }
}

/// The delta programs read a tape by the reads that take its format from its view (`clif_tape_*`), never one format's
/// by name (`clif_f16_*`, `clif_f16z_*`, `clif_f17_*`): a `.rerail` tape is the run's format (AD-011), and format 16's
/// parent read on a format 17 tape read past its bytes (`k0_is_statement`).
#[test]
fn the_delta_programs_read_tapes_in_any_format() {
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("..");
    let dirs = [root.join("delta_exec/ukl"), root.join("ukl/lib/ukl/delta")];
    let mut seen = 0;
    for d in dirs {
        for e in std::fs::read_dir(&d).unwrap_or_else(|e| panic!("{}: {e}", d.display())) {
            let p = e.unwrap().path();
            let text = std::fs::read_to_string(&p).unwrap();
            seen += 1;
            for (k, line) in text.lines().enumerate() {
                for by_name in ["clif_f16_", "clif_f16z_", "clif_f17_"] {
                    assert!(!line.contains(by_name), "{}:{}: a tape read by one format's name: {line}", p.display(), k + 1);
                }
            }
        }
    }
    assert!(seen > 5, "the delta programs' sources and headers");
}

/// Every operation's UKL version, checked on the tests' device against its twin and registered: a runner there.
#[test]
fn every_ukl_version_checks_against_its_twin() {
    device();
    let gpu = Gpu::new().expect("the tests' device");
    Runner::on(Box::new(gpu)).unwrap_or_else(|e| panic!("{e}"));
}

/// A repro of one operation's UKL version (`RERAIL_UKL_OP`, `order` by default) on the tests' device: each case at
/// each tiling checked apart against its twin, every verdict printed, failing if any differs.
#[test]
fn one_ukl_version_checks_against_its_twin() {
    device();
    let gpu = Gpu::new().expect("the tests' device");
    let op = std::env::var("RERAIL_UKL_OP").unwrap_or_else(|_| "order".into());
    let got = rerail_delta_exec::ukl::check_alone(&gpu, &op);
    for (case, t, r) in &got {
        eprintln!("{op} case {case} at {t:?}: {}", r.as_ref().map_or_else(|e| e.chars().take(300).collect::<String>(), |_| "same".into()));
    }
    assert!(got.iter().all(|(_, _, r)| r.is_ok()), "{op}: a UKL run differs from its twin");
}

/// l0's cold boot run on the tests' device, and on runners that pick the device or the CPU for each launch by a seed:
/// each one's K-form is the CPU run's, by meaning.
#[test]
fn the_boot_run_on_the_device_or_mixed_is_the_cpus() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-boot-{}-{name}", std::process::id()));
    let want = cold_k_form(&mut Bench::new().unwrap(), &base("cpu")).unwrap_or_else(|e| panic!("{e}"));
    assert!(want.iter().map(|r| r.len()).sum::<usize>() > 0, "l0 has a K-form");
    let on = Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    let got = cold_k_form(&mut Bench::on(on), &base("device")).unwrap_or_else(|e| panic!("{e}"));
    assert!(got == want, "the device's K-form is the CPU's");
    for seed in 1..=3u64 {
        let mut bench = Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), seed).unwrap_or_else(|e| panic!("{e}")));
        let got = cold_k_form(&mut bench, &base(&format!("mixed-{seed}"))).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let [cpu, dev] = bench.ops.mixed_launches().expect("a mixed runner");
        eprintln!("seed {seed}: {cpu} launches on the CPU, {dev} on the device");
        assert!(cpu > 0 && dev > 0, "seed {seed}: launches on both ({cpu} on the CPU, {dev} on the device)");
        assert!(got == want, "seed {seed}: a mixed run's K-form is the CPU's ({cpu} launches on the CPU, {dev} on the device)");
    }
}

/// AD-003's residency (R4): the boot run on a device in a memory domain of its own (replicas forced, as on a discrete
/// card) finds what the CPU finds. Every block a launch reaches is placed in the device's memory as the launch reaches
/// it (`Directory::place`), no flush or launch end brings one back, and what moves to the host is what the host's
/// uses name (`Directory::moves_by_use`): an operation placed on the host, a host read, a freeze's length word. Each
/// use is listed with its moves: the host reads AD-003's B steps remove.
#[test]
fn the_boot_run_on_replicas_moves_only_what_the_host_reads() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-boot-replicas-{}-{name}", std::process::id()));
    let want = cold_k_form(&mut Bench::new().unwrap(), &base("cpu")).unwrap_or_else(|e| panic!("{e}"));
    let on = Runner::on(Box::new(Gpu::discrete(1).expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    let mut bench = Bench::on(on);
    let got = cold_k_form(&mut bench, &base("replicas")).unwrap_or_else(|e| panic!("{e}"));
    let ((placed, held), (moves, moved)) = (bench.dir.placings(), bench.dir.moved());
    eprintln!("replicas: {placed} placed ({held} bytes reserved); {moves} moves to the host, {moved} bytes");
    let by = bench.dir.moves_by_use();
    for (op, n, bytes) in &by {
        eprintln!("  {op}: {n} moves, {bytes} bytes");
    }
    assert!(got == want, "the K-form on replicas is the CPU's");
    assert!(placed > 0, "the device's launches placed their blocks in its memory");
    assert!(moves > 0, "the host's reads brought what they name");
    assert!(moved < held, "only what the host reads moves: {moved} bytes of {held}");
    let (n, bytes) = by.iter().fold((0, 0), |(n, b), m| (n + m.1, b + m.2));
    assert_eq!((n, bytes), (moves, moved), "every move is a host use's, named");
    assert!(by.iter().all(|m| m.0 != "eviction"), "no budget, no eviction: {by:?}");
    // What may move (measured 2026-12-01 on the M5's Metal, 62 moves, 7.5 MB of 250 MB
    // placed, 7.3 MB of it the test's own `read`, 112 MB before AD-003's range reads): the answers, counts and control
    // words the host reads as they leave a run, each a range read of the bytes it reads (a step's answer: its runs
    // blocks' counters, AD-004); its lookups where the
    // relations lie (the names in the atoms by ranges, a probe of a trace's open runs); and the test's own reading of
    // the K-form (`Trace::read`). L1 reads none of its inputs on the host (`DeltaOp::READS_STATES`). Any other use
    // bringing a block back fails here, by its name.
    const MAY_MOVE: [&str; 11] = [
        "a runs block's counters",
        "the run's answer: its asks against its names",
        "the blobs' names",
        "a parts block's answer",
        "k0_pass's docs",
        "k0_pass",
        "cache",
        "atoms",
        "a trace's open runs",
        "read",
        "a cache's key",
    ];
    let other: Vec<_> = by.iter().filter(|m| !MAY_MOVE.contains(&m.0)).collect();
    assert!(other.is_empty(), "a host use brought a device's block back: {other:?}");
    // A lookup, an answer, a count or a control word moves the bytes it reads (a range read), not the block's copy.
    const RANGED: [&str; 7] = ["a runs block's counters", "atoms", "a parts block's answer", "k0_pass's docs", "k0_pass", "cache", "a cache's key"];
    let ranged: u64 = by.iter().filter(|m| RANGED.contains(&m.0)).map(|m| m.2).sum();
    assert!(ranged < 4096, "a host lookup or answer moved {ranged} bytes, more than the bytes it reads: {by:?}");
    // Launches placed on the CPU or the device by a seed: each CPU launch brings what it reads or writes of what the
    // device wrote (a read the bytes its block uses, a write all the copy holds), and the device's next launch sends
    // what the CPU wrote.
    for seed in 1..=2u64 {
        let mut bench = Bench::on(Runner::mixed(Box::new(Gpu::discrete(1).expect("the tests' device")), seed).unwrap_or_else(|e| panic!("{e}")));
        let got = cold_k_form(&mut bench, &base(&format!("mixed-{seed}"))).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let [cpu, dev] = bench.ops.mixed_launches().expect("a mixed runner");
        eprintln!("replicas, mixed seed {seed}: {cpu} launches on the CPU, {dev} on the device; {:?} moves", bench.dir.moved());
        assert!(cpu > 0 && dev > 0, "seed {seed}: launches on both");
        assert!(got == want, "seed {seed}: a mixed run on replicas finds what the CPU finds");
    }
}

/// AD-003's residency (R5) on the device: the boot run with every block made in the device's own memory, in the
/// host's domain (`Gpu::in_device_memory`, `Directory::with_memory`: the managed path, as on NVIDIA's discrete cards
/// on Linux) finds what the CPU finds, read in place by the host and the device, nothing moved by the directory.
#[test]
fn the_boot_run_in_the_devices_memory_is_the_cpus() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-boot-memory-{}-{name}", std::process::id()));
    let want = cold_k_form(&mut Bench::new().unwrap(), &base("cpu")).unwrap_or_else(|e| panic!("{e}"));
    let on = Runner::on(Box::new(Gpu::in_device_memory().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    let mut bench = Bench::on(on);
    let got = cold_k_form(&mut bench, &base("memory")).unwrap_or_else(|e| panic!("{e}"));
    let made = bench.dir.made_in_memory();
    eprintln!("device memory: {made} blocks made there; moves {:?}", bench.dir.moved());
    assert!(got == want, "the K-form in the device's memory is the CPU's");
    assert!(made > 0, "the blocks were made in the device's memory");
    assert_eq!((bench.dir.moved(), bench.dir.placings().0), ((0, 0), 0), "one copy, read in place: nothing placed or moved");
}

/// AD-003's R5 measurement, on the tests' device: the boot run three ways (the host's memory read in place, every
/// block in the device's own memory, replicas in a domain of the device's own), each after one warm run: each one's
/// time, and what each moved. Each finds what the CPU finds.
#[test]
fn the_boot_run_three_ways_measured() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-boot-3way-{}-{name}", std::process::id()));
    let want = cold_k_form(&mut Bench::new().unwrap(), &base("cpu")).unwrap_or_else(|e| panic!("{e}"));
    type Way = (&'static str, fn() -> Option<Gpu>);
    let ways: [Way; 3] = [("host memory", Gpu::host), ("device memory", Gpu::in_device_memory), ("replicas", || Gpu::discrete(1))];
    for (name, gpu) in ways {
        let mut best = std::time::Duration::MAX;
        // Its blocks in the device's memory, its copies placed (and their bytes), its moves (and theirs).
        type Counts = (u64, (u64, u64), (u64, u64));
        let mut last: Option<Counts> = None;
        for round in 0..2 {
            let mut bench = Bench::on(Runner::on(Box::new(gpu().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")));
            let began = std::time::Instant::now();
            let got = cold_k_form(&mut bench, &base(&format!("{name}-{round}"))).unwrap_or_else(|e| panic!("{name}: {e}"));
            best = best.min(began.elapsed());
            assert!(got == want, "{name}: the K-form is the CPU's");
            last = Some((bench.dir.made_in_memory(), bench.dir.placings(), bench.dir.moved()));
        }
        let (made, (placed, held), (moves, moved)) = last.unwrap();
        eprintln!("{name}: {:.1} ms; {made} blocks in device memory; {placed} copies placed ({held} bytes); {moves} moves to the host ({moved} bytes)", best.as_secs_f64() * 1e3);
    }
}

/// AD-003's residency (R3b) on the device: a result word a device's launch wrote in its own memory comes back alone,
/// 8 bytes, as a run's result code would; the rest of the block stays the device's.
#[test]
fn a_result_word_a_device_wrote_comes_back_alone() {
    device();
    let gpu = Gpu::discrete(1).expect("the tests' device");
    let sig = square();
    let mut reg = Registry::default();
    let op = reg.declare(sig).unwrap();
    reg.register_reference(Version::twin(op, "twin", SQUARE, sig.shape)).unwrap();
    let ukl = Version { imp: Impl::Ukl { source: square_ukl(2), entry: "square" }, devices: EVERY_BACKEND, status: Status::Default, ..Version::twin(op, "square ukl", SQUARE, sig.shape) };
    let case = |dir: &mut Directory| square_case(&gpu, dir);
    let checked = reg.check_on(&ukl, &gpu, &case, &[Tiling::WHOLE]).unwrap();
    reg.register(ukl, checked).unwrap();
    let mut dir = Directory::default();
    let c = square_case(&gpu, &mut dir);
    Runner::of(reg).run_on(&dir, sig, &gpu, &c.slots, &[], Tiling::WHOLE).unwrap();
    let out = c.slots[1];
    assert!(dir.block(out).unwrap().is_host_stale(), "the written block stays in the device's memory");
    assert_eq!(dir.moved(), (0, 0), "nothing came back at the launch's end");
    let n = dir.read_range("a result", out, BODY_AT + 8, 8).unwrap();
    assert_eq!(n.bytes(), &1000u64.to_le_bytes(), "the count the kernel wrote");
    drop(n);
    assert_eq!(dir.moved(), (1, 8), "the result word alone");
    let v = (999i64 * 7919 % 5000) - 2500;
    let last = dir.read_range("a value", out, BODY_AT + 16 + 999 * 8, 8).unwrap();
    assert_eq!(last.bytes(), &(v * v).to_le_bytes(), "the last square, where the kernel wrote it");
    drop(last);
    assert_eq!(dir.moved(), (2, 16));
    assert!(dir.block(out).unwrap().is_host_stale(), "the rest of the block is still the device's alone");
}

/// AD-003's R6 on the device: the boot run on replicas within a budget far below what it places (the copies least
/// recently reached evicted, an owner's version brought to the host first) finds what the CPU finds.
#[test]
fn the_boot_run_on_replicas_within_a_small_budget_is_the_cpus() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-boot-budget-{}-{name}", std::process::id()));
    let want = cold_k_form(&mut Bench::new().unwrap(), &base("cpu")).unwrap_or_else(|e| panic!("{e}"));
    let on = Runner::on(Box::new(Gpu::discrete(1).expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    let mut bench = Bench::on(on);
    bench.dir = std::mem::take(&mut bench.dir).with_device_budget(192 << 20);
    let got = cold_k_form(&mut bench, &base("budget")).unwrap_or_else(|e| panic!("{e}"));
    let ((placed, held), (evicted, freed), (moves, moved)) = (bench.dir.placings(), bench.dir.evicted(), bench.dir.moved());
    eprintln!("budget 192 MB: {placed} placed ({held} bytes); {evicted} evicted ({freed} bytes); {moves} moves, {moved} bytes");
    assert!(got == want, "the K-form within the budget is the CPU's");
    assert!(evicted > 0, "the budget evicted copies");
}

/// The harness's laws for L1 over l0's chain of edits on disk (`harness_over_edits`: L1, L2, L3, L4 and L5, its cache
/// dropped at a step each seed picks, and D1 under a changing want) on the tests' device and on a mixed runner.
#[test]
fn the_harness_passes_l1_over_edits_of_l0_on_the_device_or_mixed() {
    use rerail_delta_exec::boot::harness_over_edits;
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-harness-{}-{name}", std::process::id()));
    let on = Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    let mut bench = Bench::on(on);
    harness_over_edits(&mut bench, &base("device"), false, 1..=2).unwrap_or_else(|e| panic!("the device: {e}"));
    harness_over_edits(&mut bench, &base("device-want"), true, 4..=4).unwrap_or_else(|e| panic!("the device, a want: {e}"));
    for seed in 1..=2u64 {
        let mut bench = Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), seed).unwrap_or_else(|e| panic!("{e}")));
        harness_over_edits(&mut bench, &base(&format!("mixed-{seed}")), seed == 2, seed..=seed).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        let [cpu, dev] = bench.ops.mixed_launches().expect("a mixed runner");
        assert!(cpu > 0 && dev > 0, "seed {seed}: launches on both ({cpu} on the CPU, {dev} on the device)");
    }
}

/// L6, L7, L8 and P1's drivers (`rerail_delta_exec::laws`) on the tests' device and on a mixed runner: each gives the
/// CPU's verdicts, work and launches (the CPU's tests hold those to the laws); and D5's holds on each.
#[test]
fn the_laws_hold_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::laws::{Edit, coalescing, composition_and_cutoff, edit_among, edit_of_among, let_go_among};
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-laws-dev-{}-{name}", std::process::id()));
    let versions = rerail_delta_exec::boot::chain_versions();
    let versions = versions.each_ref().map(String::as_str);
    let laws = |bench: &mut Bench, name: &str| {
        let c = composition_and_cutoff(bench, &base(&format!("{name}-l6")), &versions).unwrap_or_else(|e| panic!("{name}: {e}"));
        let among = [0, 3].map(|n| edit_among(bench, &base(&format!("{name}-among-{n}")), n).unwrap_or_else(|e| panic!("{name}: {e}")));
        // Each edit P1 holds fixed, among 3 modules; and one document let go among 3 (its driver refuses where D5 breaks).
        let edits: Vec<_> = Edit::ALL.iter().enumerate().map(|(i, &(what, edit))| edit_of_among(bench, &base(&format!("{name}-edit-{i}")), 3, edit).unwrap_or_else(|e| panic!("{name}, {what}: {e}"))).collect();
        let_go_among(bench, &base(&format!("{name}-let-go")), 3).unwrap_or_else(|e| panic!("{name}: {e}"));
        let l8 = coalescing(bench, &base(&format!("{name}-l8"))).unwrap_or_else(|e| panic!("{name}: {e}"));
        (c.same_as_cold, (c.touched.asked, c.touched.launches, c.touched.work), among, edits, l8)
    };
    // D5 holds on each (its driver refuses where it breaks).
    for (name, b) in [("the device", Runner::on(Box::new(Gpu::new().expect("the tests' device")))), ("mixed", Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 9))] {
        let mut bench = Bench::on(b.unwrap_or_else(|e| panic!("{e}")));
        rerail_delta_exec::laws::demand_moves(&mut bench, &base(&format!("{name}-d5"))).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    let want = laws(&mut Bench::new().unwrap(), "cpu");
    assert!(want.0.iter().all(|&s| s), "the CPU's runs are the cold composed runs");
    let on = Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(laws(&mut Bench::on(on), "device"), want, "the device's are the CPU's");
    let mut bench = Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 7).unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(laws(&mut bench, "mixed"), want, "a mixed runner's are the CPU's");
    let [cpu, dev] = bench.ops.mixed_launches().expect("a mixed runner");
    assert!(cpu > 0 && dev > 0, "launches on both ({cpu} on the CPU, {dev} on the device)");
}

/// The boot chain (0736: Shape and Invariants, §3) on the tests' device and on three mixed runners: cold, unchanged,
/// comments only and a rule added, each from the last run's pins. Every run shows what the CPU's must
/// (`check_boot_chain`), and its K-form, its pins' changes and its launches are the CPU run's.
#[test]
fn the_boot_runs_as_a_delta_on_the_device_or_mixed() {
    use rerail_delta_exec::boot::{Ran, boot_chain, chain_versions, check_boot_chain};
    use rerail_delta_exec::contract::Bench;
    device();
    let base = |name: &str| std::env::temp_dir().join(format!("rerail-chain-{}-{name}", std::process::id()));
    let versions = chain_versions();
    let versions = versions.each_ref().map(String::as_str);
    let chain = |bench: &mut Bench, name: &str| -> Vec<Ran> {
        let runs = boot_chain(bench, &base(name), &versions).unwrap_or_else(|e| panic!("{name}: {e}"));
        let atoms = rerail_delta_exec::sym::Atoms(runs[0].after.atoms.block);
        check_boot_chain(&runs, |x| atoms.find(&bench.dir, x));
        runs
    };
    let want = chain(&mut Bench::new().unwrap(), "cpu");
    let same = |name: &str, got: &[Ran]| {
        for (k, (g, w)) in got.iter().zip(&want).enumerate() {
            assert!(g.kform == w.kform, "{name}, run {k}: the K-form is the CPU's");
            assert_eq!(g.launches, w.launches, "{name}, run {k}: the CPU's launches");
            assert_eq!(g.before.as_ref() == Some(&g.after), w.before.as_ref() == Some(&w.after), "{name}, run {k}: the identity where the CPU's is");
        }
    };
    let on = Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    same("the device", &chain(&mut Bench::on(on), "device"));
    for seed in 1..=3u64 {
        let mut bench = Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), seed).unwrap_or_else(|e| panic!("{e}")));
        let runs = chain(&mut bench, &format!("mixed-{seed}"));
        let [cpu, dev] = bench.ops.mixed_launches().expect("a mixed runner");
        assert!(cpu > 0 && dev > 0, "seed {seed}: launches on both ({cpu} on the CPU, {dev} on the device)");
        same(&format!("seed {seed}"), &runs);
    }
}

/// l0's cold boot run on the tests' device, `RERAIL_BOOT_RUNS` times (default 1) on one runner: what a profiler
/// samples the device's boot run by. Prints the runner's making (its kernels compiled and checked) and each run's time.
#[test]
#[ignore = "a profiler's load, not a check"]
fn the_boot_run_on_the_device_repeated() {
    use rerail_delta_exec::boot::cold_k_form;
    use rerail_delta_exec::contract::Bench;
    device();
    let n: usize = std::env::var("RERAIL_BOOT_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    let base = std::env::temp_dir().join(format!("rerail-boot-device-profile-{}", std::process::id()));
    let t = std::time::Instant::now();
    let mut ops = Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}"));
    eprintln!("the device's runner: {:?}", t.elapsed());
    let t = std::time::Instant::now();
    for k in 0..n {
        let mut bench = Bench::on(ops);
        cold_k_form(&mut bench, &base.join(k.to_string())).unwrap_or_else(|e| panic!("{e}"));
        ops = bench.ops;
    }
    eprintln!("{n} boot runs: {:?} each", t.elapsed() / n.max(1) as u32);
}

/// The tests' device's runner, and a mixed one of seed `seed`: the benches the device's law tests compare with the
/// CPU's.
fn benches(seed: u64) -> [(&'static str, rerail_delta_exec::contract::Bench); 2] {
    use rerail_delta_exec::contract::Bench;
    [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), seed).unwrap_or_else(|e| panic!("{e}")))),
    ]
}

fn laws_dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("rerail-laws-dev-{}-{name}", std::process::id()))
}

/// L6 on the device and a mixed runner: the toys' chain and diamond, and the engine's own pipeline (the tape into L1,
/// its atoms a global, into `Heads`), each stage its composed function's at every state and cut off where its inputs
/// are the identity, as on the CPU.
#[test]
fn pipelines_on_the_device_or_mixed_are_the_cpus() {
    use rerail_delta_exec::contract::{Bench, Piped, Stage, Staged, Wire};
    use rerail_delta_exec::toys::{Back, TOY, Union2, piped};
    use rerail_delta_exec::dir::Directory;
    device();
    fn staged<O: rerail_delta_exec::contract::DeltaOp>(op: &'static O, d: &mut Directory) -> Box<dyn Stage + 'static> {
        Box::new(Staged::new(op, d).unwrap())
    }
    let chain = [vec![Wire::Input(0)], vec![Wire::Stage(0, 0)], vec![Wire::Stage(1, 0)]];
    let diamond = [vec![Wire::Input(0)], vec![Wire::Stage(0, 0)], vec![Wire::Input(0), Wire::Stage(1, 0)]];
    let runs = |bench: &mut Bench, name: &str| -> Vec<Piped> {
        let mut out = Vec::new();
        for seed in 0..2 {
            out.push(piped(bench, seed, &|d| vec![staged(&TOY, d), staged(&Back, d), staged(&TOY, d)], &chain).unwrap_or_else(|b| panic!("{name}, the chain: {b:?}")));
            out.push(piped(bench, seed, &|d| vec![staged(&TOY, d), staged(&Back, d), staged(&Union2, d)], &diamond).unwrap_or_else(|b| panic!("{name}, the diamond: {b:?}")));
        }
        out.push(rerail_delta_exec::laws::l1_pipeline(bench, &laws_dir(&format!("{name}-l1-pipeline"))).unwrap_or_else(|e| panic!("{name}, L1's pipeline: {e}")));
        out
    };
    let want = runs(&mut Bench::new().unwrap(), "cpu");
    for (name, mut bench) in benches(5) {
        assert_eq!(runs(&mut bench, name), want, "{name}'s pipelines are the CPU's");
    }
}

/// P1 by the device's own ledger (the device's runner): the validation mode counts the device kernels' state reads
/// (`kind::WORK`, the table's last row) beside each phase's items and turns. One edit among 4, 8 and 16 modules, one document let go
/// among as many, and one partition's edit among as many partitions grow by no more than `work_grows` allows; the toy
/// that scans its input grows.
#[test]
fn the_work_ledger_holds_p1_on_the_device() {
    use rerail_delta_exec::laws::{edit_among, let_go_among, work_grows};
    use rerail_delta_exec::toys::{Part, PerPart};
    device();
    let sizes = [4usize, 8, 16];
    let d = |n: usize| (n / sizes[0]).ilog2() as u64;
    // The device's runner alone: a mixed one sends each launch to the CPU or the device by its seed, and the larger
    // data's merges move which, so its ledgers compare a twin's reads with a kernel's.
    {
        let name = "the device";
        let fresh = || benches(3).into_iter().next().expect("the device's bench").1;
        let edits: Vec<_> = sizes.iter().map(|&n| edit_among(&mut fresh(), &laws_dir(&format!("{name}-p1-{n}")), n).unwrap_or_else(|e| panic!("{name}, {n}: {e}"))).collect();
        let counted: u64 = edits[0].step_ledger.iter().chain(&edits[0].read_ledger).filter(|w| w.phase == "reads").map(|w| w.reads).sum();
        assert!(counted > 0, "{name}: the device's kernels counted their reads: {:?}", edits[0].step_ledger);
        for (e, &n) in edits.iter().zip(&sizes) {
            for (side, base, at) in [("read", &edits[0].read_ledger, &e.read_ledger), ("step", &edits[0].step_ledger, &e.step_ledger)] {
                let grew = work_grows(base, at, d(n));
                assert!(grew.is_empty(), "{name}: the edit's {side} beside {n} grew:\n{}", grew.join("\n"));
            }
        }
        let gone: Vec<_> = sizes.iter().map(|&n| let_go_among(&mut fresh(), &laws_dir(&format!("{name}-d5-{n}")), n).unwrap_or_else(|e| panic!("{name}, {n}: {e}"))).collect();
        for (g, &n) in gone.iter().zip(&sizes) {
            let grew = work_grows(&gone[0], g, d(n));
            assert!(grew.is_empty(), "{name}: one document let go beside {n} grew:\n{}", grew.join("\n"));
        }
        let row = |_: usize, q: i64, i: u64| vec![q, i as i64];
        for (flaw, grows) in [(Part::None, false), (Part::Scan, true)] {
            let w: Vec<_> = sizes.iter().map(|&n| rerail_delta_exec::contract::partition_work_on(&mut fresh(), &PerPart(flaw), n as i64, 4, &row).unwrap_or_else(|e| panic!("{name}: {e}"))).collect();
            let grew: Vec<String> = w.iter().zip(&sizes).flat_map(|(x, &n)| work_grows(&w[0], x, d(n))).collect();
            assert_eq!(!grew.is_empty(), grows, "{name}, {flaw:?}: {grew:?}");
        }
    }
}

/// L9 as it runs, on the device and a mixed runner: the validation mode refuses a per-partition step that changed a
/// partition its inputs' change does not name, reading what the device's kernels committed.
#[test]
fn l9_as_it_runs_on_the_device_or_mixed() {
    use rerail_delta_exec::toys::l9_as_it_runs;
    device();
    for (name, mut bench) in benches(2) {
        l9_as_it_runs(&mut bench, false).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    for (name, mut bench) in benches(2) {
        let e = l9_as_it_runs(&mut bench, true).unwrap_err();
        assert!(e.contains("L9") && e.contains("[99]"), "{name}: {e}");
    }
}

/// The CPU device's programs (each module's source as `program_text` makes it for a target's group) as Rust of one
/// SIMD group a group (`rerail_ukl_vec::delta_files`), for each target (decision 0747): `rerail-ukl-rust`'s `delta`
/// (NEON, 8 lanes), `delta_avx2` (8) and `delta_avx512` (16), checked in, each program's kernels found by its text's
/// digest (`rerail_ukl_rust::digest`). `UKL_RS_WRITE=1` writes them again (and removes a kernel's file no program
/// has); `UKL_RS_SOURCES=DIR` writes each target's programs' texts to `DIR/{its module}`, from which `ukl-delta-rust`
/// (a binary of rerail-ukl-vec, below rerail-ukl-rust) writes the files without building what runs them.
#[test]
fn the_cpu_programs_rust_is_the_checked_in_one() {
    use rerail_ukl_vec::rs::Target;
    let write = std::env::var_os("UKL_RS_WRITE").is_some();
    // The operations' modules and the tests' samples, as `ukl-sources` writes them (`ukl::cpu_programs`).
    for (target, module, group) in [
        (Target::Neon, "delta", 8),
        (Target::Sve2, "delta_sve2", 8),
        (Target::Avx2, "delta_avx2", 8),
        (Target::Avx512, "delta_avx512", 16),
        (Target::Wasm, "delta_wasm", 8),
    ] {
        let dir = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../ukl_rust/src").join(module);
        let programs = rerail_delta_exec::ukl::cpu_programs(group);
        for (_, text) in &programs {
            assert_eq!(rerail_ukl_vec::delta_digest(text), rerail_ukl_rust::digest(text, &[]), "the digest the files name a program by is the one its device finds it by");
        }
        // `UKL_RS_SOURCES=DIR`: the programs' texts to `DIR/{module}`, for `ukl-delta-rust` to write their Rust from.
        if let Some(d) = std::env::var_os("UKL_RS_SOURCES") {
            let d = std::path::Path::new(&d).join(module);
            std::fs::create_dir_all(&d).unwrap();
            for (i, (m, text)) in programs.iter().enumerate() {
                std::fs::write(d.join(format!("{i:02}_{m}.uglykl")), text).unwrap();
            }
            continue;
        }
        let (files, _) = rerail_ukl_vec::delta_files(&programs, target).unwrap_or_else(|e| panic!("{module}: {}", e.0));
        if write {
            std::fs::create_dir_all(&dir).unwrap();
            for e in std::fs::read_dir(&dir).unwrap() {
                let p = e.unwrap().path();
                if !files.iter().any(|(f, _)| p.file_name().is_some_and(|n| n == f.as_str())) {
                    std::fs::remove_file(&p).unwrap();
                }
            }
            for (f, text) in &files {
                if std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(text.as_str()) {
                    std::fs::write(dir.join(f), text).unwrap();
                }
            }
        }
        let stale: Vec<&str> = files.iter().filter(|(f, text)| std::fs::read_to_string(dir.join(f)).ok().as_deref() != Some(text.as_str())).map(|(f, _)| f.as_str()).collect();
        assert!(stale.is_empty(), "{} is not the CPU programs' Rust (UKL_RS_WRITE=1 writes it): {stale:?}", dir.display());
        let extra: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| !files.iter().any(|(f, _)| f == n)).collect();
        assert!(extra.is_empty(), "{}: files no program has (UKL_RS_WRITE=1 removes them): {extra:?}", dir.display());
    }
}

/// The delta join ladder (*Delta Join Ladder*) on the tests' device and on mixed runners: R0's, R6's, R8's, R10's,
/// R11's and R12's programs (the closure's edits adding and removing: R9's removal by levels; R10's mutual and
/// non-linear recursion; R11's recursion among strata; R12's inputs partitioned by document) and a case of each grid reached (R13's calls among them), every checker against the oracle (C9, C10:
/// C10 at rung `rung`: its grid, a quarter of its seeds (four), on the device and on a mixed runner: every checker, the
/// device's outputs the oracle's as the CPU's are.
fn rung_on_the_device_or_mixed(rung: u32) {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::grid_case;
    device();
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 3).unwrap_or_else(|e| panic!("{e}")))),
    ];
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        for seed in 0..4 {
            grid_case(&mut bench, atoms, rung, seed).unwrap_or_else(|e| panic!("R{rung}, {name}: {e}"));
        }
    }
}

/// The *Priced Chain Orders* page's P1 on the device and a mixed runner: chains lowered in drawn orders (the device's
/// `chains` drawing each order as the twin's does) give the oracle's answers.
#[test]
fn every_order_gives_the_same_answers_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::{answers, drawn_case};
    device();
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 3).unwrap_or_else(|e| panic!("{e}")))),
    ];
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        for rung in [4, 9, 10] {
            for seed in 0..3u64 {
                let (prog, chain, _, _) = drawn_case(rung, seed);
                let order = 1 + seed * 7919 + u64::from(rung);
                rerail_delta_exec::chains::with_drawn_orders(order, || answers(&mut bench, atoms, &prog, &chain)).unwrap_or_else(|b| panic!("R{rung} seed {seed}, {name}, order {order}: {} broken: {}", b.id, b.what));
            }
        }
    }
}

/// P7's heavy key on the device and a mixed runner (the *Priced Chain Orders* page, §5a): its group's proposer gives the
/// oracle's answers and C8's k, its work the twins' (`check::heavy_key_case`).
#[test]
fn p7_a_heavy_key_holds_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::{heavy_key_case, named};
    device();
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 3).unwrap_or_else(|e| panic!("{e}")))),
    ];
    let (program, chain, edits) = heavy_key_case();
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        named(&mut bench, atoms, program, &chain, edits).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

/// P8's join shape hint on the device and a mixed runner (the *Priced Chain Orders* page): read by `k0_pass` and
/// honoured by `plan_order` there, every checker as on the twins (`check::hint_case`).
#[test]
fn p8_a_join_shape_hint_holds_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::{hint_case, named};
    device();
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 3).unwrap_or_else(|e| panic!("{e}")))),
    ];
    let (program, chain, edits) = hint_case();
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        named(&mut bench, atoms, program, chain, edits).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

/// C10 at R1.
#[test]
fn r1_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(1);
}

/// C10 at R2.
#[test]
fn r2_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(2);
}

/// C10 at R3.
#[test]
fn r3_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(3);
}

/// C10 at R4.
#[test]
fn r4_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(4);
}

/// C10 at R5.
#[test]
fn r5_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(5);
}

/// C10 at R6.
#[test]
fn r6_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(6);
}

/// C10 at R7.
#[test]
fn r7_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(7);
}

/// C10 at R8.
#[test]
fn r8_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(8);
}

/// C10 at R9.
#[test]
fn r9_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(9);
}

/// C10 at R10.
#[test]
fn r10_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(10);
}

/// C10 at R11.
#[test]
fn r11_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(11);
}

/// C10 at R12.
#[test]
fn r12_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(12);
}

/// C10 at R13.
#[test]
fn r13_holds_on_the_device_or_mixed() {
    rung_on_the_device_or_mixed(13);
}

/// R13's named cases (`check::R13_CASES`) on the device and a mixed runner: calls made, tested and run backwards, texts
/// made and interned there, every checker as on the twins.
#[test]
fn r13_named_cases_hold_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::{R13_CASES, named};
    device();
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 3).unwrap_or_else(|e| panic!("{e}")))),
    ];
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        for (program, chain, edits) in R13_CASES {
            named(&mut bench, atoms, program, chain, edits).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }
}

/// the UKL versions give the twins' rows, work and launches wherever each launch runs).
#[test]
fn the_ladder_holds_on_the_device_or_mixed() {
    use rerail_delta_exec::contract::Bench;
    use rerail_delta_exec::ladder::check::{R0_PROGRAMS, R6_PROGRAM, R8_PROGRAM, R10_PROGRAMS, R11_PROGRAM, R12_PROGRAM, grid_case, program_case};
    device();
    // One bench a placement, every case on it: a runner on the device loads its kernels once.
    let benches = [
        ("the device", Bench::on(Runner::on(Box::new(Gpu::new().expect("the tests' device"))).unwrap_or_else(|e| panic!("{e}")))),
        ("mixed", Bench::on(Runner::mixed(Box::new(Gpu::new().expect("the tests' device")), 5).unwrap_or_else(|e| panic!("{e}")))),
    ];
    for (name, mut bench) in benches {
        let atoms = rerail_delta_exec::ladder::atoms(&mut bench).unwrap_or_else(|e| panic!("{e}"));
        for text in R0_PROGRAMS.into_iter().chain([R6_PROGRAM, R8_PROGRAM]).chain(R10_PROGRAMS).chain([R11_PROGRAM, R12_PROGRAM]) {
            program_case(&mut bench, atoms, text, 0).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        for rung in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13] {
            grid_case(&mut bench, atoms, rung, 0).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }
}

/// The delta operations' headers (`ukl/delta/`): a delta program includes them after its backend, its descriptor
/// reads and its kernels' argument types (`program_text`), so each is checked there, as `rerail-ukl` checks the
/// headers that stand alone.
fn delta_headers() -> impl Iterator<Item = &'static str> {
    rerail_ukl::LIBRARY.iter().map(|(n, _)| *n).filter(|n| n.starts_with("ukl/delta/"))
}

/// A program that includes header `name`, for a device of `group` threads a group.
fn delta_header_program(name: &str, group: u32) -> String {
    rerail_delta_exec::ukl::program_text(&format!("#include <{name}>\n"), group)
}

/// Each delta header in its program, on every backend, preprocesses as clang preprocesses it.
#[test]
fn every_delta_header_preprocesses_as_clang_does_in_its_program() {
    use rerail_ukl::Backend;
    use rerail_ukl::check::{BACKENDS, same_as_clang};
    let tmp = std::env::temp_dir().join(format!("rerail-delta-pp-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    for backend in BACKENDS {
        // The CPU's group is one SIMD group (`program_text`).
        let group = if matches!(backend, Backend::Cpu | Backend::Vec) { 32 } else { rerail_delta_exec::ukl::GPU_GROUP };
        for name in delta_headers() {
            let file = tmp.join(format!("{}.ukl", name.replace('/', "_")));
            std::fs::write(&file, delta_header_program(name, group)).unwrap();
            same_as_clang(backend, file.to_str().unwrap(), 300);
        }
    }
    std::fs::remove_dir_all(&tmp).ok();
}

/// The OpenCL gate (decision 0440 §3.5) for each delta header in its program: OpenCL C 1.2 that clang's front end
/// accepts, with the SIMD group emulated (width 32), and at widths 8 and 1.
#[test]
fn every_delta_header_is_opencl_c_1_2_in_its_program() {
    use rerail_ukl::check::opencl_accepts;
    use rerail_ukl::{Backend, Preprocess};
    let tmp = std::env::temp_dir().join(format!("rerail-delta-cl-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    for width in ["32u", "8u", "1u"] {
        for name in delta_headers() {
            let text = delta_header_program(name, rerail_delta_exec::ukl::GPU_GROUP);
            let src = Preprocess::new(Backend::OpenCl).define("UKL_SIMD_WIDTH", Some(width)).file("/mem/main", text).run("/mem/main").unwrap_or_else(|e| panic!("{name}: {e}"));
            match opencl_accepts(&src, &tmp.join(format!("{}.cl", name.replace('/', "_")))) {
                None => {
                    std::eprintln!("no clang here: {name} preprocessed for OpenCL, not compiled");
                    return;
                }
                Some(Err(e)) => panic!("{name} at width {width} is not OpenCL C 1.2 in its program:\n{e}"),
                Some(Ok(())) => {}
            }
        }
    }
    std::fs::remove_dir_all(&tmp).ok();
}

/// `ukl/delta/runs.h` is valid OpenCL C 1.2 even when `UKL_NO_DEVICE_FENCE` (`UKL_SHARE == 0`) is set, and
/// preprocesses cleanly for WebGPU without requiring a device fence.
#[test]
fn delta_runs_header_compiles_without_device_fence() {
    use rerail_ukl::check::opencl_accepts;
    use rerail_ukl::{Backend, Preprocess};
    let tmp = std::env::temp_dir().join(format!("rerail-delta-nofence-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let text = delta_header_program("ukl/delta/runs.h", rerail_delta_exec::ukl::GPU_GROUP);
    let cl_src = Preprocess::new(Backend::OpenCl)
        .define("UKL_SIMD_WIDTH", Some("32u"))
        .define("UKL_NO_DEVICE_FENCE", Some("1"))
        .file("/mem/main", text.as_str())
        .run("/mem/main")
        .unwrap_or_else(|e| panic!("runs.h OpenCL no-fence preprocess: {e}"));
    if let Some(res) = opencl_accepts(&cl_src, &tmp.join("ukl_delta_runs_nofence.cl")) {
        res.unwrap_or_else(|e| panic!("ukl/delta/runs.h with UKL_NO_DEVICE_FENCE is not OpenCL C 1.2:\n{e}"));
    }
    let _wgsl_src = Preprocess::new(Backend::WebGpu)
        .define("UKL_SIMD_WIDTH", Some("32u"))
        .file("/mem/main", text.as_str())
        .run("/mem/main")
        .unwrap_or_else(|e| panic!("runs.h WebGPU preprocess: {e}"));
    std::fs::remove_dir_all(&tmp).ok();
}
