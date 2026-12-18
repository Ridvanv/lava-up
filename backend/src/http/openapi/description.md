Two ways to authenticate; a request uses exactly one.

**Browsers (`session_cookie`):** POST /api/v1/auth/login sets the session, refresh and CSRF cookies. Send the CSRF token in the `X-CSRF-Token` header on every POST/PUT/PATCH/DELETE. When a call returns 401, call POST /api/v1/auth/refresh and retry.

**Desktop app and other non-browser clients (`bearer_token`):** POST /api/v1/auth/token returns an access and a refresh token in the body. Send `Authorization: Bearer <access_token>`; no CSRF token is needed. When a call returns 401, call POST /api/v1/auth/token/refresh with the refresh token and retry. Keep the refresh token in OS-protected storage. Each refresh token works once.

**Two-factor authentication:** when it is on, login answers `status: two_factor_required` with a `challenge_token`. Finish at /auth/login/two-factor (browser) or /auth/token/two-factor (native) with a 6-digit `code` or a `recovery_code`.

Errors use the `ErrorResponse` shape with a stable `code`. Lists are cursor-paginated: pass `next_cursor` as `cursor`. Timestamps are RFC 3339 in UTC.

**Live updates:** this document covers REST only. The `lavaup.live.v1.LiveService.Watch` server stream is a typed Connect RPC mounted at `/api/v1/rpc`. Its requests, events and canonical error codes are the checked-in `backend/proto/lavaup/live/v1/live.proto` contract; REST remains the source of truth for stored resources and all writes.
