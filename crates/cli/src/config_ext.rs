use crossterm::event::{read, Event, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use redgold_common_no_wasm::readers_writers::FileUtils;
use redgold_schema::observability::errors::Loggable;
use redgold_schema::{ErrorInfoContext, RgResult, SafeOption};
use redgold_schema::conf::node_config::NodeConfig;
use redgold_schema::keys::words_pass::WordsPass;

pub fn get_input(prompt: impl Into<String>, is_password: bool) -> RgResult<Option<String>> {
    println!("{}", prompt.into());

    if !is_password {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).error_info("Failed to read line")?;
        return if input.is_empty() { Ok(None) } else { Ok(Some(input)) };
    }

    // Password input handling
    enable_raw_mode().error_info("Failed to enable raw mode")?;
    let mut password = String::new();

    loop {
        match read().error_info("Failed to read event")? {
            Event::Key(KeyEvent { code, .. }) => match code {
                KeyCode::Enter => break,
                KeyCode::Backspace => { password.pop(); },
                KeyCode::Char(c) => {
                    password.push(c);
                    print!("*");
                },
                _ => {}
            },
            _ => {}
        }
    }

    disable_raw_mode().error_info("Failed to disable raw mode")?;
    println!(); // New line after password entry

    Ok(Some(password))
}


use async_trait::async_trait;
#[async_trait]
pub trait NodeConfigExt {
    async fn phrasefile(&self) -> Option<String>;
    async fn keyfile(&self) -> Option<WordsPass>;
    async fn passfile(&self) -> Option<String>;
    fn cli_get_words_pass(&self, default_behavior: bool) -> WordsPass;
}


#[async_trait]
impl NodeConfigExt for NodeConfig {
    fn cli_get_words_pass(&self, default_behavior: bool) -> WordsPass {
        // TODO move to nodeconfig impl

        let mut pass = self.config_data.cli.as_ref().and_then(|c| c.passphrase.clone()).unwrap_or(default_behavior);
        if self.config_data.cli.as_ref().and_then(|c| c.automation.clone()).unwrap_or(false) {
            pass = false;
        }

        let pass = if pass {
            get_input("Enter passphrase: ", true)
                .unwrap()
        } else {
            None
        };

        let mut default = self.secure_mnemonic_words_or();
        //
        // if let Some(w) = self.config_data.debug.as_ref().and_then(|x| x.words.clone()) {
        //     if !self.network.is_main() {
        //         default = w;
        //     }
        // }

        WordsPass::new(default, pass)
    }

    async fn passfile(&self) -> Option<String> {
        if let Some(p) = self.config_data.cli.as_ref().and_then(|c| c.passfile.clone()) {
            p.read_string().await.log_error().ok().map(|s| s.trim_end().to_string())
        } else {
            None
        }
    }


    async fn phrasefile(&self) -> Option<String> {
        if let Some(p) = self.config_data.cli.as_ref().and_then(|c| c.phrasefile.clone()) {
            p.read_string().await.log_error().ok().map(|s| s.trim_end().to_string())
        } else {
            None
        }
    }


    async fn keyfile(&self) -> Option<WordsPass> {
        if let Some(p) = self.config_data.cli.as_ref().and_then(|c| c.keyfile.clone()) {
            if let Some(p) = p.read_string().await.log_error().ok() {
                return Some(WordsPass::new(p, None));
            }
        }
        None
    }


}
