# H · Programming Rules

## H.1 Apply a short implementation checklist to real boundaries

Make code validate inputs, maintain clear ownership, preserve protected state on failure and use only necessary authority. Review checklists in the context of each interface, choosing test data that exposes expected decision points without involving real users or secrets.

## H.2 Manage evidence, responsibility and changes together

Assign owners for design and testing, preserve release rationale, and rerun relevant checks when requirements or dependencies change. A process should make ordinary updates safer rather than relying on memory. Record concrete findings and who will close them before release.

## Check the rule on a simple release

A new dependency changes the service’s configuration defaults. The developer runs positive and denial tests with synthetic identities; the release owner records results and the rollback plan. A passing unit test alone does not verify the default access policy in the assembled service.

