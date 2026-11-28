use serenity::all::{
    Context, 
    OnlineStatus, 
    ActivityData
};

pub fn run(ctx: &Context) {
    let activity = ActivityData::custom("🦀 слушает /помощь");
    ctx.set_presence(Some(activity), OnlineStatus::Online);
}
