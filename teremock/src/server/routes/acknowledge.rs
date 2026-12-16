use std::sync::Mutex;

use actix_multipart::Multipart;
use actix_web::{http::StatusCode, web, HttpMessage, HttpRequest};
use serde_json::{json, Value};

use super::{
    common::{lock_state, RouteError, RouteResult},
    get_raw_multipart_fields, make_telegram_result,
};
use crate::{server::AcknowledgedRequest, state::State};

/// Methods that answer `true` and have no route of their own. The fake server keeps their requests
/// and changes nothing else.
const ACKNOWLEDGED_METHODS: &[&str] = &[
    "AddStickerToSet",
    "AnswerInlineQuery",
    "AnswerPreCheckoutQuery",
    "AnswerShippingQuery",
    "ApproveChatJoinRequest",
    "BanChatSenderChat",
    "Close",
    "CloseForumTopic",
    "CloseGeneralForumTopic",
    "ConvertGiftToStars",
    "CreateNewStickerSet",
    "DeclineChatJoinRequest",
    "DeleteBusinessMessages",
    "DeleteChatStickerSet",
    "DeleteForumTopic",
    "DeleteMyCommands",
    "DeleteStickerFromSet",
    "DeleteStickerSet",
    "DeleteStory",
    "DeleteWebhook",
    "EditForumTopic",
    "EditGeneralForumTopic",
    "EditUserStarSubscription",
    "GiftPremiumSubscription",
    "HideGeneralForumTopic",
    "KickChatMember",
    "LogOut",
    "PromoteChatMember",
    "ReadBusinessMessage",
    "RefundStarPayment",
    "RemoveBusinessAccountProfilePhoto",
    "RemoveChatVerification",
    "RemoveUserVerification",
    "ReopenForumTopic",
    "ReopenGeneralForumTopic",
    "ReplaceStickerInSet",
    "SendGift",
    "SendGiftChat",
    "SetBusinessAccountBio",
    "SetBusinessAccountGiftSettings",
    "SetBusinessAccountName",
    "SetBusinessAccountProfilePhoto",
    "SetBusinessAccountUsername",
    "SetChatAdministratorCustomTitle",
    "SetChatDescription",
    "SetChatMenuButton",
    "SetChatPermissions",
    "SetChatPhoto",
    "SetChatStickerSet",
    "SetChatTitle",
    "SetCustomEmojiStickerSetThumbnail",
    "SetMyDefaultAdministratorRights",
    "SetMyDescription",
    "SetMyName",
    "SetMyShortDescription",
    "SetPassportDataErrors",
    "SetStickerEmojiList",
    "SetStickerKeywords",
    "SetStickerMaskPosition",
    "SetStickerPositionInSet",
    "SetStickerSetThumbnail",
    "SetStickerSetTitle",
    "SetUserEmojiStatus",
    "SetWebhook",
    "TransferBusinessAccountStars",
    "TransferGift",
    "UnbanChatSenderChat",
    "UnhideGeneralForumTopic",
    "UnpinAllForumTopicMessages",
    "UnpinAllGeneralForumTopicMessages",
    "UpgradeGift",
    "VerifyChat",
    "VerifyUser",
];

/// Handles every method without a route of its own.
pub async fn acknowledge(
    request: HttpRequest,
    path: web::Path<(String, String)>,
    payload: web::Payload,
    state: web::Data<Mutex<State>>,
) -> RouteResult {
    let (_token, method) = path.into_inner();
    if !ACKNOWLEDGED_METHODS.contains(&method.as_str()) {
        return Err(not_implemented(&method));
    }

    // Methods that can upload a file come as multipart, the others as JSON.
    let body = if request.content_type().starts_with("multipart/") {
        let mut multipart = Multipart::new(request.headers(), payload);
        let (fields, _files) = get_raw_multipart_fields(&mut multipart).await;
        json!(fields)
    } else {
        payload
            .to_bytes()
            .await
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .ok_or_else(|| RouteError::bad_request("Failed to parse request body"))?
    };

    let mut lock = lock_state(&state)?;
    lock.responses
        .acknowledged_requests
        .push(AcknowledgedRequest { method, body });

    Ok(make_telegram_result(true))
}

/// Not a server error: teloxide waits 10 seconds after one before it returns the error.
fn not_implemented(method: &str) -> RouteError {
    let description = format!(
        "teremock does not implement {method} yet, please make an issue: \
         https://github.com/zerosixty/teremock/issues"
    );
    log::error!("{description}");
    RouteError::with_status_and_body(
        StatusCode::NOT_FOUND,
        json!({"ok": false, "error_code": 404, "description": description}).to_string(),
    )
}
