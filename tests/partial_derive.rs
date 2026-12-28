use optifier as opt;
use optifier::partial_derive;

#[derive(optifier::Partial)]
#[optifier::partial_derive(Default, Debug, Clone, PartialEq)]
#[allow(dead_code)]
struct NamespacedConfig {
    some_field: String,
    another_field: i64,
}

#[derive(optifier::Partial)]
#[::optifier::partial_derive(Default, Debug, PartialEq)]
#[allow(dead_code)]
struct LeadingColonConfig {
    value: i32,
}

#[derive(optifier::Partial)]
#[partial_derive(Default, Debug, PartialEq)]
#[allow(dead_code)]
struct ImportedConfig {
    value: i32,
}

#[derive(opt::Partial)]
#[opt::partial_derive(Default, Debug, PartialEq)]
#[allow(dead_code)]
struct AliasedConfig {
    value: i32,
}

#[optifier::partial_derive(Default, Debug, PartialEq)]
#[derive(optifier::Partial)]
#[allow(dead_code)]
struct AttrBeforeDeriveConfig {
    value: i32,
}

#[optifier::partial_derive(Default)]
#[derive(optifier::Partial)]
#[optifier::partial_derive(Debug, PartialEq)]
#[allow(dead_code)]
struct MultipleAttrsConfig {
    value: i32,
}

#[derive(optifier::Partial)]
#[optifier::partial_derive(std::fmt::Debug, core::default::Default, PartialEq)]
#[allow(dead_code)]
struct QualifiedTraitsConfig {
    value: i32,
}

#[derive(optifier::Partial)]
#[optifier::partial_derive(Default, PartialEq, Debug)]
#[derive(Debug)]
#[allow(dead_code)]
struct WithTrailingDeriveConfig {
    value: i32,
}

#[test]
fn namespaced_partial_derive_works() {
    let partial = NamespacedConfigPartial::default();
    assert_eq!(partial.some_field, None);
    assert_eq!(partial.another_field, None);
    assert_eq!(partial.clone(), partial);
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn leading_colon_partial_derive_works() {
    let partial = LeadingColonConfigPartial::default();
    assert_eq!(partial, LeadingColonConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn imported_partial_derive_works() {
    let partial = ImportedConfigPartial::default();
    assert_eq!(partial, ImportedConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn aliased_partial_derive_works() {
    let partial = AliasedConfigPartial::default();
    assert_eq!(partial, AliasedConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn attr_before_derive_works() {
    let partial = AttrBeforeDeriveConfigPartial::default();
    assert_eq!(partial, AttrBeforeDeriveConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn multiple_partial_derive_attrs_work() {
    let partial = MultipleAttrsConfigPartial::default();
    assert_eq!(partial, MultipleAttrsConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn qualified_trait_paths_work() {
    let partial = QualifiedTraitsConfigPartial::default();
    assert_eq!(partial, QualifiedTraitsConfigPartial { value: None });
    assert!(!format!("{:?}", partial).is_empty());
}

#[test]
fn trailing_derive_after_partial_derive_works() {
    let partial = WithTrailingDeriveConfigPartial::default();
    assert_eq!(partial, WithTrailingDeriveConfigPartial { value: None });
    let orig = WithTrailingDeriveConfig { value: 1 };
    assert!(!format!("{:?}", orig).is_empty());
}
