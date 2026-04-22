# Adding a language

The template ships with English and Arabic. Adding another language is a filesystem-and-config operation — no Rust changes required.

## Steps

1. **Pick a BCP-47 tag.** Examples: `fr`, `es`, `de`, `tr`, `ur`. Use `fr-CA` if you need region-specific variants.

2. **Create the locale directory** under `locales/`:

   ```bash
   mkdir -p locales/fr
   ```

3. **Copy the English templates as a starting point:**

   ```bash
   cp locales/en/errors.ftl locales/fr/
   cp locales/en/validation.ftl locales/fr/
   cp locales/en/auth.ftl locales/fr/
   ```

4. **Translate the right-hand side of each `=`.** Keep the keys identical across locales — the CI job `i18n parity` fails if keys diverge.

   ```
   # locales/fr/errors.ftl
   error-not-found = { $resource } est introuvable
   error-unauthorized = Authentification requise
   ```

5. **Add the tag to `SUPPORTED_LOCALES`:**

   ```
   # .env or deployment secret
   SUPPORTED_LOCALES=en,ar,fr
   ```

6. **Restart the app.** Requests sent with `Accept-Language: fr` will now receive French responses; missing keys fall back to English automatically.

## Plural rules

Fluent handles plural rules per CLDR. For keys that need plural forms, use Fluent's `{ $count ->` syntax:

```
# locales/en/notifications.ftl
unread-count =
    { $count ->
        [one] You have 1 unread message
       *[other] You have { $count } unread messages
    }

# locales/ar/notifications.ftl
unread-count =
    { $count ->
        [zero] لا توجد رسائل غير مقروءة
        [one] لديك رسالة واحدة غير مقروءة
        [two] لديك رسالتان غير مقروءتين
        [few] لديك { $count } رسائل غير مقروءة
        [many] لديك { $count } رسالة غير مقروءة
       *[other] لديك { $count } رسالة غير مقروءة
    }
```

Fluent picks the correct form automatically based on the locale's CLDR plural rules.

## Key naming conventions

- Use hyphen-separated lowercase words.
- Group by domain: `error-*`, `validation-*`, `auth-*`.
- Keep keys stable across versions — client code may switch on error `code`s.

## Testing a new locale

1. Write a message that references a new key, add the key to both `locales/en/` and `locales/<new>/`.
2. Restart the app.
3. `curl -H 'accept-language: <tag>' http://localhost:8080/...`

If a key is missing in the new locale, the app falls back to English and logs a `missing translation` warning, which helps you find gaps.

## CI gate

`.github/workflows/ci.yml` includes an `i18n parity` job that fails the build if any locale is missing keys present in another. Use that signal to catch incomplete translations before they ship.
