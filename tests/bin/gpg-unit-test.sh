export RUSTFLAGS="-A warnings"
cargo test --package redgold-keys --lib -- gpg::gpg_generate::gpg_test --exact --show-output 