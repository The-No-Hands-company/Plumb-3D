//! Plumb Print — Coming Soon stub for Plumb Studio.

pub const APP_ID: &str = "plumb-print";
pub const APP_NAME: &str = "Plumb Print";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_SUMMARY: &str = "Additive Manufacturing, Overhang Supports, Hollowing, Wall-Thickness & Slicer";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{} v{} (Coming Soon)", APP_NAME, APP_VERSION);
        return;
    }
    println!("{} v{} — Coming Soon in Plumb Studio", APP_NAME, APP_VERSION);
    println!("Scope: {}", APP_SUMMARY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stub_metadata() {
        assert_eq!(APP_ID, "plumb-print");
        assert!(!APP_NAME.is_empty());
        assert!(!APP_SUMMARY.is_empty());
    }
}
