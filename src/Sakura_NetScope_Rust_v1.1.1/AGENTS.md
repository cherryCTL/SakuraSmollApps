# AGENTS.md — pointer

Every AI assistant working on Sakura NetScope reads `agent/AGENTS.md`
first, then `agent/docs/SESSION_STATE.md`. All agent-facing documentation
lives in the project's `agent/` folder (Blueprint §23.11): the rules, the
architecture map, the platform record, the session ledger, the ONE active
family Blueprint (`agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md`) and the Agent
Pack documents. The project root keeps only the human-facing files
(`README.md`, `CHANGELOG.md`) and the build pair (`build.sh` + `build.md`).
This pointer intentionally duplicates no rules.
