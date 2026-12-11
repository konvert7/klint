pub const CPP_BEFORE_REPORT: &str = "void f() {
    foo();
    if (a) {
        bar();
        for (int i = 0; i < 3; i++) {
            baz();
        }
        for (int x : xs) {
            baz();
        }
        while (a) {
            baz();
        }
        do {
            baz();
        } while (a);
        switch (a) {
            case 1:
                baz();
                return;
        }
        try {
            baz();
        } catch (const std::exception& e) {
            baz();
        }
        return;
    }
}
";

pub const CPP_BEFORE_CLEAN: &str = "void f() {
    if (a) {
        b();
    } else if (c) {
        d();
    } else {
        e();
    }

    while (g) {
        h();
    }
@@
    for (int y : g) {
        h();
    }
    // note

    switch (g) {
        case 1:
            if (a) {
                h();
            }
            break;
    }

    b(); if (c) {
        h();
    }
    auto x = f();
    if (x) {
        h();
    }
#ifdef DEBUG
    if (a) {
        h();
    }
#endif

    // explain
    try {
        h();
    } catch (...) {
        h();
    }
}
";

pub const CPP_AFTER_REPORT: &str = "void f() {
    if (a) {
        b();
    }
    foo();
    for (int x : xs) {
        if (x) {
            c();
        }
        d();
    }
    for (int i = 0; i < 3; i++) {
        c();
    }
    while (a) {
        c();
    }
    switch (a) {
        case 1:
            c();
            break;
    }
    try {
        c();
    } catch (...) {
        c();
    }
    foo();
}
";

pub const CPP_AFTER_CLEAN: &str = "void f() {
    if (a) {
        b();
    } else if (c) {
        d();
    } else {
        e();
    }

    for (int y : c) {
        if (y) {
            h();
        }
    }
@@
    while (a) {
        h();
    }

    do {
        h();
    } while (a);
    foo();
    if (a) b();
    foo();
    try {
        h();
    } catch (...) {
        h();
    }

    switch (c) {
        case 1:
            if (a) {
                h();
            }

            break;
    }

    if (a) { h(); } foo();
    while (a) {
        h();
    }
    // only a comment follows
}
";
