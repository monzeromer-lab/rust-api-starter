# English — HTTP error messages.
# Keys are stable; referenced by AppError variants via their `code()`.

error-not-found = { $resource } was not found
error-unauthorized = Authentication required
error-forbidden = You don't have permission for this action
error-conflict = { $resource } already exists
error-bad-request = The request was invalid
error-rate-limited =
    You have made too many requests.
    Please try again in { $retry_after } seconds.
error-internal = An unexpected error occurred
error-validation = Validation failed
