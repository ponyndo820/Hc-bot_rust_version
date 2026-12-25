mod commands;

use std::io::{self, Write};
use whatsapp_rust::pair_code::PairCodeOptions;
use whatsapp_rust::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("Nomor bot (628xxxx), kosongkan jika sudah login: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let phone_number: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    
    let mut builder = Bot::builder()
        .with_backend(SqliteStore::open("whatsapp.db").await?)
        .on_pair_code(|code, _timeout| async move {
            println!("Kode pairing: {code}");
        })
        .on_message(|ctx| async move {
            let reply = ctx.message.text_content().and_then(commands::handle);
            if let Some(reply) = reply {
                if let Err(e) = ctx.reply(reply.as_str()).await {
                    eprintln!("Gagal membalas: {e:?}");
                }
            }
        });
        
    if !phone_number.is_empty() {
        builder = builder.with_pair_code(PairCodeOptions {
            phone_number,
            ..Default::default()
        });
    }
    
    let bot = builder.build().await?;
    bot.run().await;
    Ok(())
}