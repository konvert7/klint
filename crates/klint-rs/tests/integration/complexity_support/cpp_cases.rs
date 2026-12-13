use super::Case;

pub const CASES: &[Case] = &[
    Case {
        name: "if else if else",
        file: "a.cpp",
        source: r#"void F(bool a, bool b) {
    if (a) {
        g();
    } else if (b) {
        g();
    } else {
        g();
    }
}
"#,
        expected: &[("void F", "F", 3)],
    },
    Case {
        name: "nested if",
        file: "a.cpp",
        source: r#"void F(bool a, bool b) {
    if (a) {
        if (b) {
            g();
        }
    }
}
"#,
        expected: &[("void F", "F", 3)],
    },
    Case {
        name: "else if inside a loop adds one with no nesting increment",
        file: "a.cpp",
        source: r#"void F(std::vector<int> xs, bool a, bool b) {
    for (auto x : xs) {
        if (a) {
            g();
        } else if (b) {
            g();
        }
    }
}
"#,
        expected: &[("void F", "F", 4)],
    },
    Case {
        name: "ternary nested in an if",
        file: "a.cpp",
        source: r#"int F(bool a) {
    if (a) {
        return a ? 1 : 2;
    }
    return 0;
}
"#,
        expected: &[("int F", "F", 3)],
    },
    Case {
        name: "switch nested in a for",
        file: "a.cpp",
        source: r#"void F(int n) {
    for (int i = 0; i < n; i++) {
        switch (i) {
        case 1:
            break;
        default:
            break;
        }
    }
}
"#,
        expected: &[("void F", "F", 3)],
    },
    Case {
        name: "range for while and do",
        file: "a.cpp",
        source: r#"void F(std::vector<int> xs, bool a) {
    for (auto x : xs) {
    }
    while (a) {
    }
    do {
    } while (a);
}
"#,
        expected: &[("void F", "F", 3)],
    },
    Case {
        name: "catch nests and try does not",
        file: "a.cpp",
        source: r#"void F(bool a) {
    try {
        if (a) {
            g();
        }
    } catch (const std::exception& e) {
        if (a) {
            g();
        }
    } catch (...) {
    }
}
"#,
        expected: &[("void F", "F", 5)],
    },
    Case {
        name: "goto adds one",
        file: "a.cpp",
        source: r#"int F(bool a) {
    if (a) {
        goto done;
    }
    return 1;
done:
    return 0;
}
"#,
        expected: &[("int F", "F", 2)],
    },
    Case {
        name: "runs of and score and or does not, in either spelling",
        file: "a.cpp",
        source: r#"bool F(bool a, bool b, bool c) {
    return a && b && c || a && b;
}
void G(bool a, bool b) {
    if (a and b) {
        g();
    }
}
void H(bool a, bool b) {
    if (a or b) {
        g();
    }
}
"#,
        expected: &[("bool F", "F", 2), ("void G", "G", 2)],
    },
    Case {
        name: "head constructs get no nesting increment but bodies do",
        file: "a.cpp",
        source: r#"void F(bool a, bool b) {
    if (a) {
        if (b ? a : b) {
            g();
        }
    }
}
"#,
        expected: &[("void F", "F", 5)],
    },
    Case {
        name: "a lambda inside an if is scored on its own from nesting zero",
        file: "a.cpp",
        source: r#"void F(bool a) {
    if (a) {
        auto check = [&](bool b) {
            if (b) {
                if (a) {
                    g();
                }
            }
        };
    }
}
"#,
        expected: &[("auto check", "check", 3)],
    },
    Case {
        name: "a lambda assigned to a variable takes its name",
        file: "a.cpp",
        source: r#"void F() {
    handler = [](bool b, bool c) {
        if (b && c) {
            g();
        }
    };
}
"#,
        expected: &[("handler =", "handler", 2)],
    },
    Case {
        name: "preprocessor branches in a body are not scored but guards around a function are",
        file: "a.h",
        source: r#"#ifndef G_H
#define G_H
#ifdef _WIN32
int F(bool a, bool b) {
    if (a) {
        if (b) {
            g();
        }
    }
#if FAST
    if (a && b) {
        g();
    }
#elif defined(A) && defined(B)
    while (a) {
    }
#else
    for (;;) {
    }
#endif
    return 0;
}
#endif
#endif
"#,
        expected: &[("int F", "F", 3)],
    },
    Case {
        name: "declarations and defaulted functions have no body to score",
        file: "a.cpp",
        source: r#"class C {
    C() = default;
    void M(bool a);
    virtual void N(bool a) = 0;
    void Real(bool a) {
        if (a) {
            g();
        }
        if (a) {
            g();
        }
    }
};
"#,
        expected: &[("void Real", "Real", 2)],
    },
    Case {
        name: "if constexpr and an if with an initializer score like any if",
        file: "a.cpp",
        source: r#"template <typename T>
void F(T a, bool b) {
    if constexpr (sizeof(T) > 4) {
        if (auto v = a; v && b) {
            g();
        }
    }
}
"#,
        expected: &[("void F", "F", 4)],
    },
    Case {
        name: "a function try block nests its catch",
        file: "a.cpp",
        source: r#"void F(bool a) try {
    g();
} catch (...) {
    if (a) {
        g();
    }
}
"#,
        expected: &[("void F", "F", 3)],
    },
    Case {
        name: "a lambda in a preprocessor branch is still scored on its own",
        file: "a.cpp",
        source: r#"void F(bool a) {
#ifdef X
    auto check = [](bool b) {
        if (b) {
            if (b) {
                g();
            }
        }
    };
#endif
}
"#,
        expected: &[("auto check", "check", 3)],
    },
    Case {
        name: "a file with a syntax error is not scored",
        file: "a.cpp",
        source: r#"void F(bool a) {
    if (a) {
        if (a) {
            g(;
        }
    }
}
"#,
        expected: &[],
    },
];
