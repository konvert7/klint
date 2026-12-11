mod common;
mod complexity_support;
mod function_length_support;

use function_length_support::*;

fn row(line: u64, name: &str, count: u64) -> (u64, String, u64) {
    (line, name.to_string(), count)
}

#[test]
fn cpp_counts_statements_and_skips_initializer_braces() {
    let source = "void f() {\n    a();\n    b();\n}\n";
    assert_eq!(rows_for("a.cpp", source, false), vec![row(1, "f", 2)]);
    let init = "void f() {\n    std::vector<int> v{\n        1,\n        2,\n    };\n    g();\n}\n";
    assert_eq!(rows_for("a.cpp", init, false), vec![row(1, "f", 4)]);
}

#[test]
fn cpp_comment_and_blank_lines_count_unless_skipped_like_other_languages() {
    let source = "void f() {\n    a();\n    // c\n\n    b();\n}\n";
    assert_eq!(rows_for("a.cpp", source, false), vec![row(1, "f", 4)]);
    assert_eq!(rows_for("a.cpp", source, true), vec![row(1, "f", 2)]);
}

#[test]
fn cpp_multi_line_strings_count_once() {
    let source = "void f() {\n    auto s = R\"(a\nb\nc)\";\n    auto t = \"a\\\n\\tb\";\n    char c = '\\\n\\n';\n    g();\n}\n";
    assert_eq!(rows_for("a.cpp", source, false), vec![row(1, "f", 4)]);
}

#[test]
fn cpp_names_methods_by_their_declarator() {
    let source = "class Foo {\n    int bar() {\n        a();\n        b();\n    }\n    ~Foo() {\n        a();\n        b();\n    }\n};\nint& Foo::baz() const {\n    a();\n    return x;\n}\nbool operator==(A a, A b) {\n    a();\n    return true;\n}\ntemplate <typename T> T* make() {\n    a();\n    return nullptr;\n}\n";
    assert_eq!(
        rows_for("a.hpp", source, false),
        vec![
            row(2, "bar", 2),
            row(6, "~Foo", 2),
            row(11, "Foo::baz", 2),
            row(15, "operator==", 2),
            row(19, "make", 2),
        ]
    );
}

#[test]
fn cpp_lambda_is_checked_and_named_by_assignment() {
    let source = "void f() {\n    auto g = [](int x) {\n        a();\n        return x;\n    };\n    h([] {\n        a();\n        b();\n    });\n}\n";
    assert_eq!(
        rows_for("a.cpp", source, false),
        vec![row(1, "f", 6), row(2, "g", 2), row(6, "<anonymous>", 2),]
    );
}

#[test]
fn cpp_declarations_and_defaulted_functions_are_not_checked() {
    let source = "class Foo {\n    Foo() = default;\n    void bar();\n};\nvoid baz();\n";
    expect_not_reported("a.hpp", source);
}
