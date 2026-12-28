# openbyd docs

To use the library, start with the [README](../README.md).

## Working on openbyd

Start with [AGENTS.md](../AGENTS.md), which holds the rules, and the [contribution policy](../CONTRIBUTING.md).

These pages keep what the source alone does not explain: how the parity framework is meant to be used, decisions about representation, and procedures. Most changes need no documentation update. Follow the [documentation rules](../AGENTS.md#documentation) before adding a page.

- [Parity](parity.md): how openbyd is compared with pyBYD, call names, and the rules a comparison follows
- [Porting a pyBYD model](porting-models.md)
- [Porting an `_api` function](porting-api-flows.md)
- [Releasing](release.md)
- [The TypeScript, Java and Kotlin, and C# bindings](../bindings/README.md)
- [Benchmarks](../bench/README.md)

## Skills for agents

Step-by-step procedures live in `.agents/skills/`, which Claude Code reads through `.claude/skills`. That is a symbolic link: on Windows, git makes it one only with `core.symlinks` on, which needs Developer Mode.


- [port-pybyd](../.agents/skills/port-pybyd/SKILL.md): port a function, a model or a flow
- [debug-parity](../.agents/skills/debug-parity/SKILL.md): find out why openbyd and pyBYD disagree
