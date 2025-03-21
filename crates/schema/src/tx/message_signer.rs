use crate::structs::Hash;


const SIGN_MESSAGE_HEADER: &str = "Redgold: \n";

pub fn prepare_message(msg: String) -> String {
    let message = format!("{}{}", SIGN_MESSAGE_HEADER, msg);
    message
}
pub fn message_from_hash(hash: &Hash) -> String {
    let msg = hash.hex();
    prepare_message(msg)
}



