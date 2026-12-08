## 0.7.1 (2026-12-08)

### 🩹 Fixes

- `geospec` depends on `zod` `^4.1.0` instead of exactly `4.6.7`, so a consumer on Zod 4.1.0 or later can share its copy instead of always installing a second under `geospec`. Zod stays internal: it validates diagnostics and the command exporter's protocol 1 reply, and no Zod schema or type is part of the public API. ([#158](https://github.com/taucad/geospec/pull/158))

  The engine moves to serde_json 1.0.157 and serde 1.0.229 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650. The rational-plate checker's source definition binds those archives, so `toSatisfyRationalPlate` records a new `verifierSourceHash`; `BREAKING_CHANGES.md` has the migration.

### ❤️ Thank You

- Richard Fontein @rifont

## 0.7.0 (2026-12-02)

### 🚀 Features

- The exact bounding box now covers solids whose faces have tolerance gaps: edges that meet at a vertex within its tolerance while their 2D curves do not. The facts still refuse such a face with `tolerance-gap`. The box takes the face with each gap closed by its straight join, and checks each join and each exact joint per axis against the cube of side twice the vertex's tolerance about the vertex. A join or joint that leaves its cube, has no vertex or has no bound refuses `tolerance-gap`, and an open join refuses `open-trim-loop`. ([#139](https://github.com/taucad/geospec/pull/139))

  A join across the period of a cylinder or a cone stands for its one image within the vertex's cube. The box reports its gap faces, its gap bound and its wrapped joins, and its tolerant box grows by the gap bound. Other boxes are unchanged bit for bit.

