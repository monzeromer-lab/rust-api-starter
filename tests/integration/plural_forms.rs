//! Plural-form tests for English (one/other) and Arabic (zero/one/two/few/many/other).
//!
//! Uses a temporary Fluent resource so the test is self-contained and does
//! not require any production translation files to carry plural-specific
//! keys. Proves the `fluent` dependency handles CLDR plurals correctly for
//! both locales.

use fluent::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::{langid, LanguageIdentifier};

fn build_bundle(lang: LanguageIdentifier, src: &str) -> FluentBundle<FluentResource> {
    let resource = FluentResource::try_new(src.to_string()).expect("parse ftl");
    let mut bundle = FluentBundle::new(vec![lang]);
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).expect("add resource");
    bundle
}

fn format(bundle: &FluentBundle<FluentResource>, key: &str, count: i64) -> String {
    let mut args = FluentArgs::new();
    args.set("count", FluentValue::from(count));
    let msg = bundle.get_message(key).expect("msg");
    let pattern = msg.value().expect("value");
    let mut errors = Vec::new();
    bundle
        .format_pattern(pattern, Some(&args), &mut errors)
        .into_owned()
}

#[test]
fn english_plural_rules_fire() {
    let src = r#"
unread-count =
    { $count ->
        [one] 1 unread message
       *[other] { $count } unread messages
    }
"#;
    let b = build_bundle(langid!("en"), src);
    assert_eq!(format(&b, "unread-count", 0), "0 unread messages");
    assert_eq!(format(&b, "unread-count", 1), "1 unread message");
    assert_eq!(format(&b, "unread-count", 2), "2 unread messages");
    assert_eq!(format(&b, "unread-count", 11), "11 unread messages");
    assert_eq!(format(&b, "unread-count", 100), "100 unread messages");
}

#[test]
fn arabic_plural_rules_fire() {
    // Arabic has six CLDR forms: zero, one, two, few, many, other.
    // CLDR plural rules for Arabic (cardinal):
    //   zero  : n = 0
    //   one   : n = 1
    //   two   : n = 2
    //   few   : n % 100 ∈ 3..=10
    //   many  : n % 100 ∈ 11..=99
    //   other : everything else (e.g. n = 100, 200, ...)
    let src = r#"
unread-count =
    { $count ->
        [zero] لا توجد رسائل
        [one] رسالة واحدة
        [two] رسالتان
        [few] { $count } رسائل
        [many] { $count } رسالة
       *[other] { $count } رسالة
    }
"#;
    let b = build_bundle(langid!("ar"), src);
    assert_eq!(format(&b, "unread-count", 0), "لا توجد رسائل");
    assert_eq!(format(&b, "unread-count", 1), "رسالة واحدة");
    assert_eq!(format(&b, "unread-count", 2), "رسالتان");
    assert_eq!(format(&b, "unread-count", 5), "5 رسائل"); // few
    assert_eq!(format(&b, "unread-count", 11), "11 رسالة"); // many
    assert_eq!(format(&b, "unread-count", 100), "100 رسالة"); // other
}
