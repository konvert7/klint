use super::Case;

pub const CASES: &[Case] = &[Case {
    name: "methods out-of-line definitions destructors operators and templates",
    file: "a.cpp",
    source: r#"class Foo {
    int bar(bool a) {
        if (a) {
            if (a) {
                return 1;
            }
        }
        return 0;
    }
};
Foo::~Foo() {
    if (v) {
        if (v) {
            g();
        }
    }
}
int Foo::baz(bool a) const {
    if (a) {
        if (a) {
            return 1;
        }
    }
    return 0;
}
bool operator==(const Foo& x, const Foo& y) {
    if (x.v) {
        if (y.v) {
            return true;
        }
    }
    return false;
}
template <typename T>
T make(T a) {
    if (a) {
        if (a) {
            return a;
        }
    }
    return a;
}
"#,
    expected: &[
        ("int bar", "bar", 3),
        ("Foo::~Foo", "Foo::~Foo", 3),
        ("int Foo::baz", "Foo::baz", 3),
        ("bool operator==", "operator==", 3),
        ("T make", "make", 3),
    ],
}];
