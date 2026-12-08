#![forbid(unsafe_code)]
use help_tips::*;
use std::path::Path;

fn main() {
    let providers = detect();
    println!("onboarding coverage: {}/100", coverage(&providers));
    for p in &providers {
        println!(
            "  [{}] {} {} — {}",
            if p.installed { "x" } else { " " },
            p.kind,
            p.name,
            p.detail
        );
    }
    let desk = scan_desktop_dir(Path::new("/usr/share/applications"));
    println!("tips/welcome .desktop entries: {}", desk.len());
    for (f, n) in desk.iter().take(10) {
        println!("  {f} — {n}");
    }
}
