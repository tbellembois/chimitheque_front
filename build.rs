//! Recompiles the crate when the translations change: `rust_i18n::i18n!`
//! embeds them, but does not tell cargo about the files it reads.

fn main() {
    println!("cargo:rerun-if-changed=locales");
}
