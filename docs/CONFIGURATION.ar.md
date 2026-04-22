# مرجع الإعدادات

<div dir="rtl">

> **ملاحظة:** مسودة ترجمة تحتاج مراجعة.

جميع الإعدادات تأتي من متغيرات البيئة. في بيئة التطوير، يُحمَّل ملف `.env` من جذر المستودع تلقائيًا عبر `dotenvy`. يفشل التطبيق سريعًا عند الإقلاع إذا كانت المتغيرات المطلوبة غير موجودة أو غير صالحة.

## متغيرات إلزامية

| المتغير         | الملاحظات                                                  |
|-----------------|------------------------------------------------------------|
| `DATABASE_URL`  | مسار اتصال Postgres.                                       |
| `JWT_SECRET`    | 32 حرفًا على الأقل. يُستخدم لتوقيع HS256.                  |

## متغيرات اختيارية

| المتغير                   | الافتراضي     | الملاحظات                                                    |
|---------------------------|---------------|--------------------------------------------------------------|
| `APP_ENV`                 | `development` | `development`, `test`, أو `production`.                      |
| `HOST`                    | `0.0.0.0`     | عنوان الربط.                                                 |
| `PORT`                    | `8080`        | منفذ TCP.                                                    |
| `RUST_LOG`                | `info`        | فلتر `tracing-subscriber`.                                   |
| `DB_POOL_MAX_SIZE`        | `10`          | أقصى عدد اتصالات SQLx.                                       |
| `MIGRATE_ON_STARTUP`      | `true` في التطوير / `false` في الإنتاج | تشغيل الهجرات عند الإقلاع.     |
| `JWT_ACCESS_TTL_SECONDS`  | `900`         | 15 دقيقة.                                                    |
| `JWT_REFRESH_TTL_SECONDS` | `604800`      | 7 أيام.                                                      |
| `DOCS_ENABLED`            | `true`        | تشغيل Swagger UI على `/docs`.                                |
| `DEFAULT_LOCALE`          | `en`          | اللغة الاحتياطية.                                            |
| `SUPPORTED_LOCALES`       | `en,ar`       | قائمة وسوم BCP-47 مفصولة بفاصلة.                             |
| `LOCALES_DIR`             | `./locales`   | مجلد ملفات `<locale>/<domain>.ftl`.                          |
| `CORS_ALLOWED_ORIGINS`    | _(فارغ)_       | أصول مفصولة بفاصلة، أو `*`. فارغ = لا عبر-أصل.               |
| `TRUSTED_PROXIES`         | _(فارغ)_       | للاستخدام المستقبلي مع `X-Forwarded-For`.                    |

## توصيات للإنتاج

- اضبط `APP_ENV=production` و `RUST_LOG=info` و `DOCS_ENABLED=false` إلا إذا أردت Swagger UI علنيًا.
- شغّل الهجرات عبر وظيفة مستقلة مع `MIGRATE_ON_STARTUP=false` على التطبيق نفسه.
- ولّد `JWT_SECRET` من مصدر تشفيري آمن (`openssl rand -hex 32`).
- اجعل `CORS_ALLOWED_ORIGINS` ضيّقًا قدر الإمكان.
- استخدم Postgres مُدارًا (RDS, Cloud SQL, Hetzner, Supabase) ما لم يكن لديك قدرة تشغيلية لاستضافته ذاتيًا.

</div>
