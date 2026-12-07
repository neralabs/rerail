// A resident tape read in place, in UKL (decision 0440 step C: every backend's kernels include it) (PIAT §20.5; decisions 0032, 0289 §4, 0293): a batch binds its documents' blocks (`UKL_BLOCKS8`, decision 0749) and a
// table of its documents (`DocView`, the one view of `rerail_clif::view`, its MSL made by
// `residency::slabs::msl` with every field's offset asserted); each document's tape, codes and line starts are read
// from its first byte, a reference (`at`, `at_high`), and its source at its own reference (`source`, `source_high`),
// each resolved against the blocks the launch bound (`ukl_block`, in registers): a view holds no address. The tape is read where it lies, format 16's arrays (a 16z tape is laid out as format 16 where it is
// placed): nothing per node is derived beside it. A parent is a search back over the siblings' slots, a child or
// sibling a hop over a subtree. Node indices here are document-local; a batch's numbering is
// `doc.node_base + local`. NONE is u32's max.
// source_base, line_base: the document's place in the batch's numbering of source bytes and lines.
// Widths are the slots', gaps' and lengths' at bits 0, 4, 8, the checkpoints' at 12, the side lists' values' at 16, 20, 24, 28; columns: codes,
// slots, gaps, lengths, checkpoints; side, parts: each side list and its part starts.
// `tape::resident::DeviceCode`: flags are named, extra<<1, missing<<2, error<<3.
// Written in UKL's portable subset: the reads, `<ukl/reads/tape.h>` or `tape_z.h`, are included before it (by
// `<ukl/tape_view.h>`, which includes it; a test with reads of its own, after them); a SIMD group's helpers take the
// lane, as UKL's do.
#pragma once

#include <ukl/simd.h>
#include <ukl/blocks.h>
typedef struct DeviceCode{uint16_t kind,field;uint8_t flags,classCount;uint16_t reserved;uint16_t classes[8];} DeviceCode;
UKL_STATIC_ASSERT(sizeof(DeviceCode)==24u,"the code layout");
#define TAPE_NONE 0xffffffffu
// The batch as its reads take it (decision 0749): the blocks a launch bound (`UKL_BLOCKS8`, `UKL_BLOCKS3`) and the
// batch's 16z cache's first byte (`zc`), the kernel's own, in registers, never in memory a buffer holds.
typedef struct TapeBatch{UklBlocks8 b;UKL_GLOBAL const uint8_t* zc;} TapeBatch;
typedef UKL_PRIVATE const TapeBatch* TapeBlocks;
// The batch's block (its `docs`) holds its `n` documents' views, then its 16z cache, 64-aligned: the cache's offset
// there, a function of `n` (`slabs::cache_at`), so no view names the cache (decision 0749, step 3'd).
UKL_INLINE uint64_t tape_cache_at(uint32_t n){return ((uint64_t)n*(uint64_t)sizeof(DocView)+63ul)&~(uint64_t)63ul;}
UKL_INLINE TapeBatch tape_batch(UklBlocks8 b,UKL_GLOBAL const DocView* docs,uint32_t n){TapeBatch x;x.b=b;x.zc=(UKL_GLOBAL const uint8_t*)docs+tape_cache_at(n);return x;}
// A document as its reads take it: its first byte (`t`: its block, `at_high` its descriptor, as the launch bound it,
// and its offset there, `at`), the batch's 16z cache (`zc`) and its view (`d`). Made once by `tape_doc` where a kernel
// takes the document, and passed to each read: a read never looks up its document's block.
typedef struct TapeDoc{UKL_GLOBAL const uint8_t* t;UKL_GLOBAL const uint8_t* zc;DocView d;} TapeDoc;
// Document `d`'s first byte, resolved against the blocks the launch bound: the one lookup of its block. A kernel
// whose phases part a function by barriers keeps a document as this and its view (`phase_parents`).
UKL_INLINE UKL_GLOBAL const uint8_t* tape_doc_at(TapeBlocks chunk,DocView d){UKL_GLOBAL const uint8_t* b=(UKL_GLOBAL const uint8_t*)ukl_block8_in(&chunk->b,d.at_high);return b!=(UKL_GLOBAL const uint8_t*)0?b+d.at:b;}
// Document `d` of the batch, resolved (`tape_doc_at`).
UKL_INLINE TapeDoc tape_doc(TapeBlocks chunk,DocView d){TapeDoc x;x.t=tape_doc_at(chunk,d);x.zc=chunk->zc;x.d=d;return x;}
// The document of a batch's global node `node`, of `count` views in node order: its number, and its view.
UKL_INLINE uint32_t doc_index(UKL_GLOBAL const DocView* docs,uint32_t count,uint32_t node){uint32_t first=0u,last=count;while(last-first>1u){uint32_t middle=first+((last-first)>>1);if(docs[middle].node_base<=node)first=middle;else last=middle;}return first;}
UKL_INLINE DocView doc_of(UKL_GLOBAL const DocView* docs,uint32_t count,uint32_t node){return docs[doc_index(docs,count,node)];}

