# وصفات النشر

<div dir="rtl">

> **ملاحظة:** مسودة ترجمة تحتاج مراجعة.

يُنتج القالب ملفًا تنفيذيًا واحدًا، وصورة Docker واحدة، وبعض ملفات YAML. تشرح هذه الوثيقة كيفية نقل هذه الأدوات من جهازك إلى API يعمل في الإنتاج عبر ثلاثة سيناريوهات شائعة.

## قبل النشر

- ولّد `JWT_SECRET` للإنتاج: `openssl rand -hex 32`.
- اختر مزوّد Postgres. الخيارات المُدارة مُستحسنة.
- قرّر هل تريد إظهار Swagger UI علنيًا (`DOCS_ENABLED=false` هو المحافظ للواجهات العامة).
- عطّل `MIGRATE_ON_STARTUP` وشغّل الهجرات كمهمة منفصلة.

## الوصفة 1: VPS مع Docker Compose

الهدف: خادم VPS واحد (DigitalOcean, Hetzner, Contabo, Linode).

```bash
ssh user@your-server
git clone https://github.com/yourname/my-api.git && cd my-api

cat > .env.prod <<'EOF'
POSTGRES_PASSWORD=<random>
JWT_SECRET=<openssl rand -hex 32>
TRUSTED_PROXIES=
EOF

docker compose -f docker-compose.yml -f docker-compose.prod.yml --env-file .env.prod up -d
```

ضع nginx أو Caddy كوكيل عكسي للحصول على TLS. مثال Caddyfile:

```
api.example.com {
  reverse_proxy localhost:8080
}
```

Caddy يتعامل مع شهادات Let's Encrypt تلقائيًا.

## الوصفة 2: Fly.io

```bash
fly launch --no-deploy
fly postgres create
fly postgres attach <app-db>
fly secrets set JWT_SECRET=$(openssl rand -hex 32) APP_ENV=production DOCS_ENABLED=false
fly deploy
```

فحوصات Fly تعمل مع `/health` من البداية. أضف `checks.http.path = "/ready"` في `fly.toml` لفحص جاهزية أعمق.

## الوصفة 3: Railway / Render / PaaS مشابه

أي منصة تنشر الحاويات تعمل:

1. وصّل المنصة بالمستودع.
2. اضبط متغيرات البيئة (راجع [CONFIGURATION.ar.md](CONFIGURATION.ar.md)).
3. أرفق Postgres مُدارًا واربط مساره بـ `DATABASE_URL`.
4. افتح المنفذ 8080.

## هجرات قاعدة البيانات

الهجرات مدمجة في الملف التنفيذي عبر `sqlx::migrate!`. في الإنتاج يُفضّل:

```bash
MIGRATE_ON_STARTUP=true docker run --rm --env-file .env.prod myregistry/rust-api-starter
```

ثم شغّل التطبيق مع `MIGRATE_ON_STARTUP=false`.

## التحديث بدون توقف

- استخدم نشرًا متدرجًا (rolling deploy).
- الخادم يستمع لـ SIGTERM ويستنزف الطلبات الجارية حتى `shutdown_timeout` (30 ثانية).
- حافظ على توافق رجعي للهجرات أثناء فترة التداخل.

## المراقبة

- السجلات بصيغة JSON في الإنتاج (يتحكم بها `APP_ENV`).
- كل طلب له رأس `X-Request-Id` يظهر في السجلات المنظمة.
- استخدم `/health` لفحوصات موازن الأحمال، و`/ready` لفحوصات الجاهزية.

</div>
