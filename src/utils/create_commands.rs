use serenity::all::{CreateCommand, Context, CreateCommandOption, CommandOptionType, Permissions, GuildId};

pub async fn run(ctx: &Context) {
    let guild_id: GuildId = GuildId::new(1545466649845694536);

    let slash_commands: Vec<CreateCommand> = vec![
        CreateCommand::new("помощь")
            .description("Выводит все команды бота"),

        CreateCommand::new("настройки")
            .description("Применяет настройки для пользователя"),

        CreateCommand::new("создать_верификацию")
            .description("Создаёт роутер верификаций")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            ),

        CreateCommand::new("бот_оффлайн")
            .description("Информирует, что бот временно не работает")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "timestamp", "timestamp now"
                )
                .name_localized("ru", "дд_мм_гггг")
                .description_localized("ru", "Дата, за которую воспроизводятся технические работы")
                .required(true)
            ),

        CreateCommand::new("новый_текст")
            .description("Создание текста от имени бота")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "new_text", "future text"
                )
                .name_localized("ru", "текст")
                .description_localized("ru", "Будущий отформатированный текст")
                .required(true)
            ),

        CreateCommand::new("мут")
            .description("Перевод участника в режим заглушки")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "mute target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, который будет заглушён")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::Integer, "duration", "mute duration"
                )
                .name_localized("ru", "минут")
                .description_localized("ru", "Длительность в минутах")
                .required(true)
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::String, "reason", "reason to mute"
                )
                .name_localized("ru", "причина")
                .description_localized("ru", "Причина, по которой произойдет заглушка")
                .required(false)
            ),
        CreateCommand::new("размут")
            .description("Убрать режим заглушки с участника")
            .default_member_permissions(
                Permissions::ADMINISTRATOR
            )
            .add_option(
                CreateCommandOption::new(
                    CommandOptionType::User, "target_user", "unmute target user"
                )
                .name_localized("ru", "пользователь")
                .description_localized("ru", "Пользователь, с которого будет снята заглушка")
                .required(true)
            )
    ];
    if let Err(why) = guild_id.set_commands(&ctx.http, slash_commands).await {
        println!("utils::create_commands register error => {why:?}");
    }
}
