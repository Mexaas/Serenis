use serenity::model::application::{CommandInteraction, CommandDataOptionValue};
use serenity::builder::{CreateInteractionResponse, CreateInteractionResponseMessage};
use serenity::all::{
    RoleId
};
use serenity::prelude::*;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    if let Some(timestamp) = command.data.options.iter().find(|opt| opt.name == "timestamp") {
        if let CommandDataOptionValue::String(value) = &timestamp.value {
            let role_id = RoleId::new(1570797198872940678);
            let builder = CreateInteractionResponseMessage::new()
                .content(format!("# 🟥 Состояние бота <@&{}>: {}\n:black_small_square: Бот временно отключён из-за технических работ", role_id, value));
            let response = CreateInteractionResponse::Message(builder);

            if let Err(why) = command.create_response(&ctx.http, response).await {
                println!("Backend modules::offline::run create_response error => {why:?}");
            }
        }
    }
    Ok(())
}

