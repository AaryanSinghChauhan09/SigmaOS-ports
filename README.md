# SigmaOS-ports

BSD pkgsrc-style source ports tree — category index, dependency build plans, build-state tracking

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, testing, security docs

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-ports) - Full Wiki documentation for all SigmaOS components


## Commands

```sh
usage: sigmaos-ports <command> [args]
commands:
  add <name> <category> <version> <description> [dep,dep...] [license]
  get <name>
  category <cat>
  categories
  plan <name>                   dependency build order
  state <name> <available|building|installed|failed>
  by-state <state>
  search <query>
  path
```

Run `sigmaos-ports --help` (or with no arguments) for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Package Management** repositories:

- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — Package format core — name/version validation, dependency parsing, version-constraint matching
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — SigmaOS package build system — build orchestration and packaging pipeline
- [SigmaOS-dkms](https://github.com/AaryanSinghChauhan09/SigmaOS-dkms) — Out-of-tree kernel module manager — add/remove modules, per-kernel coverage checks, status tracking
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — SigmaOS rolling release update system — channel/pocket-based update manager
- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — SigmaOS system recovery and rollback system
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure
