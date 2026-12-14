use serialize_to_javascript::Template;

#[derive(Template)]
pub struct Foo<'a> {
    foo1: &'a str,
    foo2: usize,
    #[raw]
    foo3: &'static str,
}

#[test]
fn renders_only_placeholders_in_the_original_template() -> serialize_to_javascript::Result<()> {
    let fields = Foo {
        foo1: "See __TEMPLATE_foo2__ and __RAW_foo3__",
        foo2: 7,
        foo3: "__TEMPLATE_foo1__",
    };
    let rendered = fields.render(
        "__TEMPLATE_foo1__ __RAW_foo3____TEMPLATE_foo2__ ___TEMPLATE_foo2__ __unknown__",
        &Default::default(),
    )?;
    assert_eq!(
        rendered.into_string(),
        r#"JSON.parse('"See __TEMPLATE_foo2__ and __RAW_foo3__"') __TEMPLATE_foo1__JSON.parse('7') _JSON.parse('7') __unknown__"#
    );
    Ok(())
}
