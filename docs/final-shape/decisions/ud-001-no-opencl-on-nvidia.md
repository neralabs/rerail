# UD-001: No OpenCL on NVIDIA

Status: accepted (2026-12-04; the user: "let's just stop doing opencl on nvidia").

An NVIDIA GPU runs UKL through CUDA only. The OpenCL device leaves out every GPU whose vendor is NVIDIA's
(`CL_DEVICE_VENDOR_ID` 0x10DE); on a machine whose only GPU is NVIDIA's, `RERAIL_GPU=opencl` finds no device and says
so.

## Why

NVIDIA's OpenCL compiler (the driver's of 580.95.05, on a GB10) mis-ran the join program: `join_run` faulted (-36)
in most of `setfix::device`'s tests, each alone too. On the same GPU, CUDA runs the same program (65 of 67, the two
capture replays failing as on Metal), and the OpenCL test passes with the compiler's optimization off
(`-cl-opt-disable`). The fault followed the presence of `prog_item`'s code in the kernel, not any item it ran: with
only the copy item's code compiled and no item let run, it faulted; with `prog_item` compiled out, it did not. ptxas
gave `join_run` 255 registers and a stack of 2,432 bytes; a kernel of 16 KB of stack at 512 groups ran there, and
capping the registers (128, 64) did not help. NVIDIA's OpenCL has no sanitizer or core dump that works (the dump hung
the process), so the construct it breaks was not found. It was the second such fault: the emulated SIMD group's
exchange inlined (decision 0731) was the first.

## What went with it

- `Groups::Nvidia` and `UKL_OPENCL_NVIDIA`: warps as SIMD groups by inline PTX, and the opening's warp check.
- `follows_host_addresses` and `UKL_OPENCL_HOST_ADDRESSES`: buffers bound as host addresses on the GB10, and the copy
  kernel (`ukl_copy`) their copies took. An OpenCL reservation now never grows in place.
- The OpenCL driver's setting of NVIDIA's hardware queues (CUDA keeps its own).

The never-inlined exchange of the emulated SIMD group stays: Apple's OpenCL runs with it as tested.
