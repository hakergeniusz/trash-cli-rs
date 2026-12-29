# Release Checklist

## Before release

1. Update `blood/package.blood` and the version printed by the CLI.
2. Run `just release-check`.
3. Review the CLI contract in `README.md`, `docs/rm-option-compatibility.md`,
   `docs/tmp-behavior.md`, and `docs/platform-differences.md`.
4. Confirm the release notes describe Linux x86-64 and arm64 support and the `gio`
   runtime dependency.
5. Push a version tag after the branch checks pass.

## Acceptance criteria

- `blood check` passes.
- `blood test` passes.
- `blood lint` reports no findings.
- `blood build` produces the `trash` executable.
- The executable's `--version` output matches `blood/package.blood`.
- Native Linux x86-64 and arm64 CI jobs build and test the binary.
- Both Linux architecture archives are attached to the GitHub Release.

There are no Cargo or crates.io release steps. Windows and macOS are not release
targets for this Blood version.
