use super::fixtures::{file_code, project, session};
#[cfg(not(feature = "entity-map"))]
#[test]
fn requires_entity_map_build() {
    let dir = project();
    let mut s = session(&dir, true);
    let err = s.load_codebase().unwrap_err().to_string();
    assert!(
        err.contains("entity-map"),
        "error should name the feature: {err}"
    );
}

#[cfg(not(feature = "entity-map"))]
#[test]
fn direct_render_requires_entity_map() {
    let dir = project();
    let s = session(&dir, true);
    let err = s.render_prompt(&s.build_template_data()).unwrap_err();
    assert!(err.to_string().contains("entity-map"));
}

#[test]
fn disabled_keeps_original_source() {
    let dir = project();
    let mut s = session(&dir, false);
    s.load_codebase().unwrap();
    let code = file_code(&s, "calc.py");
    assert!(code.contains("return a + b"), "{code}");
}
