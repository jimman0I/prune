//! A small language model on the processor, asked one thing: which of the
//! lettered options. It writes no text, so it cannot say anything that was not
//! offered to it.
mod bpe;

use std::fs::File;
use std::path::Path;

use candle_core::quantized::gguf_file;
use candle_core::{Device, Tensor};
use candle_transformers::models::quantized_qwen2::ModelWeights;

use bpe::Bpe;

pub struct Chooser {
    weights: ModelWeights,
    bpe: Bpe,
}

fn said<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

impl Chooser {
    /// Reads the model at `path`: all of it into memory, until dropped.
    pub fn load(path: &Path) -> Result<Chooser, String> {
        let mut file = File::open(path).map_err(said)?;
        let content = gguf_file::Content::read(&mut file).map_err(said)?;
        let words = |key: &str| -> Result<Vec<&str>, String> {
            let value = content.metadata.get(key).ok_or_else(|| format!("the model has no {key}"))?;
            let list = value.to_vec().map_err(said)?;
            list.iter().map(|v| v.to_string().map(String::as_str).map_err(said)).collect()
        };
        let (tokens, merges) = (words("tokenizer.ggml.tokens")?, words("tokenizer.ggml.merges")?);
        let bpe = Bpe::new(tokens.into_iter(), merges.into_iter());
        let weights = ModelWeights::from_gguf(content, &mut file, &Device::Cpu).map_err(said)?;
        Ok(Chooser { weights, bpe })
    }

    /// Which of the first `options` capital letters the model would answer
    /// `prompt` with.
    pub fn choose(&mut self, prompt: &str, options: usize) -> Result<usize, String> {
        let tokens = self.bpe.encode(prompt);
        let input = Tensor::new(tokens.as_slice(), &Device::Cpu).and_then(|t| t.unsqueeze(0)).map_err(said)?;
        // From the start each time: nothing of the last question is kept.
        let scores = self.weights.forward(&input, 0).map_err(said)?;
        let scores = scores.squeeze(0).and_then(|t| t.to_vec1::<f32>()).map_err(said)?;
        let mut best = (f32::NEG_INFINITY, 0);
        for (option, letter) in ('A'..='Z').take(options).enumerate() {
            let id = self.bpe.id(&letter.to_string()).ok_or("the model has no such letter")?;
            let score = scores.get(id as usize).copied().unwrap_or(f32::NEG_INFINITY);
            if score > best.0 {
                best = (score, option);
            }
        }
        Ok(best.1)
    }
}
