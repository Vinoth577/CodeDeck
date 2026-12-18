# M3 validation — HTTP and JSF execution core

## Goal and contract

M3 adds an async, cancellable HTTP foundation and the shared JSF form and
PrimeFaces paginator payload builders. It follows `DECISIONS.md` C12: one
process-wide default request queue, idempotent GET retry only, and single-shot
form POSTs. Validation uses local loopback mock servers only; no live probes or
real submissions were made.

## Public APIs and failure behavior

- `HttpClient::new()` builds a client with an in-memory cookie jar and the
  process-wide rate queue. `HttpClient::with_cookie_store()` accepts a
  caller-owned reqwest cookie store while retaining that global queue.
- `HttpClient::get(Url, &CancellationToken)` buffers a response, coalesces
  identical in-flight GETs in the same client session, and retries transport
  errors plus HTTP 429/502/503/504 up to two times with capped exponential
  backoff. Numeric `Retry-After` seconds are honored within the cap.
- `HttpClient::post_form(Url, fields, &CancellationToken)` sends a form once;
  it does not retry. It returns the response status and body for the caller to
  interpret. Cancellation after transmission begins can leave the remote result
  unknown, so the caller must not assume that a cancelled POST had no effect.
- `HttpResponse` exposes status, headers, bytes, and UTF-8 text decoding.
  Invalid UTF-8 returns `HttpError::Body`; transport, build, cancellation,
  rate configuration, and form failures are typed `HttpError` variants.
- `JsfForm` parses forms, locates ViewState and named controls, builds button
  and partial-Ajax form fields, and resolves form actions against the page URL.
  Missing ViewState or command controls return typed errors.
- `paginator_payload(PaginatorRequest)` produces the PrimeFaces datatable Ajax
  fields and rejects a range with only `first` or only `rows`.
- Default rate limit is burst 2, then one request per second. Cancellation
  interrupts rate waits, retry delays, request waits, and response-body reads.

## Deliverables

- `crates/http/src/{client,form,queue}.rs` implement the transport, JSF form
  engine, paginator payload, global pacing, retry, cancellation, and GET
  coalescing. `crates/http/src/tests.rs` exercises the behavior using loopback
  mocks.
- `reqwest` is configured with `default-features = false`, `cookies`, and
  `rustls-tls`; Tokio and Tokio-util supply async timers and cancellation.
  The resolved dependency tree contains no `openssl-sys` or `native-tls`.
- `DECISIONS.md` C12 records the retry, mutation, queue, and cookie-storage
  boundary. No UI files or reference repositories were changed.

## Test evidence

Commands ran from the repository root on 2026-12-17:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Passed |
| `cargo test --workspace --offline --locked` | Passed; 20 unit tests, 0 failures; doc tests passed |
| `python3 -m unittest discover -s tools -p 'test_*.py'` | Passed; 8 tests |
| `python3 tools/parity.py audit` | Passed; 178 fixtures registered |
| Parser Python/Rust parity compare | Passed; 53/53 matched Python, Rust, and expected |
| Captcha Python/Rust parity compare | Passed; 125/125 matched Python, Rust, and expected |
| `git diff --check` | Passed |
| `cargo tree -p codedeck-http --offline` filtered for `openssl` / `native-tls` | No matches |

The nine M3 unit tests cover form/ViewState extraction, Ajax and paginator
payloads, shared queue defaults, GET status/transport retries, single-shot POST
behavior, cookie handling, in-flight GET coalescing, and queued/in-flight
cancellation. The loopback permission is needed only by these local tests; no
external HTTP host is contacted.

## Known limits

- Cookie persistence remains host-provided and is contracted for M6/C1; the
  default store is in-memory.
- No login flow, editor-specific Save/Run orchestration, polling event stream,
  or FFI API is added here; these belong to later runtime/product milestones.
- Responses are buffered in memory. Numeric `Retry-After` values are handled;
  HTTP-date values are not. Callers must inspect response status themselves.
- Live site behavior remains unverified until separately approved under C7.
