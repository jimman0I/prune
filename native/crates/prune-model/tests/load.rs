//! A tiny made-up model in the real file format, rigged so that the answer is
//! known: nothing is downloaded, and everything between the file and the
//! chosen letter is run.
use std::fs::File;

use candle_core::quantized::gguf_file::{self, Value};
use candle_core::quantized::{GgmlDType, QTensor};
use candle_core::{Device, Tensor};
use prune_core::local_model::question;
use prune_model::Chooser;

const WIDE: usize = 8;
const TOKENS: [&str; 7] = ["<|im_start|>", "<|im_end|>", "\u{10a}", "A", "B", "C", "x"];

fn table(rows: usize, columns: usize, ones: &[(usize, usize)]) -> QTensor {
    let mut values = vec![0f32; rows * columns];
    for (row, column) in ones {
        values[row * columns + column] = 1.0;
    }
    let tensor = Tensor::from_vec(values, (rows, columns), &Device::Cpu).unwrap();
    QTensor::quantize(&tensor, GgmlDType::F32).unwrap()
}

fn line(length: usize, value: f32) -> QTensor {
    let tensor = Tensor::from_vec(vec![value; length], length, &Device::Cpu).unwrap();
    QTensor::quantize(&tensor, GgmlDType::F32).unwrap()
}

/// With every layer silent the last word alone decides: the newline that ends
/// the question points at `answer`.
fn write_model(path: &std::path::Path, answer: &str) {
    let id = |t: &str| TOKENS.iter().position(|w| *w == t).unwrap();
    let words = |list: &[&str]| Value::Array(list.iter().map(|w| Value::String((*w).into())).collect());
    let metadata = [
        ("qwen2.attention.head_count", Value::U32(2)),
        ("qwen2.attention.head_count_kv", Value::U32(1)),
        ("qwen2.embedding_length", Value::U32(WIDE as u32)),
        ("qwen2.context_length", Value::U32(256)),
        ("qwen2.block_count", Value::U32(1)),
        ("qwen2.attention.layer_norm_rms_epsilon", Value::F32(1e-6)),
        ("tokenizer.ggml.tokens", words(&TOKENS)),
        ("tokenizer.ggml.merges", words(&["y z"])),
    ];
    let square = || table(WIDE, WIDE, &[]);
    let narrow = || table(WIDE / 2, WIDE, &[]);
    let tensors = [
        ("token_embd.weight", table(TOKENS.len(), WIDE, &[(id("\u{10a}"), 0)])),
        ("output_norm.weight", line(WIDE, 1.0)),
        ("output.weight", table(TOKENS.len(), WIDE, &[(id(answer), 0)])),
        ("blk.0.attn_q.weight", square()),
        ("blk.0.attn_k.weight", narrow()),
        ("blk.0.attn_v.weight", narrow()),
        ("blk.0.attn_q.bias", line(WIDE, 0.0)),
        ("blk.0.attn_k.bias", line(WIDE / 2, 0.0)),
        ("blk.0.attn_v.bias", line(WIDE / 2, 0.0)),
        ("blk.0.attn_output.weight", square()),
        ("blk.0.ffn_gate.weight", square()),
        ("blk.0.ffn_down.weight", square()),
        ("blk.0.ffn_up.weight", square()),
        ("blk.0.attn_norm.weight", line(WIDE, 1.0)),
        ("blk.0.ffn_norm.weight", line(WIDE, 1.0)),
    ];
    let metadata: Vec<_> = metadata.iter().map(|(k, v)| (*k, v)).collect();
    let tensors: Vec<_> = tensors.iter().map(|(k, t)| (*k, t)).collect();
    gguf_file::write(&mut File::create(path).unwrap(), &metadata, &tensors).unwrap();
}

#[test]
fn a_model_file_is_read_and_answers_with_one_of_the_letters() {
    let folders = ["Taxes".to_owned(), "School".to_owned()];
    let (prompt, options) = question("Downloads", "notes.xyz", 1_772_700_000, &folders);
    for (answer, want) in [("B", 1), ("C", 2)] {
        let path = std::env::temp_dir().join(format!("prune-model-{}-{answer}.gguf", std::process::id()));
        write_model(&path, answer);
        let mut chooser = Chooser::load(&path).unwrap();
        // Twice: nothing of the first question is left for the second.
        assert_eq!(chooser.choose(&prompt, options), Ok(want));
        assert_eq!(chooser.choose(&prompt, options), Ok(want));
        std::fs::remove_file(&path).unwrap();
    }
}
