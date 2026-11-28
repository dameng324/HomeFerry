# HomeFerry specifications

Start with the [current contract index](current/README.md). Read the relevant contract, then the feature for the change you are working on. The [feature index](features/README.md) provides dated specifications and a lookup for the original feature numbers. The [product improvements](features/README.md#product-improvements) and [open-source readiness proposals](features/README.md#open-source-readiness) are listed in priority order.

| Location | Purpose |
| --- | --- |
| [`current/`](current/README.md) | Implemented behavior, compatibility boundaries and verified contracts. |
| [`features/`](features/README.md) | Approved scope, proposals under review and historical design decisions. |
| [`research/`](research/README.md) | Upstream sources, observations and conclusions that still need verification. |
| [`docs/`](../docs/) | Operator instructions, manual acceptance procedures and the roadmap. |

## Feature lifecycle

Use `features/YYYY-MM-DD-short-name/spec.md` with the drafting date and a descriptive name. Record the problem, scope, requirements, non-goals, compatibility or recovery impact, acceptance criteria and open decisions. Use `design.md` and `validation.md` alongside `spec.md` when the material warrants a separate file. Start with the [feature template](features/template.md).

| Status | How it applies |
| --- | --- |
| `Draft` | The proposal is available for review. Record open decisions and blockers. |
| `Approved` | The user has authorized a defined implementation scope. Record the date, approved scope and unresolved items. |
| `Implemented` | The approved scope has been implemented and verified. Link the current contract and the actual validation results, including checks still pending. |
| `Superseded` | A later feature or contract replaced this record. Link to the replacement and preserve the historical evidence. |

A direct request to implement authorizes its stated scope. A request to investigate or write a proposal leaves implementation in `Draft`. Amend the feature and seek confirmation before changing approved external behavior, data semantics, recovery behavior or delivery scope. Routine implementation choices inside the approved scope can proceed.

When code and specifications disagree, establish whether the implementation has a defect or the document has fallen behind a verified change. Record the distinction before reconciling them. Update the current contract by domain as part of delivery. Keep approval, automated tests, independent software interoperability, real-account results, and hardware results distinguishable. See the [validation guide](current/validation.md) and [repository maintenance rules](../AGENTS.md).

## Recent work

| Feature | Status | Current contract |
| --- | --- | --- |
| [Specification workflow migration](features/2026-11-26-spec-workflow/spec.md) | Implemented | [This guide](#feature-lifecycle) |
| [Docker build caches](features/2026-11-26-docker-build-caches/spec.md) | Implemented | [Deployment](current/deployment.md#local-preview-images) |
| [Xiaomi QR long polling on NAS](features/2026-11-26-xiaomi-qr-long-polling/spec.md) | Implemented | [Xiaomi account authorization](current/authentication.md) |
| [NAS dashboard bind address and login](features/2026-11-26-nas-dashboard-bind-and-login/spec.md) | Implemented | [Dashboard login](current/dashboard.md#dashboard-login) |
