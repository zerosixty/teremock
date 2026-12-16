use std::sync::Mutex;

use actix_web::web;
use serde::Deserialize;

use super::{
    common::{lock_state, RouteResult},
    make_telegram_result, BodyChatId,
};
use crate::state::State;

#[derive(Debug, Deserialize, Clone)]
pub struct LeaveChatBody {
    pub chat_id: BodyChatId,
}

pub async fn leave_chat(
    state: web::Data<Mutex<State>>,
    body: web::Json<LeaveChatBody>,
) -> RouteResult {
    let mut lock = lock_state(&state)?;
    lock.responses.left_chats.push(body.into_inner());

    Ok(make_telegram_result(true))
}
