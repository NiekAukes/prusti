# GPU verification via VerCors: Viper encoding

Prusti encodes a CUDA kernel crate into a normal Viper program and tags the GPU
constructs with Viper annotations. VerCors reads the annotations and rebuilds its own
kernels, launches and barriers. Hand-written reference: [`spike/vadd.vpr`](spike/vadd.vpr).

## Approach

Annotations mark which GPU construct a piece of Viper is; VerCors never has to guess
a construct from the shape of the code. Annotation values are strings only
(`Map[String, Seq[String]]`), so annotations never hold expressions. Expressions stay
real Viper (contracts, arguments, statements).

## Annotations

| Annotation | On | Meaning |
|---|---|---|
| `@gpu_id("gtid")`, `@gpu_id("gsize")` | abstract `function` | its result is the VerCors builtin (`\gtid`, …) |
| `@gpu_kernel("k")` | `method` | code of one thread of kernel `k` |
| `@gpu_launch("k")` | abstract `method` | host-side launch of `k` |
| `@gpu_barrier("b", "requires")` | `exhale P` | barrier `b`, precondition P |
| `@gpu_barrier("b", "ensures")` | `inhale Q` | barrier `b`, postcondition Q |

Later phases: `@gpu_everywhere()` (`context_everywhere`), `@gpu_shared()` (shared
memory), atomics.

## Encoding rules

### Thread ids
Abstract nullary functions, tagged with their builtin. VerCors replaces each call with
the builtin.

```viper
@gpu_id("gsize") function gsize(): Int  ensures result >= 0
@gpu_id("gtid")  function gtid(): Int   ensures 0 <= result && result < gsize()
```

- A Viper function is deterministic, so `gtid()` is one value within one thread's
  proof: exactly the per-thread meaning.
- `#[device]` functions call it directly; no ids are passed as arguments.
- The Rust stand-ins in the `cuda_device` model must be `#[pure] #[trusted]`. A
  non-pure `#[trusted]` fn becomes a Viper *method*: unusable in specs, and two calls
  are not provably equal.

### Kernel
A method verified for one arbitrary thread. Untagged `requires`/`ensures` are the
thread-level contract.

```viper
@gpu_kernel("vadd")
method vadd(a: Ref, b: Ref, c: Ref)
  requires gtid() < s_Slice_len(c) ==> acc(p_Int_i32(s_Slice_index_ref(c, gtid())))
  ...
```

`DisjointSlice<T>` arguments map to the element predicate of the thread's own index,
`acc(p_Int_i32(s_Slice_index_ref(c, gtid())))`: the type gives the disjointness that
CUDA code must state by hand.

### Slices
Same shape as the v2 encoder's output, without generics (no `Type` arguments, no
`p_Param`, `Int` for `s_UInt_usize`/`s_Int_i32`):

| v2 item | Meaning |
|---|---|
| `p_Slice(self)` | abstract predicate: the whole slice at `self` (what the host holds) |
| `s_Slice_index_ref(self, i)` | address of element `i` |
| `p_Int_i32(r)` | element predicate (`acc(r.p_Int_i32_val)`) |
| `p_Int_i32_snap(r)`, `p_Slice_snap(self)` + `s_Slice_index(s, i)` | values |
| `p_Int_i32_assign(r, v)` | write: v2 exhales the element, then calls this |
| `s_Slice_len(self)` | length (in v2 the metadata of the fat reference) |

A kernel thread holds only element predicates (the state after v2's
`p_Slice_unfold_index`); the host holds `p_Slice`. No quantified permissions are
needed, so no injectivity axioms.

### Launch
A bare abstract method without a contract. VerCors derives the kernel-level
obligations from the kernel itself. Arguments: the thread count `n`, then the kernel's
arguments in order.

```viper
@gpu_launch("vadd")
method launch_vadd(n: Int, a: Ref, b: Ref, c: Ref)
```

Because the stub promises nothing, Silicon cannot prove anything about host code
after a launch; only VerCors can.

