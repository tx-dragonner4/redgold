use redgold_common_no_wasm::cmd::run_command_os;
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::structs::NetworkEnvironment;
use redgold_schema::RgResult;

pub async fn get_branch() -> RgResult<String> {
    let (stdout, _) = run_command_os("git branch --show-current".to_string()).await?;
    Ok(stdout.replace("\n", ""))
}

pub async fn cargo_build(release: bool) -> RgResult<()> {
    let release = if release { "--release" } else { "" };
    run_command_os(format!("./bin/build.sh {}", release)).await?;
    Ok(())
}

pub async fn cargo_test(nc: &NodeConfig) -> RgResult<()> {
    let words = nc.test_words();
    if let Some(words) = words {
        run_command_os(format!("export REDGOLD_TEST_WORDS={}; ./bin/test.sh", words)).await?;
    } else {
        run_command_os("./bin/test.sh".to_string()).await?;
    }
    Ok(())
}

pub async fn wasm_test_compile() -> RgResult<()> {
    run_command_os("./bin/wasm_test_compile.sh".to_string()).await?;
    Ok(())
}

// - run: export VERSION=$(head Cargo.toml | grep 'version = ' | cut -d "=" -f 2 | tr -d ' "'); echo "VERSION=$VERSION" >> $GITHUB_ENV
pub async fn get_version() -> RgResult<String> {
    let (stdout, _) = run_command_os("head Cargo.toml | grep 'version = ' | cut -d \"=\" -f 2 | tr -d ' \"'".to_string()).await?;
    Ok(stdout.replace("\n", ""))
}
// curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
pub async fn install_rustup() -> RgResult<()> {
    run_command_os("curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y".to_string()).await?;
    Ok(())
}

#[allow(dead_code)]
pub async fn is_public_cluster_branch() -> RgResult<bool> {
    let branch = get_branch().await?;
    let branches =
        NetworkEnvironment::status_networks().iter()
            .map(|n| n.to_std_string())
            .collect::<Vec<String>>();
    Ok(branches.contains(&branch))
}

#[cfg(test)]
mod test {
    use redgold_schema::util::lang_util::AnyPrinter;

    use crate::ci_commands::get_branch;

    #[ignore]
    #[tokio::test]
    async fn test_get_branch() {
        get_branch().await.expect("test").print();
    }
}