- The exact bounding box now covers more faces whose trims leave their surface's domain. With the kernel's tolerance given, a trim may leave a B-spline net's domain, or pass a sphere's pole, by up to 1e-3 of the domain's width, where the limit was 1e-6, on a face whose kernel extrapolates the surface. Such a face refuses `trim-outside-domain` when the extrapolation widening exceeds the body's tolerance or the extrapolated weights cannot be shown positive, and its sides refine only to the larger of the target width and the widening. ([#140](https://github.com/taucad/geospec/pull/140))

  A face whose trims stay within 1e-6 of the domain gets the same box as before, with or without the kernel's tolerance. Without the tolerance, and on a face whose kernel evaluates a periodic net, the limit stays 1e-6.

- `GeoSpecFactProvenanceMethod` gains `'bracket'`, the provenance of a bounding box the facts layer brackets under numeric profile `geospec-demand-v7`, which stays declared and refused until it ships. Under the served `geospec-demand-v6`, `toHaveBoundingBox` is unchanged: it reports the `AddOptimal` box with its legacy record, and no bracket is computed. ([#144](https://github.com/taucad/geospec/pull/144))

  Under `geospec-demand-v7`, a STEP subject whose every solid the facts layer boxes to its target, a bracket no wider than 1e-7 of the solid's largest box side, reports each side's midpoint between a value a point of the subject attains and a value no point of its definition exceeds, with `bracket` provenance and a bound, and the interval rule decides its claims.

  The bracket bounds the definition, not the kernel's geometry, which can lie outside it by up to `fileTolerance`, plus the gap bound on a solid with a bridged tolerance gap; `fileTolerance` excludes that gap bound, and only `witnesses.bracket.outerTolerant` covers it. Measured sides differ from the `AddOptimal` ones, usually in the last digits and by up to 0.56 model units on the measured corpus. A larger shift is not always `AddOptimal`'s error: of the 19 measured files where `AddOptimal` lies beyond the outer side by more than the bracket's target, OCCT's own sampled geometry lies past it by as much on 4, within `fileTolerance`.

  A claim whose tolerance the bound straddles refuses with `GEOSPEC_ACCURACY_INSUFFICIENT`, and so does a comparator claim whose limit lies within the bound of the measured value, a limit equal to it included.

  The evidence adds `witnesses.bracket`, with the inner and outer boxes and `outerTolerant`. A subject with geometry outside its solids, a solid the facts layer refuses, or a solid whose bracket stays wider than its target (`bracket-too-wide`, with the width or, when refinement stopped early, a lower bound on it) keeps the `AddOptimal` box and its legacy record and reports why in `witnesses.bracketRefusal`; a refused bracket is never stored. Solids are boxed in order and the first that refuses stops the bracket.

- A warm `geospec run` no longer parses a STEP file whose claims are all answered from the facts store. The `geospec-facts-v1` family keeps one admission record per STEP source, keyed by its bytes' SHA-256 and length, the connector profile and the builds: the length unit, the occurrence count, surfaceless faces and schema gaps OCCT read. A z-up load with a stored record takes its subject identity from it, keeps a copy of the bytes and opens the document only when a claim needs the shape. Reports are byte-identical to a run without a store apart from `durationMs`, the per-run `loadId` nonce and `bundleSha256`. ([#149](https://github.com/taucad/geospec/pull/149))

  Loading a model no longer compares its bytes with each retained model one byte at a time through a callback, which cost about 330 ms per load of a 31 MB file. On the 313-file Mac pairing set on Linux with three workers, a warm run takes 7.6 s against 42.5 s before both changes.

  The bin keeps each project's file durations beside the facts store and starts the files that took longest first, so one long model no longer runs alone at the end of a run. `createGeoSpecNodePoolRunner` takes the table as `timings` and never splits a file across workers with it. Nothing is recorded unless a worker opened a facts store, `--bail` keeps declared order, and the order changes nothing in the report.

  `defaultGeoSpecSubjectRetention` keeps 64 models per worker instead of 24, and a retaining worker raises its engine's `maxRetainedSubjects` to make room for them. `createNodeGeoSpecEngine` takes `limits` for the native addon. A kept model whose facts were measured holds its parsed document, about two to five times its file size.

  `toBeValidBrep` on a STEP compound of separate solids analyzes each solid at most once. Before, a compound with an invalid solid was analyzed up to three times: by solid definition, by placed solid, then as a whole to count the invalid solids. The count now comes from the placed solids themselves. On "2277 RGB Matrix" (57 MB, one invalid solid of 57) the validity test took 29.9 s against 89.4 s on Linux. Validity facts, reasons, `invalidSolidCount`, verdicts and refusals are unchanged on the 415-file union set at one, two and four permits.

- `geospec/vitest` now runs on Vitest 5: the optional `vitest` peer is `^5.0.0` instead of `^4.1.11`, so npm installs `geospec` beside Vitest 5 without `ERESOLVE`. Vitest 4 is no longer supported. Vitest 5 declares its `Matchers` interface as `Matchers<R, T>` where Vitest 4 declared `Matchers<T>`, and the matcher typings `geospec/vitest` adds must repeat the host's type parameters exactly, so one published declaration cannot type both lines. Stay on `geospec` 0.6 to keep Vitest 4. ([#156](https://github.com/taucad/geospec/pull/156))

  Matcher behaviour is unchanged: each GeoSpec matcher is asynchronous, a failed or refused claim fails the test under both polarities, and an assertion that is not awaited is still settled before the test ends.

- `geospec run --watch` runs once, then again whenever an input changes its bytes (a spec, a file its bundle or a model load read, or any script or model file), on the same worker processes. Each worker keeps up to 24 of the models it loaded, and in a rerun's first round takes back the files it ran before, so a spec-only rerun can skip parsing their models. ([#128](https://github.com/taucad/geospec/pull/128))

  A retained model is keyed by the digest of its bytes: changed bytes are always parsed afresh, and reports equal a fresh run's apart from `durationMs`, the per-run nonce in each `loadId` and `bundleSha256`. A change to the config or a module it imports ends the watch with exit code 1, and Ctrl+C stops the current run without a report.

  `createGeoSpecNodePoolRunner` gains `retention` (`defaultGeoSpecSubjectRetention`: 24 models per worker, none kept while the worker's resident memory is over 2 GiB), off by default; a retaining pool starts workers as its runs need them and replaces a worker that died since the last run. `loadGeoSpecConfig` reports the project files the config imported as `sources`. `setupGeoSpecVitestProject` gains `persistentEngine`, which shares one engine and its retained models across the files one Vitest worker process runs; off by default.

### 🩹 Fixes

- The BRep validity check classifies fewer wire pairs on faces with many holes. The private OCCT build's `BRepCheck_Face` now gives a wire a UV box when one of its edges runs past the period of an untrimmed circle, ellipse or periodic B-spline trim, boxing that edge by the whole closed curve, so hole wires whose boxes are disjoint skip pairwise classification as other wires already did. Validity facts, their reasons, verdicts and refusals are unchanged. ([#132](https://github.com/taucad/geospec/pull/132))
- The exact bounding box now contains the surface on faces whose trims run slightly past a B-spline net's domain. It bounds the net's extrapolation by the blossomed hull of the end span, and at a corner by the hull of both end spans. Before, it used a Lipschitz bound, which could be too small next to a narrow end span or a small end weight. ([#137](https://github.com/taucad/geospec/pull/137))

  A net whose extrapolated weights cannot be shown positive, or a trim whose control hull leaves the domain by more than the tolerance, refuses with `trim-outside-domain`, and a weight below the smallest normal number refuses as `invalid-definition`. Faces whose trims stay inside the domain by more than their rounding keep the same box bit for bit.

- The exact bounding box's widening for trims that run past a B-spline net's domain now also covers the rounding a kernel makes when it evaluates the extension in absolute coordinates. A net far from the origin with a narrow end span could otherwise put OCCT's computed points outside the tolerant box, although the exact surface stayed inside. Boxes on faces that stay inside their domain are unchanged. ([#138](https://github.com/taucad/geospec/pull/138))
- The facts integrator splits more panels where a face's normal passes close to zero. Its length then has a softened kink that a panel's error estimate can miss: on cubic nets, a kink beside a bisection point gave 833 times the area bound, and two close kinks gave 24,823 times. Directions are now compared between neighbouring nodes and next to every panel's ends. Outer integrals on planes, cylinders, spheres and tori whose major radius is at least the minor radius skip these checks. ([#141](https://github.com/taucad/geospec/pull/141))

  On NURBS faces, each inner panel's Bernstein hull of the normal must also keep its direction within 60 degrees. So must each outer panel's on non-rational nets along straight trims, where every node has a direction. Elsewhere, such as along curved trims, two close kinks between nodes can still be missed.

- The facts integrator evaluates NURBS faces faster. Each face keeps the basis functions of recent v nodes in a fixed-size table, reused by the inner integrals that meet a node again, and degrees up to 5 in v evaluate with loops fitted to the degree. The arithmetic and its order are unchanged, so facts and boxes keep their bits. ([#142](https://github.com/taucad/geospec/pull/142))
- The facts integrator checks every outer panel on a NURBS face against the face's normal over the region its inner integrals cover. It builds each knot-span cell's homogeneous Bézier net of the normal and subdivides it with de Casteljau. ([#145](https://github.com/taucad/geospec/pull/145))

  A panel is resolved only where the net's coefficients stay within 60 degrees of one direction along the region's base and trim lines and along the v knot lines between them, and, over every v strip of the rest, either do the same or turn monotonically along v. An unresolved panel counts its whole absolute integral as its error, so it splits while the face's summed error is over the tolerance.

  This covers rational nets, curved trims and outer directions that cancel, where the outer panels had no such check. On cubic probes, two close kinks along a curved trim gave 22,496 times the area bound and now stay within it. So does `z = f(u) + H v^5`, where the outer hull's 1.49 times came from bounding the v integral of the normal rather than its length.

  A cell whose normal net is not finite, or a trim that cannot be bounded over a panel, refuses `non-finite`. A face whose summed error never fits within the panel cap refuses `no-convergence`, as before, and so does a face whose normal nets would hold more than 2^21 coefficients or take more than 2^34 operations to check.

- The facts integrator now bounds round-off terms that it left out of both the value and the bound. Each one gave a face's area outside its bound against an independent quadrature of the exported definition in the 415-file set, or in a constructed face. ([#146](https://github.com/taucad/geospec/pull/146))

  A joint whose ends differ by at most 64 unit round-offs, and a trim interval too short to step that moves that little, now add their closing integral `-F du` to the bound, taken along the joint's own chord. That integral grows with `F`, up to the body's size squared, and not with the face's area. A face of Feather RP2040 USB Case was 1.5e-10 from its closed loop against a bound of 2e-15.

  A joint whose computed ends meet may still be open in the definition by the rounding of those ends. Each joint now adds, around each piece's own computed end, that reach times the largest `|F|` across it, split at every hard u knot line inside the reach and held within the surface's domain. On Pico Case, a plane whose parameters sit near u = -5e5 was 2.4e-12 off against a bound of 9.6e-15. A piece's end rounding comes from the curve's span at that end, so a tiny weight elsewhere no longer makes it unbounded.

  A trim's crossings of the surface's u knot lines are now bisected until the bracket holds adjacent doubles. Across a hard line the integrand jumps, and the crossing's u is known only to its rounding: each hard crossing adds the same reach to the bound. On blackpants a face was 6.4e-15 off against a bound of 2.5e-15.

  Bounds grow by these terms and shrink where panels no longer straddle a knot line. In the 415-file set no body changes between served and refused, values move by at most 0.03 of the new bound, and integration takes about 4% longer.

- Under numeric profile `geospec-demand-v7`, which stays declared and refused until it ships, the volume, surface area, mass and centre of mass of a STEP subject come from the facts layer with a bound. Each fact reports `exact-by-degree` or `adaptive` provenance, and the interval rule decides its claims. Under the served `geospec-demand-v6` these claims are unchanged, byte for byte, and no facts are integrated. ([#147](https://github.com/taucad/geospec/pull/147))

  `fileTolerance` is the solids' largest tolerance. Volume and mass carry it times each solid's area as their gap; the centre of mass carries how far that gap volume can move it, given the solids' reach from the centre. A claim tolerance below the gap, or a comparator whose limit lies within the bound plus the gap of the measured value, refuses with `GEOSPEC_FILE_TOLERANCE_EXCEEDS_CLAIM`.

  A solid with an open shell refuses with `GEOSPEC_SUBJECT_NOT_CLOSED`. A subject the facts layer refuses, or a shape `BRepCheck` finds invalid, refuses with `GEOSPEC_ACCURACY_INSUFFICIENT`, a null bound and `details.factsRefusal`; no other measurement stands in.

- Under numeric profile `geospec-demand-v7`, which stays declared and refused until it ships, a STEP subject's bounded volume, surface area, mass and centre of mass no longer measure OCCT's `BRepGProp` beside the facts layer, so the `witnesses.shadow` field of earlier prereleases is gone. No verdict read it, and it cost about one more mass integration per subject. ([#148](https://github.com/taucad/geospec/pull/148))

  A measured subject's bounded mass facts are kept in the facts store as `boundedMass`, keyed on `geospec-demand-v7`; a refusal is never stored. Each claim that reads them is charged one work unit per integrated face plus its integration panels, the same at every thread count and whether the facts were integrated, retained or stored. Under the served `geospec-demand-v6` nothing changes, byte for byte.

- Check BRep validity per solid in parallel under an execution grant. A native engine with two or more execution permits checks a STEP compound of independent solids one solid at a time on up to four threads, whatever the number of permits. Each distinct solid definition gets its own analyzer with the analyzer's own parallel mode off, and the first failing solid in the shape's order decides, as on one thread. A shape the split cannot divide, a set of solids in which one holds more than a quarter of the faces, and the whole-shape check after a failing solid stay on the calling thread. ([#130](https://github.com/taucad/geospec/pull/130))

  One permit, the default, is unchanged, and fewer than four solids always run serially. Validity facts and their reasons, `maxTolerance`, `invalidSolidCount`, verdicts, refusals and charged work units are the bytes one permit produces. Memory grows with one analyzer working set per thread.

### ❤️ Thank You

- Richard Fontein @rifont

## 0.6.0 (2026-11-06)

### 🚀 Features

- Each volume, surface-area, mass, centre-of-mass and bounding-box result carries `evidence.accuracy`: the fact's `bound`, the `achieved` accuracy, `provenance.method`, the file's `fileTolerance` and the `verdictRule` that decided the claim. A bounding box of a `mesh-buffer-v1` (GSM1) subject omits the record and keeps its earlier evidence. Every fact is `legacy-fixed-order` with `bound: null` and the `legacy` rule, so no claim changes its status or diagnostics. The interval verdict and the refusal codes `GEOSPEC_ACCURACY_INSUFFICIENT`, `GEOSPEC_FILE_TOLERANCE_EXCEEDS_CLAIM` and `GEOSPEC_SUBJECT_NOT_CLOSED` are declared for facts with a bound, which arrive under numeric profile `geospec-demand-v7`; a plan naming that profile is refused until then. ([#122](https://github.com/taucad/geospec/pull/122))

  `toHaveVolume`, `toHaveSurfaceArea` and `toHaveMass` accept `relativeTolerance` beside an equality `value`: the claim uses the larger of `tolerance` and `relativeTolerance × |value|`, and an absent `tolerance` is then zero. A claim with comparators only and a `relativeTolerance` refuses with `GEOSPEC_INVALID_EXPECTATION`. Observations add `facts.hits` and `facts.builds` for retained shape facts. `geospec/engine` exports the `GeoSpecFactAccuracy`, `GeoSpecFactProvenanceMethod`, `GeoSpecAccuracyRefusalCode` and `GeoSpecNumericProfile` types.

- The `geospec` bin runs spec files in worker processes by default: one per CPU core but one, never more than the selected files, each with its own engine and one execution permit. `--workers <n>` sets the count, `--workers` alone or `--workers 0` takes the default, and `--bail` always runs one process. Memory grows with one Node and OCCT working set per process. ([#125](https://github.com/taucad/geospec/pull/125))

  Files are reported in declared order. Between two runs at any worker counts, the report differs only in `durationMs`, the per-run nonce in each `loadId` and `bundleSha256`, as it does between two runs at the same count; watchdog timeouts and out-of-memory exits depend on timing and load at any count. A worker's stdout goes to stderr.

  `createGeoSpecNodePoolRunner` and `createNodeGeoSpecCliHost` gain `isolation: 'process'`; both keep worker threads by default, so embedders such as `tau test` are unchanged. The pool now retires a worker whose process or thread exited, so the remaining workers run the rest of the queue, and fails the shards left when no worker remains.

- Persist completed facts between runs. A native engine with a cache root stores validity, exact shell closure, the bounding box, volume with centre of mass, surface area and topology counts in the `geospec-facts-v1` family, one write-once entry per subject and fact, and reads them back instead of measuring again. `geospec run`, `setupGeoSpecVitestProject` and the pytest plugin open `$XDG_CACHE_HOME/geospec/<engine version>` by default; `GEOSPEC_FACTS_STORE` names another absolute directory, or `off`. That store holds the facts family only: completed overlap and exact-cluster evidence stay in memory for the run, as before. Results are byte-identical with and without the store. ([#127](https://github.com/taucad/geospec/pull/127))

  New public API. `geospec/runner/node` exports `defaultGeoSpecFactsStoreRoot`, `resolveGeoSpecFactsStore`, `geoSpecFactsStoreVariable` and the `GeoSpecFactsStore` type; `createNodeGeoSpecEngine` takes `projectPath` and `factsStore` and returns `factsStore`, the root it opened. The native `CacheOptions` takes `factsOnly`, and Python's `GeoSpecEngine` and native `Engine` take `facts_only`; a cache root given without it serves every family, as before.

  Verdicts, refusals and failures are never stored, and a stored closure charges the work units its measurement charged. The store moves to a sharded layout with a ledger, reads take no lock, and the facts family has its own cap of 65,536 entries; entries in the earlier layout are left in place and miss. Observations add `facts.storeHits` and `facts.storeWrites`.

- Report open edges shared across parts in `toBeWatertight`. Its evidence gains `openEdgesSharedAcrossLabels`, the welded edges left open by two or more parts, and `sharedOpenEdgeLabels`, those parts' base labels, in both evidence profiles. When open edges coincide across parts, the failure suggestion names the other part and `EXT_mesh_manifold`. Verdicts, edge counts, clusters, per-primitive rows and refusals are unchanged. ([#121](https://github.com/taucad/geospec/pull/121))

  The READMEs, the reference and guide pages and the authoring doctrine now state the glTF unit: a node with a mesh is a part, its `TRIANGLES` primitives are that part's surface, separately named nodes are separate parts, and `EXT_mesh_manifold` makes a mesh's primitives one body.

### 🩹 Fixes

- Thread native STEP admission. On native builds, a STEP transfer now completes the translation of independent manifold solids on at most two worker threads while it goes on reading, and releases the STEP reader on a background thread after admission returns. A solid that shares curves or topology with a solid still being completed, and every other kind of shape, is completed on the calling thread; a threaded transfer that cannot reproduce the serial result is read again serially. Set `GEOSPEC_SERIAL_STEP_ADMISSION=1` to keep all admission work on the calling thread. The WASM build and claim evaluation stay single-threaded. Subject hashes, admitted shapes, reports, verdicts, refusals and work charges are unchanged. ([#119](https://github.com/taucad/geospec/pull/119))

### ❤️ Thank You

- Richard Fontein @rifont

## 0.5.1 (2026-11-03)

### 🩹 Fixes

- Accelerate qualified mesh interference with exact zero-material and integer separation certificates while retaining the signed-volume fallback. ([#114](https://github.com/taucad/geospec/pull/114))
- Reduce the exact scalar work in qualified mesh material overlap: short-circuit the exact rational arithmetic identities, solve bounded three-plane vertices and plane-side signs over integers, and reuse each operand's bounded tetrahedron and plane preparation within one call. Exact values, typed refusals, work charges and charge traces are unchanged by these paths. The zero-material certificate now declines an operand whose own primitive partition it would otherwise collapse, and a certificate miss no longer costs the optional charge trace. ([#114](https://github.com/taucad/geospec/pull/114))
- Decide every eligible exact overlap sign in fixed-width arithmetic. The 128-bit stage inside the oriented-volume sign refused on every non-dyadic coordinate set, computing and discarding a determinant per sign. A 448-bit stack stage now decides every input admitted by the combined-span precondition, with arbitrary-precision integers retained as the terminal fallback for callers without it. ([c5c1b93](https://github.com/taucad/geospec/commit/c5c1b93))

  Integrate exact material faces over a common denominator. Each admitted vertex is placed over one common positive denominator, which preserves every plane ordering and difference sign, and the unscaling folds into the division the fan loop already performs. Exact values, typed refusals, work charges and charge traces are unchanged by both paths, and a cell too wide for the width preflight takes the unchanged rational path.

- Speed up cold STEP admission. On native builds, OCCT's own allocation entry points (`Standard::Allocate`, `AllocateOptimal`, `Reallocate` and `Free`) now use a statically linked mimalloc pinned through the `libmimalloc-sys` crate, which shortens shape repair and reader teardown; `malloc` itself is not replaced and Rust and Node allocations are unchanged. Under Node, the WASM build digests large subject bytes with `node:crypto` through the engine's own glue, and falls back to its built-in SHA-256 in browsers. Subject hashes, admitted shapes, reports and verdicts are unchanged. ([#116](https://github.com/taucad/geospec/pull/116))
- Preserve GEOSPEC_INVALID_EXPECTATION from minimumDistance as an invalid-expectation refusal instead of reporting an engine interruption. ([613ba75](https://github.com/taucad/geospec/commit/613ba75))
- Run all native overlap cache regressions and cover mixed decided and undecided interference pairs. ([74805b0](https://github.com/taucad/geospec/commit/74805b0))

### ❤️ Thank You

- Richard Fontein @rifont

## 0.5.0 (2026-10-26)

### 🚀 Features

- `geospec` ships the `geospec` bin. `geospec run` reads the project's `geospec.config.*` (or `--config <path>`): its `include`, `exclude`, `testNamePattern`, `testTimeout` and `bail` apply unless a flag replaces them, and each pool worker imports the config for its `exporters`. `geospec/runner/node` adds `createGeoSpecNodePoolRunner` (with `configPath` and `exporterModules`) and `createNodeGeoSpecEngine`, which runs on the `geospec-engine` native addon when this platform has one and on its WASM build when none is installed; an installed addon that fails to load throws. `geospec/cli` exports `runGeoSpecCli` and `createNodeGeoSpecCliHost` for hosts that wrap the CLI. `geospec` now depends on `geospec-engine`. ([#103](https://github.com/taucad/geospec/pull/103))

  `@taucad/geospec-engine` becomes a compatibility package until it is removed: its bin is renamed `tau-geospec`, so it no longer clashes with `geospec`'s own, and it and `createGeoSpecNativeNodePoolRunner` run `geospec`'s CLI and pool with Tau's default exporter ahead of the config's exporters.

- `geospec/vitest/node` exports `setupGeoSpecVitestProject()`, which reads the project's `geospec.config.*` (exporters and `testTimeout`, with programmatic overrides), builds the model loader and installs the GeoSpec matchers for a Vitest project. The authoring skill says models load through the exporter the host or the project's `geospec.config.ts` supplies, which on Tau projects is Tau's runtime. ([#103](https://github.com/taucad/geospec/pull/103))

  `@taucad/host`'s `test_model` reads the project's `geospec.config.*` and applies its include, exclude, testNamePattern, testTimeout and bail as defaults that an input field replaces; the result's `config` names the file, or reports `GEOSPEC_CONFIG_NOT_APPLIED` once per session. The trust prompt for relayed projects names both `tau.config.*` and `geospec.config.*`.

  `@taucad/mcp`'s `test_model` result schema carries the same optional `config` field, and its description says the config sets defaults.

- `geospec/config` adds `defineConfig`, the `exporters` field and `readGeoSpecConfig`, and drops `cache`, `cacheDirectory`, `subjects` and `GeoSpecTauProjectDescriptor` with the `@taucad/project-core` dependency. `readGeoSpecConfig({ filesystem, projectPath })` reads a config's data fields through the spec VM on any host: a config that imports a package other than `geospec/config` is `not-applied` with reason `unresolved-import`, detected before bundling with no network call. `loadGeoSpecConfig` resolves a config's `geospec/config` import to its own copy when the project has no install. `commandExporter` takes an optional `exportTimeout` and fails an export that runs longer with `GEOSPEC_EXPORTER_FAILED`. ([#103](https://github.com/taucad/geospec/pull/103))
- The compiled GeoSpec engine now comes from npm as `geospec-engine`, published from [taucad/geospec](https://github.com/taucad/geospec), and no longer from the workspace package `@taucad/geospec-engine-native`. ([#103](https://github.com/taucad/geospec/pull/103))

  - `@taucad/geospec-engine` depends on `geospec-engine` and its Node worker pool imports `geospec-engine/node`.
  - `@taucad/host`'s optional GeoSpec peer is `geospec-engine` (`^0.1.0-next.19`); the `test_model` tool is advertised when `geospec-engine/node` resolves.
  - `geospec` documentation points at the `geospec-engine` package.

- Run on `geospec-engine` 0.2.0 and use its host-selected limits. ([#103](https://github.com/taucad/geospec/pull/103))

  - `@taucad/host` constructs its native GeoSpec engine with 1 GiB of analysis memory per subject, so watertight and connected-component claims decide on meshes up to the 4 million triangles the entry admission limit admits. Admission limits stay at the entry profile. The optional `geospec-engine` peer is now `^0.2.0`.
  - `geospec` accepts the `geospec-host-config-v1-…` configuration profile an engine reports when a host selects its limits.
  - `geospec` recognizes the retained-subject refusal by its structured capacity instead of its message, so eviction and re-admission keep working on 0.2.0.
  - A minimum-distance query refused by an analysis or admission limit now returns `analysis-limit` or `resource-limit` instead of an `engine-error` interruption.

- The bundled engine moves to `geospec-engine` 0.4.0. In this version a claim whose expectation has an unknown or malformed field is refused on its own with `GEOSPEC_INVALID_EXPECTATION`, and the other claims in the plan still run. Before, the engine rejected the whole plan with `ProtocolError` `invalid-claim`. The refused claim's diagnostic keeps the former message, and its `details` carry `field` and, when that key occurs once in the payload, its `path`. ([#103](https://github.com/taucad/geospec/pull/103))

  A GeoSpec test whose only undecided claim is such a refusal is `inconclusive`, never passed, so `geospec run` exits 1 and the run is not green. A claim decided false beside it still fails the test. `client.query` returns a malformed query payload as that query's `refused` report instead of rejecting it. Code that caught `invalid-claim` for a malformed payload should read the refused report's first diagnostic instead. A negated query, an unadmitted subject, an out-of-range budget and other plan-level errors still throw `invalid-claim`.

  `test_model` reports such a row with the new failure category `invalid-expectation`, which `@taucad/mcp` advertises and validates in its output schema. The row's suggestion says to correct the expectation to the matcher's documented fields and to keep the assertion. The `geospec-authoring` skill says so.

  `@taucad/host` now asks for the `geospec-engine` peer at `^0.4.0`, the first release that refuses a malformed expectation per claim.

- `geospec` builds, tests and publishes from taucad/geospec, beside the engine it runs. It joins the engine's fixed release group, so every `geospec` version depends exactly on the `geospec-engine` version of the same number and publishes on the same runs. Its public API and CLI are unchanged by the move. The `geospec-authoring` skill bundle under `agent/` keeps its format and is generated in this repository from the package's own declarations, so it carries the package version and the reworded API documentation. ([#103](https://github.com/taucad/geospec/pull/103))
- Add the GeoSpec-native model exporter seam beside the runtime routes: `GeoSpecModelExporter` with declared capabilities, `exporters` on `createModelLoader` and the native model loader (consulted when no runtime is configured), the typed refusals `GEOSPEC_EXPORTER_UNSUPPORTED`, `GEOSPEC_EXPORTER_MISSING`, `GEOSPEC_EXPORTER_FAILED` and `GEOSPEC_EXPORTER_INVALID_ARTIFACT`, and `commandExporter` in the new `geospec/model/node` subpath, which runs any command speaking subprocess protocol 1. ([#103](https://github.com/taucad/geospec/pull/103))
- The bundled engine moves to `geospec-engine` 0.3.0, in which `inspectGeometry`, `analyzeMeshOverlap` and `analyzeBrep` answer `refused` instead of `failed` when the evidence they read is missing or cannot decide: a selector that is unmatched, ambiguous or unsupported on the subject, an inconclusive component partition, an invalid component, a subject with no BRep or a BRep the backend cannot measure. ([#103](https://github.com/taucad/geospec/pull/103))

  Each keeps its diagnostic code, and a refused result carries no `evidence`. A query asserts nothing, so every query now answers `passed` or `refused`; code that branched on `failed` for these queries should branch on `refused` and read the first diagnostic's code. The `client.query` and `evaluateGeoSpecNativeQuery` documentation and the `geospec-authoring` skill say so.

  `@taucad/host` now asks for the `geospec-engine` peer at `^0.3.0`, the first stable release that refuses these queries.

- Add `geospec/runner/node` with `createNodeVmFileSystem` and `resolveUnderRoot`, the Node project filesystem moved from `@taucad/geospec-engine`. `@taucad/geospec-engine/node-filesystem` re-exports it until the package is removed. ([#103](https://github.com/taucad/geospec/pull/103))
- Move the worker pool into `geospec/runner/worker`: `createGeoSpecPoolRunner`, `startGeoSpecPoolWorkerHost` and their option and timing types are exported there, and the pool runs each file through the same `executeGeoSpecFile` step as the serial runner. Remove the forensic timing channel and the matcher wall backstop: the `forensic` and `matcherWallBackstop` run options, config fields and pool messages, the `forensic` runner event and `GeoSpecForensicEvent`, and the `geospec run --forensic` and `--matcher-wall-backstop` flags. A config file that still sets either field is refused as an unsupported field. ([#103](https://github.com/taucad/geospec/pull/103))
- `geospec` depends on no Tau package (D11): it drops `@taucad/runtime` and `@taucad/esbuild` and bundles specs with plain `esbuild`. `runGeoSpecModule`, `readGeoSpecConfig` and the runner options (`GeoSpecRunnerOptions`, the native runner, the pool worker host) take an optional `createModuleVm`; the Node pool runner and `createNodeGeoSpecCliHost` take `moduleVmModule`, the URL of a module whose default export is that factory. ([#103](https://github.com/taucad/geospec/pull/103))

  `geospec/runner` exports the `ModuleVm`, `CreateModuleVm`, `GeoSpecModuleVmModule`, `VmFileSystem`, `VmIssue`, `BundleResult` and `BuiltinModule` types and `createPlainModuleVm`, the default: native esbuild on Node over project files and the GeoSpec builtins. A spec or config that imports an npm package or URL on the default refuses with `BUNDLER_FAILED` naming the specifier, and nothing is fetched; outside Node every bundle refuses until a host injects a VM. Tau's hosts inject Tau's esbuild VM, so a spec run through Tau resolves packages as before.

- Load Tau models through a host exporter instead of a runtime client. The `runtime` model-loader option, `GeoSpecRuntimeClient`, the runtime export-intent helpers and `exportTauProjectArtifact` leave `geospec`; Tau hosts now pass `exporters: [await tauClientExporter({ client })]` from `@taucad/agent-tools/geospec`, which claims the extensions the client's kernels declare. `HostGeoSpecRuntimeClient` in `@taucad/host` now names the Tau runtime surface the exporter uses instead of GeoSpec's client, and `createHostGeoSpecRunner` takes any Tau runtime client. The engine's pool worker exports through the same exporter over its default runtime. ([#103](https://github.com/taucad/geospec/pull/103))
- Report each GeoSpec limit refusal as a typed limit, and a refused load as an inconclusive test instead of a failed one. ([#103](https://github.com/taucad/geospec/pull/103))

  - A `test_model` failure or test row refused by a limit carries `limit`: its `kind` (`capacity` or `budget`), `name`, `declared` and `measured` values in `unit`, the refused `operation` and `subject`, its `source` (`engine` or `host`) and `retry`. The name is the configuration key or fixed ceiling the refusal names (`maxSubjectBytes`, `maxTotalBinaryBytes`, `maxTriangles`, `descriptorBytes`, `workUnitLimit` and the rest) or, for an analysis limit, the evidence the engine names, such as `continuousEvidenceBytes`.
  - `retry` is the `workUnitLimit` value that can still decide the claim, `{ parameter: 'workUnitLimit', value }` for a work budget below the host maximum, set where that claim's budget is set (`test_model` for the run, or its `loadModel` or `expectGeo` option); it is `null` when no argument raises the limit. `@taucad/mcp` advertises and validates `limit` in its `test_model` output schema.
  - The compact `test_model` result of a large run keeps each row's `category` and `limit`.
  - Of the limit rows, only `work-budget` rows name `workUnitLimit`. An admission or analysis limit row says the claim is not decided and that no `test_model` argument raises the limit, and a timeout row no longer points at resource limits. A whole-model claim on a region load, and a region load on a kernel that cannot crop, no longer suggest provisioning more resources or raising `workUnitLimit`.
  - `geospec`: a load the engine or the host refuses to admit (`limit-exceeded`), in a test or in a `describe` body, leaves that test or suite `inconclusive`, with a `GEOSPEC_RESOURCE_LIMIT` diagnostic carrying the limit and what the load needed, instead of a `failed` test with `TEST_FAILED`. Run accounting counts such a test as inconclusive, not failed, unless one of its claims was decided false or could not run. A `limit-exceeded` thrown while a claim runs on a load already admitted (the engine or host out of room for the claim) names no limit of the model, so its test still fails, as an infrastructure failure whose row does not call the claim undecided.
  - `geospec`: the native model loader's own byte refusals carry the engine's capacity shape and name the limit they enforce (`maxTotalBinaryBytes`, or `descriptorBytes` for the 16 MiB descriptor ceiling), with `source: 'host'`.
  - `@taucad/geospec-engine` and `@taucad/cli`: the `geospec` and `tau test` totals name the inconclusive tests, such as `0 passed, 0 failed, 4 selected, 4 inconclusive`.

- `tau mcp`'s CAD tool results name the project root their paths resolved against, and a GeoSpec load can name the folder its paths resolve in. ([#103](https://github.com/taucad/geospec/pull/103))

  - Successful `evaluate_model`, `test_model`, `screenshot` and `export_model` results from `@taucad/host`'s tool registry carry `projectRoot`, the absolute root of the call: `--project`, the folder Codex names with the call, `CLAUDE_PROJECT_DIR`, or the working directory. `@taucad/mcp` keeps it in each structured result and, for inline screenshots, as a `projectRoot:` text line; the host's MCP endpoint keeps it on filed screenshots and shortened GeoSpec reports.
  - `tau mcp` names its start root and where it came from on stderr, and each folder a call names the first time it is used. `tau mcp`, `tau test`, `tau check`, `tau export` and `tau open` share one project-root resolution.
  - `loadModel({ file })` and `loadModel({ source })` take `rootDir`, a canonical project-relative folder the load's paths resolve in, recorded as `rootDir` in the load evidence. Inline-code loads do not take it, in their type and at run time, and a malformed folder is refused as `GEOSPEC_MODEL_OPTION_INVALID`.
  - A `loadModel({ file })` of a file the root does not hold now refuses with `GEOSPEC_MODEL_SOURCE_NOT_FOUND`, a `model-load` failure that names the root and the path it looked for and says that a path from the project root or `rootDir` fixes it, instead of the runtime's untyped `ENOENT`. A failed direct-source read names the root and the joined path too.

- Remove the TypeScript/WASM GeoSpec engine. The compiled engine (`geospec-engine`, published from taucad/geospec) is now the only executor; hosts run specs through `createNativeGeoSpecRunner` from `geospec/runner/native`, the `geospec` CLI, or `createGeoSpecNativeNodePoolRunner` from `@taucad/geospec-engine/native-pool/node`. ([#103](https://github.com/taucad/geospec/pull/103))

  Breaking:

  - `geospec` drops the `./brep`, `./inspection`, `./proofs`, `./runner/node`, `./runner/web`, `./selector` and `./step` subpaths, and with them `analyzeBrep`, `inspectGeometry`, `loadStep`, `createStepLoader`, `createGeoSpecNodeRunner`, `createGeoSpecNodePoolRunner`, `createNodeVmFileSystem` (use `@taucad/geospec-engine/node-filesystem`), `createGeoSpecWebRunner` and `createGeoSpecWebPoolRunner`. Authored specs that import those subpaths now fail when the spec is bundled; inside the VM only `geospec` and `geospec/model` remain.
  - `geospec` drops root `createGeoSpec` and the `GeoSpec`, `AnalyzeMeshOptions`, `AnalyzeMeshResult`, `LoadMeshOptions` and `LoadMeshResult` types; `geospec/mesh` drops `loadMesh`, `analyzeMesh` and `analyzeMeshOverlap` (use `evaluateGeoSpecNativeQuery` from `geospec/assertion-client`); `geospec/runner` drops `chargeBudget` and `checkBudget`.
  - `geospec/engine` keeps only the matcher registry (`geoSpecMatcherDescriptors`, `normalizeGeoSpecExpected`) and the canonical-JSON helpers. The engine registry (`registerGeoSpecEngine`, `getGeoSpecEngine*`, `describeGeoSpecEngine`, `GeoSpecEngineImplementation`, `GeoSpecEngineHostBindings`, `GeoSpecEngineUnavailableError` and the `GEOSPEC_ENGINE_UNAVAILABLE` code), `geoSpecEngineProtocolVersion`, `geoSpecMatcherRegistryVersion` and every protocol-2 request, result and event type are removed.
  - `geospec/runner/worker` drops `startGeoSpecPoolWorkerHost` and `GeoSpecPoolWorkerHostOptions`, and the pool `initialize` message no longer carries `compiledWasmModule`. `GeoSpecRunnerOptions` and `RunGeoSpecModuleOptions` lose `modelLoader`, `stepLoader` and `internalProfile` and require `nativeAssertions`; `createCollector` requires `nativeAssertions` and `GeoSpecNativeCollector` merges into `GeoSpecCollector`; `createModelLoader` requires `engine`; `loadModel` called outside a runner throws `GEOSPEC_MODEL_LOADER_UNAVAILABLE`.
  - `@taucad/geospec-engine` drops its root export and the `./register`, `./register/node`, `./native/opencascade/single`, `./native/opencascade/single/wasm` and `./native/opencascade/single/wasm-url` subpaths, the bundled OCCT WebAssembly build and its LGPL notices. It now publishes the `geospec` bin, `./node-filesystem`, `./native-pool/node` and `./package.json`.
  - The `geospec` CLI no longer accepts `--cache-directory` or `--no-cache`; the compiled engine keeps no persistent evidence cache. `GeoSpecCliHost` loses `flush`, and `createRunner` no longer receives `cache` or `cacheDirectory`.

- The generated agent skills show each signature in full and say where the rest is. A union type alias with object variants lists every variant on its own line, so `cad-picovoxel` shows all five `CreateVoxelsOptions` shapes instead of the first. A small type that several shown signatures name is declared once: `geospec-authoring` declares `GeoSpecNumericExpectation` once instead of five times. ([#103](https://github.com/taucad/geospec/pull/103))

  The marker under a trimmed class names the members it hides (`cad-manifold`'s `Manifold` marker lists `levelSet`, `hull`, `slice` and the rest), and `api-index.md` gives each top-level symbol the line range of the file that holds it, which the reference map tells the agent to read instead of grepping the skill directory. `cad-replicad` declares Tau's `ShapeConfig`, with `density` and `interfaces`, and no longer the upstream one beside it.

  `geospec-authoring` gains a Ceilings table: the 64 MiB subject and resource limits with the 72-bytes-per-triangle mesh export that puts admission near 930,000 triangles, the 128 MiB total, the decoded triangle and vertex counts, the 32 MiB continuous-evidence limit of `toHaveNoComponentInterference`, and the `workUnitLimit` cap, plus when to load `format: 'step'`. Its limit advice now says only a `work-budget` row's `limit.retry` is a retry and every other limit is reported as not decided.

  `cad-picovoxel` states the same triangle ceiling beside `voxelSize` and coarsens on `PICO_OUT_OF_MEMORY` only while the thinnest wall still spans about three voxels. A `geospec-engine` test compares the table's admission limits with the ones the installed engine reports.

- `geospec check <file.step|file.stp|file.glb>` runs one bundled validity spec on a model file with no `*.geospec.ts`: no error diagnostics, closed edge incidence and a bounding box with positive size, plus mesh integrity for a GLB or a valid BRep with closed shells for a STEP file, each claim its own test. `--components <n>` adds an exact connected-component count, and `--json` prints the same report as `geospec run`. The spec is served from memory in the file's folder, so nothing is written there; `createGeoSpecNodePoolRunner` takes the in-memory `sources` that make this work. ([#103](https://github.com/taucad/geospec/pull/103))

  The legacy evidence and STEP structure types are gone from the public surface. The root barrel keeps `GeometryDiagnostic` and `Vec3` (also as `GeoSpecVec3`), which the matcher types name, and `geospec/mesh` keeps `GeometryDiagnostic`, `GeometryExportIntent`, `GeometryFileFormat`, `MeshFileFormat`, `Vec3`, `GeoSpecUnit`, `MeshSource` and `MeshBufferSource`. `BrepEvidence`, `StepEvidence`, `MeshEvidence`, `GeometrySubject`, `GeometryStats`, `MeshQualityStats`, `CheckResult`, the watertight, bounding-box and component failure records and the `Xde*` STEP structure types described the removed TypeScript engine; no published API returned them. The agent bundles are regenerated.

### 🩹 Fixes

- GeoSpec's model loaders, Tau project artifact export and `tau export` open their one-shot runtime documents with `watch: false`. A one-shot export subscribes no native file watcher, so its teardown has no watcher to race and cannot abort a Node worker pool on macOS with a fatal `napi_throw` from `@parcel/watcher`. ([#103](https://github.com/taucad/geospec/pull/103))
- The Node pool keeps a worker's initialization error code, so a caller of `run()` can tell a missing `geospec-engine` (`ERR_MODULE_NOT_FOUND`) from any other startup failure. The exit that follows an initialization error no longer replaces its reason. ([#103](https://github.com/taucad/geospec/pull/103))

### ❤️ Thank You

- Richard Fontein @rifont
