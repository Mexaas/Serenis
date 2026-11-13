use serenity::model::application::CommandInteraction;
use serenity::all::{CreateInteractionResponse, CreateInteractionResponseMessage, RoleId};
use serenity::prelude::*;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let role_id = RoleId::new(1570797198872940678);
    let builder = CreateInteractionResponseMessage::new()
        .content(
format!(r#"
# :map: Помощь от <@&{}>
На данный момент, команд нет...
"#, role_id)
        )
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    command.create_response(&ctx.http, response).await
}
