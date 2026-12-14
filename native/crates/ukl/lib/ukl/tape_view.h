// The device's tape view (decision 0032), which the label and pattern kernels read: the document table's entry
// (`DocView`, `<ukl/reads/doc_view.h>`), the batch's tape format as the program's specialization constant
// (`tape_format`: Metal's function constant 0, a define elsewhere; 0 for a mixed batch), the reads written once in CLIF,
// then the device's tape helpers (`<ukl/body/device_tape.h>`). Each kernel file that reads tapes includes it.
//
// The reads are format 16's (`<ukl/reads/tape.h>`), or 16z's too, through the batch's cache (`<ukl/reads/tape_z.h>`,
// decision 0353 step 4b), for a batch of 16z or of mixed formats: the loader defines `UKL_TAPE_READS_Z` then. It defines
// `clif_view` before it too, so that each view load of the format field reads `tape_format` (decision 0576): a batch of
// one format runs reads without the other format's branches. Without it a view's format is read from the view
// (`<ukl/clif.h>`).
#pragma once
#include <ukl/reads/doc_view.h>
// Off Metal the constant is the define a program is compiled with (`UKL_CONSTANT_0`); a source compiled without one
// is a mixed batch's (0: each view's format read from the view).
#if !defined(UKL_METAL) && !defined(UKL_CONSTANT_0)
#define UKL_CONSTANT_0 0u
#endif
UKL_CONSTANT_U32(tape_format)
#if defined(UKL_TAPE_READS_Z)
#include <ukl/reads/tape_z.h>
#else
#include <ukl/reads/tape.h>
#endif
#include <ukl/body/device_tape.h>
