//! ward — local coordination layer for parallel AI coding agents (docs/ward-design.md).

fn version_string() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--version") | Some("-V") => println!("{}", version_string()),
        _ => {
            eprintln!("usage: ward <command>");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_string_names_the_crate() {
        let v = super::version_string();
        assert!(v.contains(env!("CARGO_PKG_NAME")));
        assert!(v.contains(env!("CARGO_PKG_VERSION")));
    }
}
