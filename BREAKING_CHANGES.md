# Breaking changes

A `geospec-engine` release that changes a public export, the result bytes for
the same model, claims and engine inputs, or drops a supported host adds an
entry here in the same pull request: the version, what changed and how to
migrate. Entries are listed with the latest release first.

## Next minor release

Volume, surface-area, mass, centre-of-mass and bounding-box results add
`evidence.accuracy` (`bound`, `achieved`, `provenance.method`, `fileTolerance`,
`verdictRule`), so their result bytes change. Status, diagnostics and every
other evidence field are unchanged, and the record is `legacy-fixed-order` with
`bound: null` on every fact. The GSM1 mesh-buffer bounding box keeps its former
bytes. Code that hashes whole result bytes should drop `evidence.accuracy` or
re-pin.

A claim whose payload has an unknown or malformed field refuses alone with
`GEOSPEC_INVALID_EXPECTATION`, and the plan's other claims still run, instead of
the engine rejecting the whole plan with `ProtocolError` `invalid-claim`. The
diagnostic keeps the former message, and `details` carry `field` and, when that
key occurs once in the payload, its `path`. `expectGeo` and `expect_geo` raise
the refusal as `GeoSpecAssertionError`. Code that catches `invalid-claim` for
a malformed payload should read the refused claim's first diagnostic instead.
A negated query, an unadmitted subject, an out-of-range budget and other
plan-level errors still throw `invalid-claim`.

`toHaveNoComponentInterference` on a STEP subject answers `failed` with
`GEOSPEC_COMPONENT_INTERFERENCE`, instead of `refused` with
`GEOSPEC_UNSUPPORTED_EVIDENCE`, for a pair with no allowance whose exact
regular-solid Common is a solid: two overlapping parts, or a part embedded in
another. The pair's evidence row has the criterion
`exact-regular-solid-common` with the Common's volume and bounds, and
`measured` adds `interferingPairs` and `undecidedPairs`. One interfering pair
decides the claim even when another pair is undecided. Touching pairs still
refuse. Code that treated this refusal as "not checked" should read the failed
claim's diagnostic instead.

`toHaveMinimumWallThickness` answers `passed` or `failed`, instead of
`refused` with `GEOSPEC_UNSUPPORTED_EVIDENCE`, for a STEP subject that is one
valid axis-aligned box with one closed axis-aligned box cavity. `measured`
then has the domain `axis-aligned-box-with-box-cavity` and
`classificationSlackMm` in place of `maximumTopologyToleranceMm`, and the
witnesses' `materialInterval.method` is `validated-box-with-box-cavity`. Every
other subject outside the box and cylinder domains still refuses.

`toSatisfyRationalPlate` records a new `evidence.verifierSourceHash`,
`40d461d66efcb4f073a89e3b1685bc1ea8dd3a6788c5d44fb496bc46838e07f0`, because
the checker's source definition now binds serde_json 1.0.157 and serde 1.0.229
(RUSTSEC-2026-0649 and RUSTSEC-2026-0650). The contract, status and every other
evidence field are unchanged. Code that pins the former hash,
`d0af57f6550b508cc9fdb63b84180a554541ff3c7b8f53346ba1350449043350`, or whole
result bytes for this assertion should re-pin.

## 0.3.0

`GEOSPEC_EVIDENCE_UNSUPPORTED` is gone: every refusal that used it now uses
`GEOSPEC_UNSUPPORTED_EVIDENCE`, the code the engine already used for the same
reason. Code that matches either spelling keeps working; code that matches
only `GEOSPEC_EVIDENCE_UNSUPPORTED` should match `GEOSPEC_UNSUPPORTED_EVIDENCE`.
To tell an out-of-domain refusal apart, read `details.applicability.condition`.

`inspectGeometry`, `analyzeMeshOverlap` and `analyzeBrep` answer `refused`
instead of `failed` when the evidence they read is missing or cannot decide: a
selector that is unmatched, ambiguous or unsupported on the subject, an
inconclusive component partition, an invalid component, a subject with no BRep
or a BRep the backend cannot measure. The diagnostics and their codes are
unchanged; a refused result carries no `evidence`, so the former
`{ success: false }` evidence and the empty `inspectGeometry` match lists are
gone. Every query now answers `passed` or `refused`, as `minimumDistance` and
`queryPmi` already did. Code that branches on `failed` for these queries should
branch on `refused` and read the first diagnostic's code.
