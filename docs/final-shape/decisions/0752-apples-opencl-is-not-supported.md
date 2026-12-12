# 0752: Apple's OpenCL is not supported

Status: built (2026-12-02). Decided by the user (2026-12-02), on step 6 of decision 0751: "let's mark Apple OpenCL as
not supported, it's too buggy".

## Decision

The OpenCL backend refuses a device whose vendor is Apple (`ClDevice::open`): `RERAIL_GPU=opencl` on a Mac has no
device, and says so ("Apple's OpenCL is not supported (decision 0752): run on Metal"). Apple's GPUs run on Metal, the
backend that already serves them. The OpenCL backend stays for the GPUs with no other way in (decision 0440 §3.5) and
for NVIDIA's and Intel's, where it is tested.

A test that opens an OpenCL device skips on a Mac, as on a machine with no OpenCL GPU. Apple's OpenCL is not run in
a backend's step: the decisions that measured it (0749, 0751) keep what they found, as history.

## Why

Apple's OpenCL (1.2, deprecated by Apple, layered on its Metal stack) kept failing for its own reasons, not the
engine's:

- Its sub-groups are emulated through threadgroup memory, and a group's plain writes, and its plain or `volatile`
  reads, miss the other groups of its dispatch (`UKL_DISPATCH_INCOHERENT`, decision 0749 step 6). Two faults of it
  were fixed on 0751's way (88af0a6c14, 276d10eddf); each such read is one more to find.
- On the M1 Max its compiler walks the tape wrong where Metal on the same GPU walks it right: five tape-walk tests
  give a node's previous one as its parent, deterministically, and inlining the small reads did not change it.
- A captured launch's replay does not match what it left (it runs a phase a dispatch).

Each costs a hunt on a backend nothing needs: every Apple GPU has Metal.

## What stays

The emulated sub-groups and `UKL_DISPATCH_INCOHERENT`'s reads and stores stay: NVIDIA's OpenCL on the V100 has no
sub-groups and runs on the emulation too.
