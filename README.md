# skills-mgr

One skill selection for Codex, Claude Code, and Grok, narrowed to the project
you are actually in.

`skills-mgr` finds every `SKILL.md` your machine already has, records which of
them apply to the current directory, and serves their instructions and scripts
to an agent on demand. A selection entry is an on/off switch or a condition such
as `lang go && tooling shadowtree`, so a Go project and a React project see
different skills without you touching anything. Its terminal interface also
installs skills from [skills.sh](https://skills.sh),
[SkillsMP](https://skillsmp.com), or a repository address.

## Quick Start

### Install

Download the archive for Linux or macOS (x86-64 or ARM64) from
[GitHub Releases](https://github.com/yusing/skills-mgr/releases). Extract it
and put both executables from its `bin/` directory in the same directory on
your `PATH`. Keep them from the same release: `skills-mgr` runs the CLI and
launches `skills-mgr-tui` next to it only when you open the interface.

```toml
# With mise, in mise.toml:
[tools]
"github:yusing/skills-mgr" = "latest"
```

You don't need Go or Rust for the release bundle. Installing or updating
remote skills needs Git. The `list` command does not require Bash.

If upgrading from `go install`, replace that installation with the bundle
(or switch the mise entry from the Go backend to the GitHub backend). Check
with `command -v skills-mgr` that the old executable is not taking precedence.
Keep your existing selections, skill directories, and cache in place.

### Enable and read a skill

From the project whose selection you want to manage, open the interface:

```sh
skills-mgr
```

Move with `j`/`k` or the arrow keys and press Space to enable a skill. This
writes `.skills-mgr.json` in the current directory. Then see what an agent
would see:

```sh
skills-mgr list
```

```xml
<skills>
  <skill name="codebase-design" description="Shared vocabulary for designing deep modules.">
    <references>{DEEPENING,DESIGN-IT-TWICE}.md</references>
  </skill>
</skills>
```

Read a skill, or part of one of its references:

```sh
skills-mgr get codebase-design
skills-mgr get codebase-design/DEEPENING.md 1:40
```

Reference inventories group files in the same directory with shell-style braces;
expand a group to obtain the individual paths to pass to `get`.

For fish completions, install the generated script and start a new shell:

```fish
mkdir -p ~/.config/fish/completions
skills-mgr completion fish > ~/.config/fish/completions/skills-mgr.fish
```

Completion suggests commands, options, and discovered skill names. For commands
that require enabled skills, completing names evaluates selection conditions.
Type reference and script paths after the skill name; those paths are not
completed.

To feed this to every session automatically, see
[Agent Integration](#agent-integration).

## Use from Rust

Add the library from this repository to your Cargo project:

```toml
[dependencies]
skills-mgr = { git = "https://github.com/yusing/skills-mgr" }
```

```rust
use skills_mgr::{Result, SkillsManager};

fn main() -> Result<()> {
    let manager = SkillsManager::for_project(".")?;
    if !manager.is_enabled()? {
        return Ok(());
    }

    if let Some(skill) = manager.list()?.first() {
        let body = manager.get(&skill.name)?;
        println!("{}", String::from_utf8_lossy(&body));
    }
    Ok(())
}
```

The library uses the same on-disk skill and selection files as the separate
CLI crate. It does not require Go, download skills, or write manager state.
Structured reads do not spawn processes.
`is_enabled()` checks for a project or user selection file, including the
legacy global location. An empty selection counts; merely having a local
`.agents/skills` directory does not. This check is optional: the read methods
still work with project skills that are enabled by default.

`list()` returns names, descriptions, and reference paths. Use
`list_for(Harness::Codex)` (or `Claude` or `Grok`) to omit skills the agent
already loads. Use `list_xml(&[])` for the CLI's XML format and harness
inference, including grouped reference paths, or pass a slice of harnesses to
filter explicitly. `get("name/path")` reads a reference or other skill file, and
`get_lines("name", 1..=40)` reads an inclusive range of the served body.

Conditional selections share the in-process `skills-mgr-shell` evaluator for
[`lang`, `tooling`, `has_dependency`](#conditional-expressions), `if`,
`test`/`[`/`[[`, `command -v`, `cd`, `~`, and `${VAR:-default}` expansions,
with short-circuiting `&&` and `||`. A pipeline (`|`) of project predicates
uses the **last** predicate’s result; use `||` to match any predicate.
Structured reads (`list`, `list_for`, `get`, `get_lines`) never spawn
processes: reaching an external command or unsupported syntax returns
`UnsupportedCondition`. In contrast, `list_xml` evaluates the same
[selection expressions](#conditional-expressions) as `skills-mgr list`,
including reached external commands. Grok's process-only
native catalog is not queried. If a cached skill has a stale local edit,
its original description remains visible in `list` and `get` returns an error
for the manifest.

## Why skills-mgr?

Each agent harness discovers skills from its own directory, so a skill
installed for Claude Code is invisible to Codex. And every harness loads the
name and description of everything it discovers into every session: fifty
skills means fifty descriptions in the prompt, most of them irrelevant to the
repository you opened.

`skills-mgr` separates two questions those directories conflate:

- **Is this skill available?** Answered once per machine, by
  [discovery](#skill-discovery).
- **Does this skill apply here?** Answered per project, by a
  [selection entry](#the-selection-file) that can be a condition.

`list` advertises the enabled set, `get` prints a skill file, and `run`
executes a skill script; `get` and `run` refuse a skill that is not enabled
here. Agents can inspect ownership, check readable content, change selections,
edit skills, and uninstall remote skills without opening the interface. Disabling
a skill never deletes it, and enabling one never copies it into an agent's directory.

Vercel's `npx skills` is complementary: it installs skills into each agent's
directory, where installed means active. `skills-mgr` decides which installed
skills apply and serves only those, and can install from skills.sh itself.

## Managing Skills

### The Interactive Interface

The interface needs a terminal and the companion from the same release. Its
tabs, selected with `←` and `→`:

| Tab | Contents |
| --- | --- |
| Installed | The project and user `.agents/skills` roots, the manager home, and installed remote skills |
| Codex | Codex-owned skills, with User, Plugin, Builtin, and System subtabs |
| Grok | `./.grok/skills`, with Plugin and Bundled subtabs |
| Claude | `./.claude/skills`, with a Plugin subtab |
| skills.sh | Browse, search, and install |
| SkillsMP | Browse, search, and install |

Only the two registry tabs use the network: the registry, then a
`git clone --depth 1` of the skill's repository.

| Key | Action |
| --- | --- |
| `←` / `→` | Change tab |
| `[` / `]` | Cycle subtabs |
| `j` / `k`, `↓` / `↑` | Move through results |
| `f` | Filter local skills, or search the active registry; Enter or Esc finishes |
| Enter or click | Expand or collapse details |
| Space | Enable or disable the selected skill |
| `i` | Edit this skill's `enabled` value in `$EDITOR`; saving it empty removes the entry |
| `e` | Edit the skill's `SKILL.md` in `$EDITOR` |
| `m` | Toggle `disable-model-invocation` for the skill |
| `a` | Move a `$HOME/.agents/skills` skill into the [manager home](#the-manager-home), or back |
| `u` | Uninstall the selected remote skill |
| `q` or Ctrl-C | Quit; during an installation, Ctrl-C cancels it first |

Editing a remote skill with `e` or `m` leaves the fetched files unchanged and
stores your change locally; see [The Remote Store](#the-remote-store). In
project mode, `u` refuses a skill configured globally; uninstall it from
`skills-mgr -g`.

Grok and Claude plugin rows follow their harness's own enabled state. Space on
a Grok Plugin or Bundled row edits `skills.disabled` in
`$HOME/.grok/config.toml`, which is global. Claude Plugin rows are
display-only.

### Installing From a Repository

```sh
skills-mgr install https://github.com/owner/repo
skills-mgr install https://github.com/owner/repo/tree/main/skills/my-skill
skills-mgr install -g owner/repo my-skill
skills-mgr install --exclude 'examples/*.html' tt-a1i/archify archify
```

The address is an HTTPS Git repository on any host, a GitHub `/tree/<ref>/<path>`
or `/blob/<ref>/<path>/SKILL.md` URL, or `owner/repo`. Encode a `/` in a branch
name as `%2F`. SSH addresses and URLs with credentials, queries, or fragments
are rejected. When the address holds several skills, name one; the error lists
the candidates.

The skill is stored with other remote skills and enabled for this project, or
globally with `-g`.

`--exclude <pattern>`, repeatable, leaves out files the skill does not need,
such as rendered examples that push it over the size limit. A pattern uses
Go `path.Match` syntax relative to the skill directory and also excludes
everything below a matching directory, so `--exclude examples` drops the whole
folder. The patterns are kept with the remote skill's local patch and apply to
every later refresh and `sync`. Each `install` replaces them; installing
without `--exclude` removes them.

### Global and Project Layers

`skills-mgr -g` manages `$HOME/.skills-mgr/.skills-mgr.json`, the selection for
every project. Run from `$HOME`, the interface, `install`, and `sync` use it
without `-g`, as do `set` and `edit`. A project entry in `./.skills-mgr.json`
overrides the global entry of the same name; deleting it restores inheritance.

With no entry in either layer, a project still enables skills in its own
`./.agents/skills`, and skills with `disable-model-invocation: true`. The latter
never appear in `list`, so the agent does not pick them on its own, but `get`
and `run` serve them when named.

## Agent Integration

Every harness needs two pieces: a hook that injects the inventory, and an
instruction that tells the agent how to read a skill.

### Injecting the Inventory

Run `skills-mgr list` from a hook. It detects the harness from `CLAUDECODE`,
`GROK_AGENT` or `GROK_SESSION_ID`, and `CODEX_THREAD_ID`, and omits skills that
harness already loads itself. Codex, in `~/.codex/hooks.json`:

```json
{
  "hooks": {
    "SessionStart": [
      {
        "hooks": [
          { "type": "command", "command": "skills-mgr list", "timeout": 5 }
        ]
      }
    ],
    "SubagentStart": [
      {
        "hooks": [
          { "type": "command", "command": "skills-mgr list", "timeout": 5 }
        ]
      }
    ]
  }
}
```

Claude Code takes the same shape in `~/.claude/settings.json`, under a
`"matcher": "*"` wrapper. Grok takes it as a JSON file in `~/.grok/hooks/`.
Register every event that starts a fresh context:

| Harness | Events |
| --- | --- |
| Codex | `SessionStart`, `SubagentStart` (Codex reruns `SessionStart` after compaction) |
| Claude Code | `SessionStart`, `SubagentStart`, `PostCompact` |
| Grok | `SessionStart`, `PostCompact` |

Pass `--claude`, `--grok`, or `--codex` only when the environment is cleared or
sets more than one marker; without exactly one harness, `list` omits nothing.

If an agent cannot find the command or gets an unexpected version, check
`command -v skills-mgr` and `skills-mgr help` in the shell used by its hook and
in the shell used for tool commands. Different PATH settings can select
different installations; configure both environments to use the intended one.

### The Instruction

Put this in `~/.codex/AGENTS.md`, `~/.claude/CLAUDE.md`, and
`~/.grok/AGENTS.md`:

```markdown
## Skills

Read a skill whose listed description matches the operation you are about to
perform, just in time and exactly once per context. Start with the most
specific owner, and add another only when it covers a separate responsibility.
Keep a loaded skill active across follow-ups.

Read a skill's instructions with `skills-mgr get <skill-name> [start:end]`, and
a listed reference with `skills-mgr get <skill-name>/<relative-path>
[start:end]`. Omit the optional 1-based inclusive range to read the whole file,
and load only the references you actually need.
Run scripts with `skills-mgr run <skill-name>/<relative/script> [args...]`.

If a skill is missing or unreadable, say so briefly and carry on.
```

### Skills Outside the Selection

The selection governs skills in the manager's stores. Skills left where a
harness looks on its own stay outside it:

| Harness | Skills it loads itself |
| --- | --- |
| Codex | Codex-owned locations and plugins |
| Claude Code | `.claude/skills`, `~/.claude/skills`, and enabled plugins, unless its Skill tool is denied (below) |
| Grok | `.grok/skills`, `~/.grok/skills`, the shared `.agents/skills` roots, and the `.claude/skills` roots |

Grok's Claude compatibility can be turned off with
`GROK_CLAUDE_SKILLS_ENABLED=false`; `skills-mgr` does not read the equivalent
`[compat.claude]` setting.

Codex can also drop its own skills catalog so `skills-mgr` supplies it. In
`config.toml`, point `model_instructions_file` at a copy of the
[stock base instructions](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/prompts/base_instructions/default.md)
with its `## Using skills` section deleted, and set:

```toml
[skills]
include_instructions = false
```

Claude Code hands its catalog over when its Skill tool is denied, in
`~/.claude/settings.json` or a project's `.claude/settings.json` or
`.claude/settings.local.json`:

```json
{
  "permissions": {
    "deny": ["Skill"]
  }
}
```

The rule removes the tool from the model and its subagents. While it is set,
`list` for Claude also advertises the selected skills in the project's
`.claude/skills` and the skills of plugins enabled in Claude's `enabledPlugins`,
and `get` serves them. Skills you placed in `~/.claude/skills` yourself stay
outside the selection and out of the model's reach; move them into the
[manager home](#the-manager-home). Claude's built-in skills ship inside Claude
Code, so the model loses them too; `skills-mgr` has no file to serve.

Grok's bundled and plugin skills stay in Grok's own catalog, which `list` does
not take over. Turn off the ones you do not want from the Grok tab, which edits
`skills.disabled` (see [The Interactive Interface](#the-interactive-interface)).

## Command Reference

Every command uses the current working directory as the project.

| Command | Result |
| --- | --- |
| `skills-mgr [-g]` | Open the project interface, or the global one |
| `skills-mgr help [command]` or `skills-mgr <command> --help` | Print usage |
| `skills-mgr completion fish` | Print the fish completion script |
| `skills-mgr info` | Show the paths `skills-mgr` uses, marking absent ones `[MISSING]` |
| `skills-mgr adopt` | Move all skills from `$HOME/.agents/skills` into the manager home |
| `skills-mgr install [-g] <address> [skill]` | Install a repository skill and enable it |
| `skills-mgr uninstall [-g] <skill>` | Uninstall a remote skill and its current selection |
| `skills-mgr list` | Write the enabled skills as XML: name, description, and Markdown references |
| `skills-mgr get <skill>[/<path>] [start:end]` | Write a skill file, or an inclusive 1-based line range of it |
| `skills-mgr run <skill>/<script> [args...]` | Run a skill script, passing through its streams and exit status |
| `skills-mgr inspect <skill>` | Write JSON ownership, selection, and content diagnostics |
| `skills-mgr check <target>...` | Check skills and files through the normal `get` route |
| `skills-mgr set [-g] <skill> <true\|false\|condition\|inherit>` | Set or remove a selection override |
| `skills-mgr edit [-g] <skill> --file <path\|-> [--expect-sha256 <digest>]` | Replace the full owning `SKILL.md` from a file or stdin |
| `skills-mgr sync` | Download the remote skills a selection records |

`get` strips YAML frontmatter, except that the `SKILL.md` of a
`disable-model-invocation` skill keeps its `name` and `description`. If a provider update breaks a
remote skill's local edit, `get` prints the unedited body, reports the error,
and exits nonzero.

Use ranges to limit large reads, for example `skills-mgr get example 1:120`
followed by `skills-mgr get example 121:240`. Line numbers refer to the served
body after frontmatter is removed and any remote patch is applied. A range
limits lines, not bytes or tokens.

`run` executes the script from the skill directory. Non-executable `.py` files
run under `python3`, and JavaScript or TypeScript files under `node` or `bun`.

### Non-interactive Management

```sh
skills-mgr inspect writing-readme
skills-mgr set writing-readme true
skills-mgr set golang-best-practices 'lang go'
skills-mgr check writing-readme golang-best-practices
skills-mgr edit writing-readme --file ./SKILL.md
skills-mgr set writing-readme inherit
```

`inspect` reports diagnostics only for the named skill. Its JSON has
`name`, `project`, `resolved` (the accessible owner, or `null`), `candidates`,
`fallback`, and any `warnings` or `error`. The resolved owner appears only in
`resolved`; `candidates` contains the other discovered owners, or all discovered
owners when none resolves. Candidates retain `get` precedence: the first
filesystem owner, then Claude and Grok native alternatives. Each owner has
`source`, `scope` (`project`, `shared`, or `native`), `root`, `path`,
`disable_model_invocation`, `editable`, `enabled`, the effective `selection`
layer and Boolean or expression value, `body_health`, and `references`; `plugin`,
selection file `path`, `remote_key`, `content_missing`, `patch_path`, `sha256`,
and `error` appear when applicable.
The digest covers the complete effective manifest, including frontmatter and
any remote patch. Inspecting a disabled owner succeeds; an absent skill exits
nonzero. With no filesystem owner, missing persisted remote cache identities
appear as diagnostics with `content_missing: true` and `body_health: "error"`,
not accessible owners. The report recommends `skills-mgr sync`; a same-name
native fallback can still resolve.

When acquisition fails, use `skills-mgr inspect <skill>` to diagnose the
selection and available owners. If an inaccessible owner is bypassed in favor
of a native skill, acquisition identifies the chosen owner on stderr.

`check` rejects unreadable, empty, or frontmatter-only served bodies and remote
patch failures. A bare skill target also checks its listed Markdown references.
Supply required skill dependencies and scripts as explicit targets; scripts are
read, not executed. It prints `PASS` lines to stdout and `FAIL` lines to stderr,
and exits nonzero if any check fails.

When maintaining a skill, check each required dependency and script this way,
then run representative script invocations separately when they are safe to
execute. Readability alone does not verify an interpreter, arguments, or runtime
dependencies.

`set` accepts `true`, `false`, a quoted condition, or `inherit` to remove the
override. It uses the project layer by default and the global layer with `-g`
or when run from `$HOME`. Native-only selection remains harness-owned: this
command does not change native harness settings.

`edit` takes a complete `SKILL.md`, including frontmatter; `--file -` reads
stdin. Add `--expect-sha256` with the candidate's `inspect` digest to reject a
changed manifest. Local edits preserve the file mode and update selections and
placeholders if the name changes, but leave the directory in place. Directory
layout and references still need ordinary authoring updates. Remote edits store
a patch without changing fetched files and cannot change remote identity or
invocation metadata; retain `name` and `disable-model-invocation`. `-g` selects
global management, not a different content owner. Mutation commands print
confirmations to stdout.

`uninstall` removes an installed remote skill, its local patch and sidecars, and
the current selection and managed placeholders, even when disabled or its cached
content is missing. Use `skills-mgr uninstall -g <skill>` for globally configured
skills; running from `$HOME` also selects global management. Local and
harness-owned skills are never deleted. Other projects' selection files remain
unchanged and can restore the remote skill with `sync`.

## Skill Discovery

A skill is a directory with a `SKILL.md` whose frontmatter has a `name`
(letters, digits, `.`, `_`, `-`, `:`, up to 80 characters) and a
`description`. Discovery reads these roots in order; the first to declare a
name owns it:

| Priority | Root | Source |
| --- | --- | --- |
| 1 | `./.agents/skills` | `project` |
| 2 | `$HOME/.agents/skills` | `user` |
| 3 | `$HOME/.skills-mgr/skills` | `managed` |
| 4 | `./.claude/skills` | `claude` |
| 5 | `./.grok/skills` | `grok` |
| 6 | `./.codex/skills` | `codex` |
| 7 | `$CODEX_HOME/skills` (default `$HOME/.codex/skills`) | `codex` |
| 8 | `/etc/codex/skills` | `admin` |
| 9 | `skills` directories in `$CODEX_HOME/plugins/cache` | `plugin` |
| 10 | The remote store | The provider name |

A `.system` directory in a Codex root is reported as `bundled`. Invalid entries
are skipped silently. Under a harness scope, roots 4 to 9 that belong to another
harness are dropped.

## The Selection File

`.skills-mgr.json` is JSON at schema revision `3`; older revisions are upgraded
on the next write. See [`skills-mgr.schema.json`](skills-mgr.schema.json).

```json
{
  "schema_revision": 3,
  "skills": {
    "writing-readme": { "enabled": true },
    "unused-skill": { "enabled": false },
    "golang-best-practices": { "enabled": "lang go" }
  }
}
```

Entries for skills that no longer exist are kept and ignored. Commit the file
when a repository should share its selection.

### Conditional Expressions

> Selection expressions can run external commands with your permissions.
> Review `.skills-mgr.json` before running the CLI or using the Rust XML
> catalog in an untrusted repository.

`skills-mgr list` and Rust's read API share the same in-process evaluator in
the project directory (structured reads disallow reached external commands). An expression that finishes with status `0` enables a
skill, `1` disables it, and any other status is an error. Boolean operators
short-circuit, and `command -v herdr` checks whether `herdr` is available without
running it. A reached external command, including one inside `$(...)`, runs
directly without a shell wrapper. Three builtins inspect the project without
starting a process:

```sh
lang ts && (tooling pnpm || tooling bun)
has_dependency tauri '>=2 && <3'
```

Catalog expressions support `if` branches and `test`, `[ ... ]`, and
`[[ ... ]]` checks. Numeric comparisons (`-eq`, `-ne`, `-lt`, `-le`,
`-gt`, `-ge`) take signed decimal integers, not Bash arithmetic expressions.
Use `${VAR:-default}` for an unset or empty environment variable. Bare `~` and
`~/path` refer to the configured home. Use `cd DIR` to change the working
directory within the expression, or bare `cd` to use that home. The change
stays inside the expression and does not escape parentheses or command
substitution.

```sh
[[ -f Cargo.toml && ${CI:-false} != true ]]
[[ $(git branch --show-current) == main ]]
if lang rust; then command -v cargo; else tooling npm; fi
cd ~/.config && [[ ${SKILL_LEVEL:-0} -ge 2 ]]
```

The CLI and library share the `skills-mgr-shell` crate, not a full Bash
interpreter. Unsupported constructs such as
redirections, assignments, and external pipelines produce an error. Other CLI
commands still use the existing Bash fallback for conditions outside the
project predicates.

#### `has_dependency <name> ['<op><version>']`

Tests for a dependency in any `go.mod`, `Cargo.toml`, or `package.json`.
Operators are `>=`, `==`, `<=`, and `<`, combinable with `&&` and `||`.
Comparisons use the precision you give, so `==2` matches any `2.x`. Version
ranges in manifests are read by their numeric bounds, so exact declarations are
the most predictable. Indirect Go requirements and npm `peerDependencies` do
not count.

#### `lang <language>`

Tests for a package marker or file extension. Extensions match
case-insensitively, except `.C`, which means C++.

| Language | Package markers and file extensions |
| --- | --- |
| `go` | `go.mod`, `.go` |
| `rust` | `Cargo.toml`, `.rs` |
| `node` | `package.json` |
| `typescript` / `ts` | `tsconfig.json`, `.ts`, `.tsx`, `.mts`, `.cts` |
| `tsx` | `.tsx` |
| `javascript` / `js` | `.js`, `.jsx`, `.mjs`, `.cjs` |
| `jsx` | `.jsx` |
| `html` | `.html`, `.htm` |
| `css` | `.css` |
| `python` | `pyproject.toml`, `requirements.txt`, `Pipfile`, `.py`, `.pyw` |
| `c` | `.c` |
| `c++` | `.C`, `.cc`, `.cpp`, `.cxx`, `.c++`, `.hh`, `.hpp`, `.hxx` |
| `c#` | `.cs`, `.csproj` |
| `java` | `.java` |
| `lua` | `.lua` |
| `vb` | `.vb`, `.vbproj` |
| `php` | `composer.json`, `.php` |
| `r` | `.r`, `.rmd`, `.rproj` |
| `ruby` | `Gemfile`, `.rb` |
| `swift` | `Package.swift`, `.swift` |
| `perl` | `cpanfile`, `.pl`, `.pm` |
| `assembly` / `asm` | `.asm`, `.s` |
| `shell` / `sh` | `.sh` |
| `bash` | `.bash` |
| `postgres` | `postgresql.conf`, `pg_hba.conf`, `pg_ident.conf`, `.psql` |
| `sql` | `.sql` |
| `yaml` | `.yaml`, `.yml` |
| `json` | `.json` |
| `toml` | `.toml` |
| `ini` | `.ini` |

#### `tooling <name>`

Tests for a tool's lockfile, configuration, or build entrypoint in the
project, not whether the tool is installed.

| Tool | Project evidence |
| --- | --- |
| `bun` | `bun.lock`, `bun.lockb`, `bunfig.toml` |
| `yarn` | `yarn.lock`, `.yarnrc`, `.yarnrc.yml`, `.yarnrc.yaml` |
| `deno` | `deno.json`, `deno.jsonc`, `deno.lock` |
| `npm` | `package-lock.json`, `npm-shrinkwrap.json` |
| `pnpm` | `pnpm-lock.yaml`, `pnpm-workspace.yaml` |
| `maven` | `pom.xml`, `mvnw`, `mvnw.cmd` |
| `composer` | `composer.json`, `composer.lock` |
| `cmake` | `CMakeLists.txt`, `CMakePresets.json`, `CMakeUserPresets.json` |
| `make` | `Makefile`, `makefile`, `GNUmakefile` |
| `just` | `justfile`, `Justfile`, `.justfile` |
| `shadowtree` | `.shadowtree.toml` |
| `taskfile` | `Taskfile.yml`, `Taskfile.yaml`, `taskfile.yml`, `taskfile.yaml` |
| `bazel` | `.bazelrc`, `MODULE.bazel`, `WORKSPACE`, `WORKSPACE.bazel`, `BUILD`, `BUILD.bazel` |
| `docker` | `Dockerfile`, `Dockerfile.*`, `docker-bake.hcl`, `docker-bake.json`, or Docker Compose evidence |
| `docker-compose` | `compose.yml`, `compose.yaml`, `docker-compose.yml`, `docker-compose.yaml` |
| `kubernetes` / `k8s` | `kustomization.yml`, `kustomization.yaml`, `Kustomization`, `Chart.yaml`, `skaffold.yml`, `skaffold.yaml` |
| `pip` | `pip.conf`, `pip.ini`, or a `requirements*.txt` file |
| `uv` | `uv.lock`, `uv.toml` |

#### What the Scan Sees

The builtins share one project scan per command. It honors Git ignore rules
(tracked files always count) and skips `.git`, `node_modules`, and `target`.
From `$HOME`, only home's direct entries count, and a directory its parent
repository ignores produces no evidence.

## Where Skill Content Lives

No harness scans the manager's two stores, so the selection alone decides
whether their skills reach the agent.

### The Manager Home

Skills you write belong in `$HOME/.skills-mgr/skills`; move one there with `a`.
Left in `$HOME/.agents/skills`, a skill loads into every Grok session whatever
its entry says, and is missing from Claude Code entirely.

### The Remote Store

Installed remote skills live in the user cache, under
`skills-mgr/remote-skills`, because `sync` can refetch them. Content is never
executed at install time. A skill over 8192 files or 256 MiB, after
`--exclude` patterns are applied, is rejected. Set `SKILLSMP_API_KEY` to
authenticate SkillsMP requests.

Local edits and `--exclude` patterns for a remote skill are stored in
`$HOME/.skills-mgr/skills/.remote-patches/`, outside the cache, so they can be
tracked with the manager home. They survive refreshes and are removed on
uninstall.

If a patch no longer applies, the error identifies its path. Move that patch
aside to preserve the old edit, then use `skills-mgr edit` to recreate the edit
against the current provider content. Refresh and `sync` retain the patch and
do not resolve a stale edit.

### Placeholders

Enabling a skill from either store writes a stub `SKILL.md` under
`.agents/skills/` and `.claude/skills/` (under `$HOME` in global mode), so the
harness offers its name as a slash command. The stub sets
`disable-model-invocation: true`, so the model never sees it; `list` remains
the only model-facing view. Disabling removes the stub and keeps the content.
A project stub follows only the project's own entry: a project that inherits
relies on the global stub under `$HOME`.

### Reproducing a Selection Elsewhere

A committed `.skills-mgr.json` records enough to refetch each remote skill. On
another machine:

```sh
skills-mgr sync
```

`sync` downloads every remote skill in the global selection, and the project's
own remote skills that are enabled. Downloading does not enable anything. A
failure names the skill, exits nonzero, and leaves selection files unchanged.
Nothing else downloads a skill it has never seen.

If cached content disappears, `sync` refetches it; meanwhile the Installed tab
shows a `[content missing]` row you can uninstall.

## Background Refresh

The interface and CLI commands that read or manage skills may start a
detached background runner, at most once every five minutes. It refreshes
skills.sh metadata, updates
installed remote skills older than three hours, and repairs manager-home
placeholders. It never downloads new skills. Failures go to `refresh.log` in
the user cache `skills-mgr` directory.

Scheduled foreground consumers can invoke `skills-mgr refresh-runner --foreground`
to receive the same diagnostic lines directly on stderr, without writing or
reading that log file. The refresh lock, cache freshness, and exit status semantics
are unchanged; if the lock is busy, the command reports a skipped refresh.

Set `SKILLS_MGR_NO_REFRESH=1` on an invocation to suppress this background
runner. This does not disable selection expressions or
other foreground effects such as migration of a legacy global selection.

## Development

Build a local pair with stable Rust and Go 1.26 or newer:

```sh
mkdir -p bin
cargo build --locked -p skills-mgr-cli --bin skills-mgr --target-dir target
cp target/debug/skills-mgr bin/
go build -o bin/skills-mgr-tui .
./bin/skills-mgr
```

Run `cargo test --locked --workspace` for the Rust library and CLI,
and `shadowtree check` for the Go companion's vet and tests. To exercise both
binaries through a terminal, run `python3 tests/release_smoke.py bin`.
Design notes are in [`doc/`](doc/).

The release workflow builds and smoke-tests the bundles from a version tag.
Pushing a tag builds artifacts but doesn't publish them. To publish, dispatch
the workflow on that tag with `publish` enabled; it releases only after all
target bundles pass.

## License

MIT. See [`LICENSE`](LICENSE).