The host call `module.vadd(&stream, cfg, args..)` encodes as `launch_vadd(n, args..)`,
with `n` taken from `cfg` (give `LaunchConfig` a pure `num_threads()`).

Not a loop over the kernel: a loop cannot express barriers, and recognising "this loop
is a launch" from its shape is fragile.

### Barrier
One tag per statement, paired by the barrier id:

```viper
@gpu_barrier("b0", "requires")
exhale acc(p_Int_i32(s_Slice_index_ref(c, i)))
@gpu_barrier("b0", "ensures")
inhale acc(p_Int_i32(s_Slice_index_ref(c, (i + 1) % n)), 1/2)
```

Silicon sees only the thread's own view and trusts the barrier. VerCors checks that the
preconditions of all threads together imply their postconditions.

Do not tag a `{ exhale P; inhale Q }` block: the printer flattens the block and keeps
the tag only on the first statement, so the `inhale` is lost.

## Rust surface syntax

```rust
#[cuda_module]
mod kernels {
    #[kernel]
    #[requires(c.len() == a.len())]              // thread-level contract
    #[ensures(...)]
    pub fn vadd(a: &[f32], b: &[f32], mut c: DisjointSlice<f32>) {
        let i = thread::index_1d();              // #[pure] #[trusted] -> @gpu_id
        ...
        sync_threads!(requires P, ensures Q);    // phase 2 -> @gpu_barrier
    }
}
```

## Implementation steps

0. **Spike** (done): `spike/vadd.vpr`, see results below.
1. **sylar** (done): under `cfg(prusti)`, keep kernels instead of erasing them; turn
   `#[kernel]` into a Prusti marker. This also stops kernel specs being dropped.
   Make the id functions `#[pure] #[trusted]`. See "Step 1: sylar in Prusti mode".
2. **VIR + prusti-viper** (done): optional annotations on methods, functions and
   statements (`vir::Annotations`, `vcx.mk_annotation(key, values)`, `.annotated(..)`);
   lowered with `AstFactory::info`, which builds an `AnnotationInfo` and supports
   multi-value tags (`"b0", "requires"`). On statements only `inhale`/`exhale` keep
   their tags (a `debug_assert` catches others). Not yet tested end-to-end: nothing
   emits a tag until step 3.
3. **Encoder**: tag kernels and id functions; emit a bare `launch_k` stub per kernel
   and redirect host calls to it. Test: vadd.
4. **Barriers**: `sync_threads!` (spec closure plus a marker call, like
   `body_invariant!`) encoded as the tagged exhale/inhale pair.
5. **Later**: shared memory, atomics, `context_everywhere`.

## Spike results

Run with the Silicon bundled in `viper_tools/backends/viperserver.jar`:

```bash
java -Xss128m -cp viper_tools/backends/viperserver.jar viper.silicon.SiliconRunner \
  --z3Exe viper_tools/z3/bin/z3 sylar/spike/vadd.vpr
```

| Check | Result |
|---|---|
| Silicon verifies `vadd` and `rotate` | yes |
| Silicon verifies the assertion in `host` after the launch | no, as expected: the stub has no contract; VerCors must prove it |
| Tags survive parsing and printing (`--printTranslatedProgram`) on functions, methods, statements; multi-value tags | yes |
| Tag on a `{ }` block survives printing | **no**: hence one tag per statement |

## Step 1: sylar in Prusti mode

What the macros and models do under `cfg(prusti)`:

| Item | Prusti mode |
|---|---|
| `#[kernel]` | keeps the fn, adds `#[prusti::gpu_kernel]` (the marker step 3 reads with `has_prusti_attr`); arguments such as `launch_context` are dropped |
| `#[device]`, `#[constant]`, `#[launch_bounds]`, ... | item unchanged |
| `#[cuda_module] mod m` | keeps every item, adds `#[trusted]` `m::load` and one launcher per kernel on `m::LoadedModule` (`(stream, cfg, args..)`, all generic) |
| `thread::index_1d()` | `#[pure] #[trusted]`, returns `ThreadIndex` (Viper function, future `@gpu_id("gtid")`) |
| `ThreadIndex::get()` | `#[pure]`, not trusted (body `self.0`) |
| `DisjointSlice::len()` | `#[pure] #[trusted]` |
| `DisjointSlice::get_mut(idx)` | `#[trusted]`, `ensures matches!(result, Some(_)) ==> idx.get() < old(self.len())` |

