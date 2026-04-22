# rust-api-starter

<div dir="rtl">

قالب API جاهز للإنتاج مبني بلغة Rust مع دعم متكامل للعربية والإنجليزية.

> **ملاحظة:** هذه الترجمة العربية مسودة أولية وتحتاج إلى مراجعة من متحدث أصلي قبل الإصدار النهائي.

| [English](README.md) | **العربية** |
|:-:|:-:|

## المزايا

- **مساحة عمل Cargo مكونة من 7 صناديق (crates)** — مع تسلسل هرمي صارم للتبعيات يتحقق منه المترجم.
- **تدويل (i18n) من الدرجة الأولى** باستخدام Mozilla Fluent. اللغتان العربية والإنجليزية مدمجتان من البداية، وإضافة لغة جديدة تتم عبر إنشاء مجلد واحد.
- **المصادقة** — تسجيل المستخدمين، تسجيل الدخول، JWT access tokens، تدوير refresh tokens مع كشف إعادة الاستخدام، وتجزئة كلمات المرور بـ argon2id.
- **الصلاحيات** — دوران `user` و`admin`، ومستخرج `AdminOnly` جاهز.
- **PostgreSQL + SQLx** — تجميع اتصالات، هجرات (migrations) مدمجة في الملف التنفيذي، ودعم المعاملات.
- **OpenAPI 3.0** مولّدة من أنواع Rust عبر `utoipa`، مع واجهة Swagger UI على `/docs`.
- **صلابة الإنتاج** — سجلات منظمة، رؤوس أمان، CORS قابل للإعداد، حد للطلبات لكل مسار، وإيقاف آمن.
- **حاويات جاهزة** — Dockerfile متعدد المراحل بحجم أقل من 100 ميجابايت، و`docker-compose` للتطوير والإنتاج.
- **اختبارات تكامل** — HTTP حقيقي، Postgres حقيقي، تغطي المصادقة والمستخدمين والتدويل وحد الطلبات.

## البدء السريع

```bash
git clone https://github.com/monzeromer-lab/rust-api-starter.git my-api
cd my-api
cp .env.example .env                  # عدّل JWT_SECRET و DATABASE_URL
docker compose up --build             # يشغّل Postgres والـ API
open http://localhost:8080/docs       # واجهة Swagger
```

### مثال على التدويل

```bash
# بالإنجليزية (الافتراضي)
curl -s -X POST http://localhost:8080/auth/register \
    -H 'content-type: application/json' \
    -d '{"email":"ada@example.com","password":"strong-pass-9"}'

# بالعربية — نفس شكل الاستجابة، لكن الرسالة مترجمة
curl -s -X POST http://localhost:8080/auth/register \
    -H 'content-type: application/json' \
    -H 'accept-language: ar' \
    -d '{"email":"ada@example.com","password":"strong-pass-9"}'
# → { "error": { "code": "conflict", "message": "User موجود بالفعل", "locale": "ar" } }
```

## الوثائق

| الموضوع | العربية | English |
|---|---|---|
| البدء | [GETTING_STARTED.ar.md](docs/GETTING_STARTED.ar.md) | [GETTING_STARTED.md](docs/GETTING_STARTED.md) |
| مرجع الإعدادات | [CONFIGURATION.ar.md](docs/CONFIGURATION.ar.md) | [CONFIGURATION.md](docs/CONFIGURATION.md) |
| النشر | [DEPLOYMENT.ar.md](docs/DEPLOYMENT.ar.md) | [DEPLOYMENT.md](docs/DEPLOYMENT.md) |
| إضافة لغة | [I18N_GUIDE.ar.md](docs/I18N_GUIDE.ar.md) | [I18N_GUIDE.md](docs/I18N_GUIDE.md) |
| الأسئلة الشائعة | [FAQ.ar.md](docs/FAQ.ar.md) | [FAQ.md](docs/FAQ.md) |

الوثائق الموجّهة للمطورين (البنية، إضافة نطاق جديد، الاختبار، الأمان، المساهمة) متاحة بالإنجليزية فقط تحت مجلد `docs/`.

## الترخيص

مزدوج الترخيص: [MIT](LICENSE-MIT) أو [Apache-2.0](LICENSE-APACHE) حسب اختيارك.

</div>
