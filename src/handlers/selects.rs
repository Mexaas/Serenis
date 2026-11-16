use serenity::all::{
    Context,
    ComponentInteraction
};
use crate::select_menus;

pub struct SelectRouter;

impl SelectRouter {
    pub async fn handle(ctx: &Context, component: &ComponentInteraction) -> Result<(), serenity::Error> {
        match component.data.custom_id.as_str() {
            "ROLE_SELECT_MENU" => select_menus::user_settings::run(&ctx, &component).await,
            _ => {
                Ok(())
            }
        }
    }
}