The `prusti::` attribute namespace needs no dependency: the Prusti driver registers the
`prusti` tool for every crate it compiles. Specs on a kernel survive in either order
(`#[requires] #[kernel]` and `#[kernel] #[requires]`).

Decisions:
- **No lifetimes in the model**: the real `DisjointSlice<'a, T, I>` and
  `ThreadIndex<'kernel, I>` lose their lifetimes. Kernels writing `DisjointSlice<f32>`
  compile unchanged; code naming the lifetime does not compile in Prusti mode.
- **`get_mut` has a bounds contract**: without it vecadd fails on `a[idx_raw]`. It
  speaks only about the result; the permission to the element comes with step 3.
- **`matches!` instead of `is_some()`**: this branch has no pure spec for
  `Option::is_some`.
- **`DisjointSlice<T, I = ()>`** keeps its second parameter and `thread::Runtime2DIndex`,
  so 2-D kernel signatures still resolve; only the 1-D `get_mut` exists.

Example `examples/vadd`: cuda-oxide's vecadd kernel unchanged plus a `#[requires]`;
the host side is cut down to the launch sequence. Its `Prusti.toml` sets
`no_verify_deps = true`: dependencies are compiled by Prusti (their specs are exported)
but not verified. Without it Prusti verifies the `sylar-macros` proc-macro, which takes
many minutes.

```bash
cd sylar/examples/vadd
PRUSTI_DUMP_VIPER_PROGRAM=true ../../../target/debug/cargo-prusti
# dump: sylar/target/verify/log/viper_program/program-check.vpr
```

| Check | Result |
|---|---|
| vadd verifies (~30 s) | yes |
| Without the `#[requires]`: "index may be out of bounds" at `a[idx_raw]` | yes |
| Dump has method `vecadd` with its contract, functions `index_1d` and `ThreadIndex::get` | yes |
| `thread::index_1d().get() == thread::index_1d().get()` provable | yes |
| Non-Prusti build of the example (real cuda-oxide crates) | not tried |

## Open points and limits

- **VerCors import untested**: VerCors needs a Silver→COL importer, either from the
  printed `.vpr` text or from the Silver `Program` object on the JVM.
- **VerCors builtins**: check whether `\ltid` and the other block-local ids exist
  next to `\gtid` before fixing the `@gpu_id` values.
- **Launch dimensions**: the stub passes a single thread count `n`. For a 2-D/3-D grid,
  or separate block and thread counts, extend the leading arguments and fix the order
  together with the VerCors importer.
- **Silicon alone is not enough**: barriers and host code after a launch are only
  checked by VerCors.
- **Whole slice vs elements**: the host holds `p_Slice(c)`, a thread holds
  `p_Int_i32(s_Slice_index_ref(c, t))`. VerCors must know that `p_Slice(c)` is the
  element predicates of all indices (v2's `p_Slice_unfold_index`/`p_Slice_fold_index`
  per index), and how `s_Slice_index(p_Slice_snap(c), i)` relates to
  `p_Int_i32_snap(s_Slice_index_ref(c, i))`.
- **Generics dropped**: real v2 output carries `Type` arguments, `p_Param` and
  `make_generic`/`make_concrete` wrappers around every element; the importer must
  either strip or understand them.
- **Kernel holds the whole `DisjointSlice`**: after step 1 the `vecadd` method
  requires `acc(p_..DisjointSlice(c))`; step 3 must replace it with the thread's
  element predicate.
- **Launcher stubs accept anything**: every argument is generic, and they copy the
  kernel's `unsafe`-ness, while real cuda-oxide launchers are `unsafe fn` (hence an
  "unnecessary `unsafe`" warning in the example). Step 3 replaces them with
  `launch_k`.
- Not tested: annotations on formal arguments or on individual `requires` clauses
  (not needed by this design).
