use serenity::all::{Member, Context, RoleId, CreateMessage, ChannelId};
use std::time::Duration;

pub async fn run(ctx: &Context, member: &Member) -> Result<(), serenity::Error> {
    let role_id = RoleId::new(1546072910664306798);

    if let Err(why) = member.add_role(&ctx.http, role_id).await {
        println!("Backend modules::user_join.rs::run error => {why:?}");
    }
    let announce_channels: [ChannelId; 1] = [ChannelId::new(1546082673687011419)];

    let async_member = member.clone();
    let http = ctx.http.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;
        
        let builder_format = format!(
            "# :bell: Оповещение\n<@{}>, верифицируйтесь, нажав на кнопку выше",
            async_member.user.id
        );

        for channel_id in announce_channels {
            let builder = CreateMessage::new().content(&builder_format);

            match channel_id.send_message(&http, builder).await {
                Ok(message) => {
                    tokio::time::sleep(Duration::from_secs(10)).await;

                    if let Err(why) = message.delete(&http).await {
                        println!("Backend modules::user_join::run delete_message error => {why:?}")
                    }
                }
                Err(why) => {
                    println!("Backend modules::user_join::run send_message error => {why:?}")
                }
            }
        }
    });
    Ok(())
}
