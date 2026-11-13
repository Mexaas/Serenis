use serenity::all::{
    RoleId,
    Context,
    ComponentInteraction,
    CreateInteractionResponse,
    CreateInteractionResponseMessage
};

pub async fn run(ctx: &Context, component: &ComponentInteraction) -> Result<(), serenity::Error> {
    let roles_id: [RoleId; 2] = [
        RoleId::new(1545467753182265454), // verified   role
        RoleId::new(1546072910664306798)  // unverified role
    ];

    let builder = CreateInteractionResponseMessage::new()
        .content(format!("# :white_check_mark: Успех\n- Вы ` успешно ` верифицированы"))
        .ephemeral(true);
    let response = CreateInteractionResponse::Message(builder);

    match component.create_response(&ctx.http, response).await {
        Ok(_) => {
            if let Some(member) = &component.member {
                if let Err(why) = member.add_role(&ctx.http, roles_id[0]).await {
                    println!("buttons::verify_button::run add_role error => {why:?}");
                }

                if let Err(why) = member.remove_role(&ctx.http, roles_id[1]).await {
                    println!("buttons::verify_button::run add_role error => {why:?}");
                }
            }
        }
        Err(why) => {
            println!("buttons::verify_button::run create_response error => {why:?}");
        }
    }
    Ok(())
}