// ---- the reads (decision 0310): `<ukl/reads/tape.h>`, the tape's reads in CLIF written by hand (0524), which the CPU's
// JIT and the tape crate read through too; each takes the document resolved (`tape_doc`): its first byte and its view.
#define TAPE_VIEW(T) (CLIF_VIEW_SPACE const uint32_t*)&(T).d
UKL_SHARED uint32_t tape_size(TapeDoc t,uint32_t i){return clif_tape_size(t.t,TAPE_VIEW(t),t.zc,i);}
// The node's code's number in its document's (format 16: its language's) table.
UKL_SHARED uint32_t tape_number(TapeDoc t,uint32_t i){return clif_tape_number(t.t,TAPE_VIEW(t),t.zc,i);}
// The node's code: its language's table, its slab's: `codes` from the document, modulo 2^32 (an i32), so a table before the document is reached too (decision 0336 §7).
UKL_SHARED UKL_GLOBAL const DeviceCode* tape_code(TapeDoc t,uint32_t i){uint32_t n=tape_number(t,i);if(t.d.code_count!=0u&&n>=t.d.code_count)n=0u;return ((UKL_GLOBAL const DeviceCode*)(t.t+(int32_t)t.d.codes))+n;}
UKL_SHARED uint32_t tape_kind(TapeDoc t,uint32_t i){return tape_code(t,i)->kind;}
UKL_SHARED uint32_t tape_field(TapeDoc t,uint32_t i){return tape_code(t,i)->field;}
UKL_SHARED uint32_t tape_flags(TapeDoc t,uint32_t i){return tape_code(t,i)->flags;}
UKL_SHARED bool tape_named(TapeDoc t,uint32_t i){return (tape_flags(t,i)&1u)!=0u;}
UKL_SHARED bool tape_has_class(TapeDoc t,uint32_t i,uint32_t kind){UKL_GLOBAL const DeviceCode* c=tape_code(t,i);uint32_t cc=ukl_min((uint32_t)c->classCount,8u);for(uint32_t k=0u;k<cc;k++){if(c->classes[k]==kind)return true;if(c->classes[k]>kind)return false;}return false;}
UKL_SHARED uint32_t tape_start(TapeDoc t,uint32_t i){return clif_tape_start(t.t,TAPE_VIEW(t),t.zc,i);}
UKL_SHARED uint32_t tape_end(TapeDoc t,uint32_t i){return clif_tape_end(t.t,TAPE_VIEW(t),t.zc,i);}
// The parent: a search back over the siblings' slots.
UKL_SHARED uint32_t tape_parent(TapeDoc t,uint32_t i){return clif_tape_parent(t.t,TAPE_VIEW(t),t.zc,i);}
// The node after `i`'s subtree while it is before `end` (its parent's subtree's end).
UKL_SHARED uint32_t tape_next_in(TapeDoc t,uint32_t i,uint32_t end){return clif_tape_next_in(t.t,TAPE_VIEW(t),t.zc,i,end);}
UKL_SHARED uint32_t tape_end_of(TapeDoc t,uint32_t i){return clif_tape_end_of(t.t,TAPE_VIEW(t),t.zc,i);}
UKL_SHARED uint32_t tape_next(TapeDoc t,uint32_t i){return clif_tape_next(t.t,TAPE_VIEW(t),t.zc,i);}
// The end of a node's siblings (its parent's subtree; 0 at the root): one parent read, a search (CLIF's `parent`), for
// a walk over the siblings by `tape_next_in`. `tape_next` reads the parent at each hop (0457).
UKL_SHARED uint32_t tape_siblings_end(TapeDoc t,uint32_t i){uint32_t p=tape_parent(t,i);return p==TAPE_NONE?0u:tape_end_of(t,p);}
UKL_SHARED uint32_t tape_next_named_in(TapeDoc t,uint32_t i,uint32_t end){uint32_t j=tape_next_in(t,i,end);while(j!=TAPE_NONE&&!tape_named(t,j))j=tape_next_in(t,j,end);return j;}
UKL_SHARED uint32_t tape_next_named(TapeDoc t,uint32_t i){uint32_t p=tape_parent(t,i);if(p==TAPE_NONE)return TAPE_NONE;return tape_next_named_in(t,i,tape_end_of(t,p));}
UKL_SHARED uint32_t tape_first_child(TapeDoc t,uint32_t i){return clif_tape_first_child(t.t,TAPE_VIEW(t),t.zc,i);}
UKL_SHARED uint32_t tape_child_count(TapeDoc t,uint32_t i){return clif_tape_child_count(t.t,TAPE_VIEW(t),t.zc,i);}
UKL_SHARED uint32_t tape_child(TapeDoc t,uint32_t i,uint32_t k){return clif_tape_child(t.t,TAPE_VIEW(t),t.zc,i,k);}
// The source's first byte: its own block's base and its offset there, as the tape's. A lookup of its block: a kernel
// takes it once, where it takes the document (`tape_doc`), not at each byte.
UKL_INLINE UKL_GLOBAL const uint8_t* tape_source(TapeBlocks s,DocView d){UKL_GLOBAL const uint8_t* b=(UKL_GLOBAL const uint8_t*)ukl_block8_in(&s->b,d.source_high);return b!=(UKL_GLOBAL const uint8_t*)0?b+d.source:b;}
// Lines (decision 0336 §6): the tape's newline index. A byte's line (from 0), and a line's first byte,
// document-local.
UKL_SHARED uint32_t tape_line(TapeDoc t,uint32_t at){return clif_tape_line(t.t,TAPE_VIEW(t),t.zc,at);}
UKL_SHARED uint32_t tape_line_start(TapeDoc t,uint32_t line){return clif_tape_line_start(t.t,TAPE_VIEW(t),t.zc,line);}
// A pass's roots (`label_passes::Roots`; decisions 0033, 0293 §10), with no list of them. In
// `roots`: word 0 the batch's file count F, words 1..=F+1 each file's first group of 64 nodes
// (groups start at each document's first node) and the total. A rule at word `at`: its kind (0
// over codes, 1 listed); over codes, a bit per file it runs in (ceil(F/32) words), then its test
// (`code_admits`); listed, its nodes as a row of bits over the batch's nodes. A thread takes a
// pass and a group, finds the group's roots as a 64-bit mask, and walks from each.
#define ROOT_GROUP 64u
UKL_INLINE uint32_t roots_groups(UKL_GLOBAL const uint32_t* roots){return roots[1u+roots[0]];}
UKL_INLINE uint32_t roots_first_group(UKL_GLOBAL const uint32_t* roots,uint32_t file){return roots[1u+file];}
UKL_INLINE uint32_t roots_file_groups(UKL_GLOBAL const uint32_t* roots,uint32_t file){return roots[2u+file]-roots[1u+file];}
// The file holding the batch's group `group`.
UKL_INLINE uint32_t roots_file(UKL_GLOBAL const uint32_t* roots,uint32_t group){uint32_t low=0u,high=roots[0];while(high-low>1u){uint32_t middle=low+((high-low)>>1);if(roots[1u+middle]<=group)low=middle;else high=middle;}return low;}
// Whether a code passes a rule over codes: {kind count or NONE, kinds, test count, tests (op << 16 | argument)}.
UKL_INLINE bool code_admits(UKL_GLOBAL const uint32_t* rule,UKL_GLOBAL const DeviceCode* code){
 uint32_t kinds=rule[0],at=1u;
 if(kinds!=0xffffffffu){bool found=false;for(uint32_t k=0u;k<kinds;k++)if(rule[1u+k]==code->kind){found=true;break;}if(!found)return false;at+=kinds;}
 uint32_t cc=ukl_min((uint32_t)code->classCount,8u);
 for(uint32_t k=0u,tests=rule[at];k<tests;k++){
  uint32_t test=rule[at+1u+k],op=test>>16u,arg=test&0xffffu;
  if(op==1u){if(code->kind!=arg)return false;}
  else{bool found=false;for(uint32_t m=0u;m<cc;m++)if(code->classes[m]==arg){found=true;break;}if(!found)return false;}
 }
 return true;
}
// The kind a presence records for a node of kind `kind`: an ERROR node's (0xffff) is ERROR_CODE (0), the tape's folded
// code (decision 0434 §4; the host's `tape::presence_kind`).
UKL_INLINE uint32_t presence_kind(uint32_t kind){return kind==0xffffu?0u:kind;}
// Whether block `block` of document `d` (its nodes 1024*block ..) may hold a node a rule over codes admits, by the
// tape's presence in its home (decision 0434 §4, step 6), read where it lies by `tape_has_kind`, the read the host's
// planners and walks make too (`Roots::may_in`): one of its kinds, and each kind its tests name. A tape that holds no
// presence admits every block.
UKL_INLINE bool rule_may_in(TapeDoc t,UKL_GLOBAL const uint32_t* rule,uint32_t block){
 uint32_t kinds=rule[0],at=1u;
 if(kinds!=0xffffffffu){bool any=false;for(uint32_t k=0u;k<kinds&&!any;k++)any=clif_tape_has_kind(t.t,TAPE_VIEW(t),t.zc,block,presence_kind(rule[1u+k]))!=0u;if(!any)return false;at+=kinds;}
 for(uint32_t k=0u,tests=rule[at];k<tests;k++){uint32_t test=rule[at+1u+k];if((test>>16u)==1u&&clif_tape_has_kind(t.t,TAPE_VIEW(t),t.zc,block,presence_kind(test&0xffffu))==0u)return false;}
 return true;
}
// A row of bits over the batch's nodes, the 64 from batch node `b`.
UKL_INLINE uint64_t root_row(UKL_GLOBAL const uint32_t* row,uint32_t b){
 uint32_t w=b/32u,sh=b%32u;uint64_t mask=(uint64_t)row[w]|((uint64_t)row[w+1u]<<32u);
 return sh!=0u?(mask>>sh)|((uint64_t)row[w+2u]<<(64u-sh)):mask;
}
// The roots of the rule at `at` among document `d`'s nodes 64*group + lo .. 64*group + hi (file `file` of the batch),
// as bits of the group's 64. A rule over codes with an anchor (kind 2, decision 0365): its row (set by
// `label_phase`) and the rule without it.
// The roots among the group's nodes whose bits `among` holds: a rule over codes reads only those nodes' codes.
UKL_INLINE uint64_t root_mask_among(TapeDoc t,UKL_GLOBAL const uint32_t* roots,uint32_t at,uint32_t file,uint32_t group,uint64_t among){
 DocView d=t.d;uint32_t from=group*ROOT_GROUP;if(from>=d.nodes)return 0ul;
 uint32_t count=ukl_min(ROOT_GROUP,d.nodes-from);
 uint64_t keep=among&(count==64u?~0ul:((1ul<<count)-1ul));if(keep==0ul)return 0ul;
 uint64_t mask=0ul,anchor=~0ul;
 if(roots[at]==2u){anchor=root_row(roots+at+2u,d.node_base+from)&keep;if(anchor==0ul)return 0ul;at+=roots[at+1u];}
 if(roots[at]!=0u){
  mask=root_row(roots+at+1u,d.node_base+from);
 }else{
  uint32_t files=roots[0];
  if(((roots[at+1u+file/32u]>>(file%32u))&1u)==0u)return 0ul;
  UKL_GLOBAL const uint32_t* rule=roots+at+1u+(files+31u)/32u;
  // A block whose presence rules the rule out has none of its codes read (a group lies in one block).
  if(!rule_may_in(t,rule,from/1024u))return 0ul;
  for(uint64_t rest=keep&anchor;rest!=0ul;rest&=rest-1ul){uint32_t k=ukl_ctz64(rest);if(code_admits(rule,tape_code(t,from+k)))mask|=1ul<<k;}
 }
 mask&=anchor;
 return mask&keep;
}
UKL_INLINE uint64_t root_mask_in(TapeDoc t,UKL_GLOBAL const uint32_t* roots,uint32_t at,uint32_t file,uint32_t group,uint32_t lo,uint32_t hi){
 hi=ukl_min(hi,ROOT_GROUP);if(lo>=hi)return 0ul;
 return root_mask_among(t,roots,at,file,group,hi-lo==64u?~0ul:(((1ul<<(hi-lo))-1ul)<<lo));
}
// Whether document `d`'s node `node` (file `file` of the batch) is a root of the rule at `at`: one node of
// `root_mask_in`'s test, an anchored rule's (kind 2, decision 0365) within its anchor's row.
UKL_INLINE bool root_admits(TapeDoc t,UKL_GLOBAL const uint32_t* roots,uint32_t at,uint32_t file,uint32_t node){
 DocView d=t.d;
 if(roots[at]==2u){UKL_GLOBAL const uint32_t* row=roots+at+2u;uint32_t b=d.node_base+node;if(((row[b/32u]>>(b%32u))&1u)==0u)return false;at+=roots[at+1u];}
 if(roots[at]!=0u){UKL_GLOBAL const uint32_t* row=roots+at+1u;uint32_t b=d.node_base+node;return ((row[b/32u]>>(b%32u))&1u)!=0u;}
 uint32_t files=roots[0];
 if(((roots[at+1u+file/32u]>>(file%32u))&1u)==0u)return false;
 return code_admits(roots+at+1u+(files+31u)/32u,tape_code(t,node));
}
// The roots among all the group's nodes.
UKL_INLINE uint64_t root_mask(TapeDoc t,UKL_GLOBAL const uint32_t* roots,uint32_t at,uint32_t file,uint32_t group){return root_mask_in(t,roots,at,file,group,0u,ROOT_GROUP);}
// The lowest set bit of a mask.
UKL_INLINE uint32_t root_ctz(uint64_t m){uint32_t low=(uint32_t)m;return low!=0u?ukl_ctz32(low):32u+ukl_ctz32((uint32_t)(m>>32u));}
// Each root of a mask, document-local: `ROOTS_EACH(mask, group, local) { ... }`. One loop over the
// mask (a fixed two-trip loop over its halves was unrolled, the body compiled twice).
#define ROOTS_EACH(MASK,GROUP,LOCAL) for(uint64_t rootBits=(MASK);rootBits!=0ul;rootBits&=rootBits-1ul)for(uint32_t LOCAL=(GROUP)*ROOT_GROUP+root_ctz(rootBits),rootOnce=0u;rootOnce==0u;rootOnce=1u)
// A SIMD group's roots, spread over its lanes (decision 0293 §10, work queue Q60). Each lane makes its own mask (a
// micro walk's lane its share of its group's nodes, `root_mask_in`; a pattern's lane its own group's);
// the SIMD group then numbers all its lanes' roots (lane order, then bit order), and round `r` gives lane `l` root
// `32r + l`. The roots are as dense over the lanes as a list of them would be, and nothing lists
// them: a thread looping over its group's roots ran up to 64 walks one after another, and a SIMD group lasted as long
// as its longest lane's sum. Every lane of the SIMD group calls these together (they shuffle); a lane past the
// items holds an empty mask, and only lanes past the grid's end are missing (`active` counts the others).
typedef struct SimdRoots { uint32_t prefix,total,active; } SimdRoots;
UKL_INLINE SimdRoots simd_roots(uint64_t mask,uint32_t lane __UKL_PARAMS){
 uint32_t n=ukl_popcount64(mask);
 SimdRoots r;r.prefix=ukl_sg_exclusive_sum(n,lane __UKL_ARGS);r.total=ukl_sg_sum(n __UKL_ARGS);r.active=ukl_sg_sum(1u __UKL_ARGS);return r;
}
// The lane whose mask holds root `i` of the SIMD group: the last lane whose prefix is at or below `i`, by halving.
UKL_INLINE uint32_t simd_root_lane(SimdRoots r,uint32_t i __UKL_PARAMS){
 uint32_t lane=0u;
 for(uint32_t step=UKL_SIMD_WIDTH/2u;step>0u;step>>=1u){uint32_t p=ukl_sg_shuffle(r.prefix,lane+step __UKL_ARGS);if(lane+step<r.active&&p<=i)lane+=step;}
 return lane;
}
// The `j`-th set bit of a word (j below its count), by halving.
UKL_INLINE uint32_t word_nth(uint32_t w,uint32_t j){
 uint32_t at=0u;
 for(uint32_t span=16u;span>0u;span>>=1u){uint32_t m=(1u<<span)-1u,low=ukl_popcount32(w&m);if(j>=low){j-=low;w>>=span;at+=span;}else w&=m;}
 return at;
}
// The `j`-th set bit of a mask given as its halves.
UKL_INLINE uint32_t mask_nth(uint32_t lo,uint32_t hi,uint32_t j){uint32_t c=ukl_popcount32(lo);return j<c?word_nth(lo,j):32u+word_nth(hi,j-c);}
