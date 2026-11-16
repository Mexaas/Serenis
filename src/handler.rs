use serenity::async_trait;
use serenity::all::{
    Ready,
    Member, 
    VoiceState,
    Interaction,
};
use serenity::prelude::*;

use crate::user_commands;
use crate::admin_commands;
use crate::modules;
use crate::utils;
use crate::handlers;

pub struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        utils::set_activity::run(&ctx);
        utils::create_commands::run(&ctx).await;
        println!("Bot is ready => {}", ready.user.name);
    }
    async fn interaction_create(&self, ctx: Context, body: Interaction) {
        if let Interaction::Component(component) = &body {
            if let Err(why) = handlers::buttons::ButtonRouter::handle(&ctx, &component).await {
                println!("component interaction: ButtonRouter error => {why:?}");
            }

            if let Err(why) = handlers::selects::SelectRouter::handle(&ctx, &component).await {
                println!("component interaction: ButtonRouter error => {why:?}");
            }
        }
        if let Interaction::Command(command) = &body {
            let result = match command.data.name.as_str() {
                "бот_оффлайн" => admin_commands::offline::run(&ctx, &command).await,
                "настройки" => user_commands::user_settings::run(&ctx, &command).await,
                "создать_верификацию" => admin_commands::set_verify::run(&ctx, &command).await,
                "помощь" => user_commands::help::run(&ctx, &command).await,
                "новый_текст" => admin_commands::add_text::run(&ctx, &command).await,
                "мут" => admin_commands::mute::run(&ctx, &command).await,
                "размут" => admin_commands::unmute::run(&ctx, &command).await,
                _ => {
                    println!("interaction: Unknown command => {}", command.data.name);
                    Ok(())
                }
            };
            if let Err(why) = result {
                println!("interaction: Interaction ident error => {why:?}");
            }
        }
    }
    async fn guild_member_addition(&self, ctx: Context, member: Member) {
        if let Err(why) = modules::user_join::run(&ctx, &member).await {
            println!("modules::user_join::run error => {why:?}");
        }
    }
    async fn voice_state_update(&self, ctx: Context, old: Option<VoiceState>, new: VoiceState) {
        if let Err(why) = modules::create_voice::run(&ctx, &new, old.as_ref()).await {
            println!("modules::create_voice::run error => {why:?}");
        }
    }
}
