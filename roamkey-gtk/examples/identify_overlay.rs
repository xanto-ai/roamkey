//! Shows the "Identify" overlay once with a sample name, without a daemon
//! or the application, and exits when it is gone (3 seconds).
//!
//! Run: `cargo run -p roamkey-gtk --example identify_overlay`.

fn main() {
    roamkey_gtk::dev_snapshot::identify_blocking("sample-mac", 3);
}
