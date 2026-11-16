use serenity::all::{
    ComponentInteraction,
    Context,
    RoleId,
    ComponentInteractionDataKind
};

pub async fn run(ctx: &Context, component: &ComponentInteraction) -> Result<(), serenity::Error> {
    let ComponentInteractionDataKind::StringSelect { values } = &component.data.kind else {
        return Ok(());
    };
    let selected_roles: Vec<RoleId> = values
        .iter()
        .filter_map(|raw_id| raw_id.parse().ok())
        .collect();

    Ok(())
}
