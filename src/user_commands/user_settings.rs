use serenity::all::{
    Context,
    CommandInteraction,
    CreateActionRow,
    CreateInteractionResponse,
    CreateInteractionResponseMessage,
    CreateSelectMenu,
    CreateSelectMenuKind,
    CreateSelectMenuOption,
    RoleId,
    ReactionType
};
use std::collections::HashMap;

pub async fn run(ctx: &Context, command: &CommandInteraction) -> Result<(), serenity::Error> {
    let roles_id: HashMap<RoleId, ReactionType> = HashMap::from([
        (RoleId::new(1545751994344546344), ReactionType::Unicode("🔞".to_string()))
    ]);
    if let Some(guild_id) = command.guild_id {
        let options: Vec<CreateSelectMenuOption> = {
            let Some(guild) = ctx.cache.guild(guild_id) else {
                return Ok(());
            };

            roles_id
                .into_iter()
                .filter_map(|(id, emoji)| {
                    let role = guild.roles.get(&id).unwrap();

                    Some(CreateSelectMenuOption::new(&role.name, id.to_string())
                        .description("Открывает NSFW канал")
                        .emoji(emoji)
                    )
                })
            .collect::<Vec<_>>()
        };
        let select_builder = CreateSelectMenu::new(
            "",
            CreateSelectMenuKind::String {
                options: options
            }
        )
        .custom_id("ROLE_SELECT_MENU")
        .placeholder("Нажмите, чтобы выбрать роли");

        let action_row: Vec<CreateActionRow> = vec![
            CreateActionRow::SelectMenu(select_builder)
        ];

        let builder = CreateInteractionResponseMessage::new()
            .content(format!("# :card_box: Меню настроек\n- Выберите подходящие роли в меню выбора ниже"))
            .components(action_row)
            .ephemeral(true);
        let response = CreateInteractionResponse::Message(builder);
        if let Err(why) = command.create_response(&ctx.http, response).await {
            println!("{why:?}");
        }
    }
    Ok(())
}
