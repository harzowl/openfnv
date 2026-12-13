# 0001 Record architecture decisions

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

OpenFNV is starting over with a new implementation strategy: the public decompilation is used to establish behaviour, and the Rust code is an independent, organised implementation of that behaviour. Many choices are costly to reverse: the crate graph, the object model, the renderer boundary, the physics replacement and the save format.

A future contributor will need to know why a choice was made, not only what the code does. Issues disappear from view; a decision log stays searchable.

## Decision

We record every hard-to-reverse decision in `docs/adr/` as a numbered Markdown file.

- A decision gets an ADR when it is costly to reverse, surprising without context, and the result of a real trade-off.
- The ADR states the context, the decision, the alternatives and the consequences.
- The decision's investigation and discussion live in its issue. The ADR is the durable summary and links to the issue.
- An ADR is immutable once accepted. A later decision supersedes it with a new ADR; it does not edit history.

The template:

```markdown
# NNNN Title

- **Status:** Proposed | Accepted | Superseded by NNNN
- **Date:** YYYY-MM-DD

## Context

The forces at play.

## Decision

What we will do.

## Alternatives

What we considered and why we rejected it.

## Consequences

What becomes easier, harder, or impossible.
```

## Alternatives

- Keep decisions only in issues. Issue trackers are good for discussion but poor for a durable, ordered record.
- Keep decisions in code comments. They are invisible outside the module and mix rationale with implementation.
- Keep a single long design document. It grows stale and becomes hard to cite.

## Consequences

- The decision log is easy to browse and link.
- Each decision has one home; the map, issues and docs point at it.
- Writing an ADR costs time, so we only do it for decisions that meet the three conditions.
