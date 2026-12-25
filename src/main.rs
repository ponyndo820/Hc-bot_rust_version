mod commands;
use whatsapp_rust::prelude::*;
use whatsapp_rust::pair_code::PairCodeOptions;

#[tokio::main]
async fn main() -> Result <(), Box<dyn std::error::Error>> {
  let phone_number = std::env::var("PHONE_NUMBER")
  .map_err(|_| "Masukan nomor telepon disini ya sayang, contoh: 628Xxxx")?;
  
  let bot = Bot::builder()
  .with_backend(SqliteStore::open("whatsapp.db").await?)
  .with_pair_code(PairCodeOptions {
    phone_number,
    ..Default::default()
  })
  .on_pair_code(| code, _timeout | async move {
    println!("Ini kode paring nya ya sayang: {code}");
  })
  .on_message(| ctx | async move {
    let reply = ctx.message.text_content().and_then(commands::handle);
    if let Some(reply) = reply {
      if let Err(e) = ctx.reply(reply.as_str()).await {
        eprintln("Gagal membalas: {e:?}");
      }
    }
  })
  .build()
  .await?;
  bot.run().await;
  Ok(())
}
