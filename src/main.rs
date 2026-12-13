use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.content == "!ping" && !msg.author.bot {
            let _ = msg.reply(&ctx.http, "Pong from DepthCloud Rust Bot!").await;
        }
    }

    async fn ready(&self, _: Context, ready: Ready) {
        println!("Logged in as {} on DepthCloud", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    let token = std::env::var("DISCORD_TOKEN").expect("Missing DISCORD_TOKEN");
    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(&token, intents).event_handler(Handler).await.expect("Client error");
    if let Err(why) = client.start().await {
        eprintln!("Client error: {why:?}");
    }
}
