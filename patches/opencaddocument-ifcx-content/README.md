# OpenCADDocument initializer for IfccadDocument.ifcx

The viewer pins OpenCADDocument
[`702f37af`](https://github.com/HakanSeven12/opencaddocument/commit/702f37af49dfc73f7c89e1feaf29222bb384b861).
Its dimension graphics helper constructs a resource-only drawing using a Rust
struct literal. [This one-line patch](702f37a.patch) initializes the additional
content to an empty value for that temporary drawing. It does not implement
conversion of IFCX data through OpenCADDocument.

For local verification, use a separate source copy of that exact commit,
apply the patch at its root with `git apply` and set Cargo's `paths` in the
worktree's ignored `.cargo/config.toml`. For example, with the patched copy
under `.superpowers/reviews/ifcx-document/document-702f37a`, use the following setting.

```toml
paths = [".superpowers/reviews/ifcx-document/document-702f37a"]
```

Check `cargo tree --workspace --locked -i opencaddocument` for the local
path. The lockfile and dependency features stay unchanged. Never edit the
Cargo cache. A clean checkout needs a compatible upstream revision before
this model change can land. Remove the local override and requalify the
pair when that revision is available.
