# SigmaOS-ports

SigmaOS component: **ports** — see docs/FUTURE_PLAN_DISTROS.md in the main
SigmaOS repository for rationale.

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

## See Also

Related SigmaOS **Package Management** repositories:

- [SigmaOS-pkg-core](../SigmaOS-pkg-core/README.md) — SigmaOS core package manager
- [SigmaOS-build-system](../SigmaOS-build-system/README.md) — SigmaOS package build system
- [SigmaOS-dkms](../SigmaOS-dkms/README.md) — SigmaOS dynamic kernel module support
- [SigmaOS-update-system](../SigmaOS-update-system/README.md) — SigmaOS rolling-release update manager
- [SigmaOS-recovery-system](../SigmaOS-recovery-system/README.md) — SigmaOS snapshot & recovery utility
- [SigmaOS-rollback](../SigmaOS-rollback/README.md) — SigmaOS transactional rollback manager
