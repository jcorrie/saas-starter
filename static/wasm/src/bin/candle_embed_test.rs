use excel_embed::common::SharedResource;

use excel_embed::candle_wrapper::{MODEL, TOKENIZER, embed_batch};

fn main() -> anyhow::Result<()> {
    dbg!("Initialising model");
    MODEL.init_resource()?;
    dbg!("Initialising tokeniser");
    TOKENIZER.init_resource()?;
    let embed_resource = embed_batch(&["some text", "some more text"])?;

    dbg!(&embed_resource);
    Ok(())
}
