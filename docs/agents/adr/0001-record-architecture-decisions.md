# 0001: Record architecture decisions

## Status

Accepted.

## Context

Architecture decisions are easy to lose. Code shows what was built, not why, and chat history is not part of the repository.

## Decision

Record every decision that changes a boundary, a dependency, or a long-lived structure as a short ADR in `docs/agents/adr/`.

An ADR has a number, a title, a status, and three sections: context, decision, consequences. Keep it short. Supersede an ADR with a new one instead of rewriting history.

## Consequences

The repository carries a small amount of prose that explains the shape of the code. Reviewers can see why a choice was made, and agents get the same context as humans.
