# البدء

<div dir="rtl">

> **ملاحظة:** مسودة ترجمة تحتاج مراجعة.

يأخذك هذا الدليل من نسخة جديدة من المستودع إلى API يعمل ومصادق ومحلّي في أقل من دقيقتين على جهاز يحتوي على Docker و Git.

## المتطلبات

- Git
- Docker + Docker Compose (الإصدار 2)

لا تحتاج إلى تثبيت Rust لتشغيل القالب — فقط إذا كنت تريد التطوير عليه.

## الاستنساخ والإعداد

```bash
git clone https://github.com/monzeromer-lab/rust-api-starter.git my-api
cd my-api
cp .env.example .env
```

افتح ملف `.env` واضبط `JWT_SECRET` على قيمة عشوائية بطول 32 حرفًا على الأقل. القيم الافتراضية الأخرى كافية لبيئة التطوير.

## التشغيل

```bash
docker compose up --build
```

هذا يشغّل حاوية Postgres، ويبني الـ API ويشغّله. في أول تشغيل تستغرق خطوة بناء Rust بضع دقائق، والتشغيلات اللاحقة تستفيد من الـ cache.

عندما ترى رسالة `http server listening`، افتح:

- واجهة Swagger: <http://localhost:8080/docs>
- نقطة فحص الحياة: <http://localhost:8080/health>
- نقطة فحص الجاهزية: <http://localhost:8080/ready>

## اختبار سريع

سجّل حساب، سجّل الدخول، واقرأ بيانات المستخدم الحالي:

```bash
# التسجيل
curl -X POST http://localhost:8080/auth/register \
  -H 'content-type: application/json' \
  -d '{"email":"ada@example.com","password":"strong-pass-9"}'

# تسجيل الدخول
ACCESS=$(curl -s -X POST http://localhost:8080/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"ada@example.com","password":"strong-pass-9"}' \
  | jq -r .access_token)

# استدعاء محمي
curl http://localhost:8080/users/me -H "authorization: Bearer $ACCESS"
```

## تجربة المسار العربي

كل رسائل الأخطاء والتحقق مترجمة. أرسل `Accept-Language: ar` مع أي طلب:

```bash
curl -X POST http://localhost:8080/auth/register \
  -H 'content-type: application/json' \
  -H 'accept-language: ar' \
  -d '{"email":"ada@example.com","password":"x"}'
```

يحتوي جسم الاستجابة على `message` بالعربية، ويحمل الحقل `locale` اللغة المستخدمة، وترجع الاستجابة بترويسة `Content-Language` تعكس اللغة المحلّة.

## التطوير بدون Docker

إذا كنت تفضل تشغيل الـ API على جهازك مع تشغيل قاعدة البيانات فقط في Docker:

```bash
docker compose up -d postgres
cargo run --bin rust-api-starter
```

يمكنك استخدام `cargo watch -x run` للحصول على إعادة تحميل تلقائية.

## الخطوات التالية

- أضف نطاق (domain) جديدًا — انظر [ADDING_A_DOMAIN.md](ADDING_A_DOMAIN.md).
- انشر على خادم حقيقي — انظر [DEPLOYMENT.ar.md](DEPLOYMENT.ar.md).
- ترجم إلى لغة جديدة — انظر [I18N_GUIDE.ar.md](I18N_GUIDE.ar.md).

</div>
