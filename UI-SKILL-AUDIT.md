# Kasora — local agent skill audit and activation

Run from the Kasora repository root in a terminal on the user's laptop. These are inspection commands, not installation commands. No local laptop access was available when this pack was authored.

## 1. Discover existing skills
Prefer the active agent's skill registry and documented configuration. If a skills CLI is already installed and trusted, inspect `skills --help` and `skills list --help`; use the supported list commands for project and global scope (commonly `skills list` and `skills list -g`). If only npx is available, note that `npx skills ...` may fetch and execute a package; ask before doing that. Do not run an installer as an audit.

macOS/Linux (common paths; not exhaustive):

```sh
for d in .agents/skills .codex/skills .claude/skills .cursor/skills .gemini/skills .opencode/skills "$HOME/.agents/skills" "$HOME/.codex/skills" "$HOME/.claude/skills" "$HOME/.cursor/skills" "$HOME/.gemini/skills" "$HOME/.config/opencode/skills"; do
  if [ -d "$d" ]; then printf '\n--- %s ---\n' "$d"; find -L "$d" -maxdepth 4 -name SKILL.md -print; fi
done
```

Windows PowerShell:

```powershell
$dirs = @('.agents/skills','.codex/skills','.claude/skills','.cursor/skills','.gemini/skills','.opencode/skills',"$HOME/.agents/skills","$HOME/.codex/skills","$HOME/.claude/skills","$HOME/.cursor/skills","$HOME/.gemini/skills","$HOME/.config/opencode/skills")
foreach ($d in $dirs) { if (Test-Path $d) { Write-Output "--- $d ---"; Get-ChildItem -Path $d -Filter SKILL.md -Recurse -Depth 4 -File -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName } }
```

Also inspect custom agent roots, CODEX_HOME if configured, plugin registries and trusted symlink targets as applicable. Read frontmatter and relevant skill content to confirm identity; folder name alone is insufficient. Deduplicate aliases. Do not follow links outside expected skill roots without checking the target.

Inspect package.json, lockfile and package manager. For npm projects, `npm ls motion framer-motion react tailwindcss --depth=0` can report installed direct dependencies; a nonzero status may indicate missing packages or tree issues. Check actual imports and versions, not just manifests. Use equivalent existing package manager commands for pnpm/bun/yarn.

## 2. Audit report template
| Item | Status | Local evidence | Action |
|---|---|---|---|
| UI/UX Pro Max | NOT VERIFIED | — | discover |
| gemini-frontend-design | NOT VERIFIED | — | discover |
| Impeccable | NOT VERIFIED | — | discover |
| baseline-ui | NOT VERIFIED | — | discover |
| Anti-Slop | NOT VERIFIED | — | discover |
| motion / framer-motion | NOT VERIFIED | — | inspect packages |
| kasora-ui-ux | NOT VERIFIED | — | confirm copied/registered |

## 3. Optional installation, only after audit and user approval
Use current official instructions and review repository/package provenance before execution. Prefer project-scoped installation and existing package manager. Do not run all commands blindly. For skills already installed, skip. Verified reference examples:

```sh
npx skills add https://github.com/google-gemini/demolab --skill gemini-frontend-design
npx skills add https://github.com/ibelick/skills --skill baseline-ui
npx skills add miqdadbadjuber/anti-slop
```

For UI/UX Pro Max and Impeccable, consult https://uupm.cc/ and https://impeccable.style/ for the current agent-specific install procedure. For a new Motion dependency, use the official Motion installation guide and existing package manager (npm example: `npm install motion`, import from `motion/react`); if framer-motion is already compatible, keep it unless migration is approved. The npm package page supplied by the user returned HTTP 403 during research; official Motion documentation was used instead.

## 4. Activate custom skill
Copy DESIGN.md and UI-SKILL-AUDIT.md into repository root, and copy `.agents/skills/kasora-ui-ux/SKILL.md` into the corresponding project skill directory. Confirm the active agent supports that location; if not, copy/register in its documented skill path instead. Merge the following into existing AGENTS.md, never overwrite framework instructions:

> For every Kasora frontend or UI/UX task, read DESIGN.md and activate kasora-ui-ux. Discover installed skills using UI-SKILL-AUDIT.md, reuse compatible skills, and verify actual mobile and desktop rendering. Missing external skills do not block implementation. Obtain approval before new installations. Report actual tests and limitations.

## 5. Prompt for local coding agent

Activate kasora-ui-ux and read DESIGN.md and UI-SKILL-AUDIT.md. Audit the skills and packages already installed on this machine and in this repository. Report concrete evidence and do not reinstall anything already available. If an external skill is missing, continue using the Kasora design contract and list optional installation separately. Inspect the Laravel Rust repository and implement a production-oriented mobile-first application shell and financial dashboard using actual framework APIs and existing frontend primitives. Preserve working business logic. Build desktop sidebar and native-like mobile bottom navigation, responsive transaction lists and forms, accessible states, and light/dark themes. Render and review the requested viewports, run existing project tests, and report verified results, screenshots if available, and remaining blockers. Do not claim implementation or device tests that have not been executed.
