# Solid Edge import validation for OrbeCad 0.51.0

This is a development build. Local converter output is an intermediate result. A successful Solid Edge decode does not establish that the STEP writer produced a valid solid, or that the kernel accepted it.

## Reader selection

The 0.50.0 desktop packages the CadMPEG 0.7.0 executable. The 0.51.0 Windows workflow fetches the 0.7.8 executable by version and checks its SHA-256 digest. Embedded Rust crates stay at 0.6.12. The local executable handles both Solid Edge and XT. There is no conversion service or Solid Edge installation involved.

[Issue 1866](https://github.com/cadmpeg/cadmpeg/issues/1866) describes live BODY and WORLD ownership. [Change 2048](https://github.com/cadmpeg/cadmpeg/pull/2048) added exact body decoding. Later changes include document units (2049), features (2050–2054), shared XT decoding (3133), type declarations (3263), design body names (3366) and swept surfaces (3649). The 0.7.8 Solid Edge codec still matches only root PARASOLID/STREAM followed by digits and .P_B. The kernel must verify the converted bodies even when the CLI reports geometry_transferred=true.

The alternative reader opens the compound document with rust-cfb strict mode, including its FAT, DIFAT, mini FAT, mini stream and directory handling. Only part and sheet metal root classes qualify. It examines storage paths without editing the original file. A single numbered X_B or P_B under PARASOLID can be passed to XT when Solid Edge explicitly reports no primary partition. This cannot generally resolve history, embedded parts or ambiguous ownership. No D_B history is promoted. Multiple bodies decoded in one STEP must all pass validity and positive-volume checks.

## Local checks

The Siemens row-boat tutorial contains 13 PAR samples. With the 0.7.8 CLI, 12 produced STEP, including 11 whose primary payload was X_B. Running the solid import test individually produced the following results.

| Samples | Kernel import outcome |
| --- | --- |
| FrameBase, CrankS, Leg, Slide1 | Passed validity and volume checks |
| Arm, OarBent | Kernel trimming validation failed |
| Body | Invalid vertex loop on a cylindrical face |
| ConnectingRod, Thigh, ThighMirror, Oar, OarLock | At least one body failed the positive-volume check |
| Boat3 | Empty STEP rejected |

The public NIST FTC 06 sample failed at CFB mini-sector validation. No real PSM fixture was verified. Keep strict checks enabled. The sheet-metal extension does not imply recognition of bends, thickness or flat patterns. Neither arbitrary placement nor direct editing and downstream exports have been qualified across this corpus.

## Profile-only documents

The standalone profile path builds on [OrbeCad PR 3](https://github.com/DisneyMjr/OrbeCad/pull/3) and the [CadMPEG format notes](https://github.com/cadmpeg/cadmpeg/blob/v0.7.8/docs/formats/solidedge.md). It checks the root, cluster and segment directories for a supported layout, reads the type table and space map, and resolves the profile in cluster zero. A successful open creates an XY sketch. It cannot establish thickness or recover feature history. SKETCH and DESIGNREGIONS may describe the same contour as a wire and a sheet. Neither is a closed volume. The Solid Edge decode status is not rewritten.

To test a local standalone profile with 34 curves, set ORBE_PAR_PROFILE_FIXTURE to its absolute path and ORBE_CADMPEG to the executable. Run `cargo test --locked -p solidcraft-engine --lib par_open_profile_fixture_as_editable_sketch`. For solid samples use ORBE_PAR_FIXTURE and `cargo test --locked -p solidcraft-io --lib par_`. Private fixtures are not checked in.
