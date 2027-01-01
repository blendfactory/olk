use crate::error::{Error, Result};
use crate::issues::IssueCatalog;
use crate::store::Store;
use fastembed::{
    EmbeddingModel, InitOptionsUserDefined, Pooling, QuantizationMode, TextEmbedding,
    TextInitOptions, TokenizerFiles, UserDefinedEmbeddingModel,
};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const DEFAULT_MODEL_NAME: &str = "cl-nagoya/ruri-v3-310m";
pub const DEFAULT_MODEL_DIM: usize = 768;
pub const RUNTIME_VERSION: &str = "fastembed/8";

const RURI_QUERY_PREFIX: &str = "検索クエリ: ";
const RURI_PASSAGE_PREFIX: &str = "検索文書: ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinModel {
    MultilingualE5Base,
    MultilingualE5Large,
    BgeM3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectedModel {
    Builtin(BuiltinModel),
    RuriV3_310m,
}

#[derive(Clone, Debug)]
pub struct ModelSpec {
    pub name: &'static str,
    pub dim: usize,
    pub selected: SelectedModel,
}

pub fn resolve_model(name: &str) -> Result<ModelSpec> {
    match name {
        "intfloat/multilingual-e5-base" | "multilingual-e5-base" => Ok(ModelSpec {
            name: "intfloat/multilingual-e5-base",
            dim: 768,
            selected: SelectedModel::Builtin(BuiltinModel::MultilingualE5Base),
        }),
        "intfloat/multilingual-e5-large" | "multilingual-e5-large" => Ok(ModelSpec {
            name: "intfloat/multilingual-e5-large",
            dim: 1024,
            selected: SelectedModel::Builtin(BuiltinModel::MultilingualE5Large),
        }),
        "BAAI/bge-m3" | "bge-m3" => Ok(ModelSpec {
            name: "BAAI/bge-m3",
            dim: 1024,
            selected: SelectedModel::Builtin(BuiltinModel::BgeM3),
        }),
        "cl-nagoya/ruri-v3-310m" | "ruri-v3-310m" => Ok(ModelSpec {
            name: "cl-nagoya/ruri-v3-310m",
            dim: 768,
            selected: SelectedModel::RuriV3_310m,
        }),
        other => Err(Error::msg(format!(
            "unsupported embedding model '{other}'; use intfloat/multilingual-e5-base, intfloat/multilingual-e5-large, BAAI/bge-m3, or cl-nagoya/ruri-v3-310m"
        ))),
    }
}

pub struct Embedder {
    model: TextEmbedding,
    cache_dir: PathBuf,
    spec: ModelSpec,
}

impl Embedder {
    pub fn load(cache_dir: impl AsRef<Path>, allow_download: bool) -> Result<Self> {
        Self::load_named(cache_dir, allow_download, DEFAULT_MODEL_NAME)
    }

    pub fn load_named(
        cache_dir: impl AsRef<Path>,
        allow_download: bool,
        model_name: &str,
    ) -> Result<Self> {
        let cache_dir = cache_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&cache_dir)?;
        let spec = resolve_model(model_name)?;
        if !allow_download && !cache_looks_populated(&cache_dir) {
            return Err(Error::msg(format!(
                "embedding model cache is empty at {}; run `olk sync` first",
                cache_dir.display()
            )));
        }
        let model = match spec.selected {
            SelectedModel::Builtin(builtin) => load_builtin(&cache_dir, builtin)?,
            SelectedModel::RuriV3_310m => load_ruri(&cache_dir, allow_download)?,
        };
        Ok(Self {
            model,
            cache_dir,
            spec,
        })
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn model_name(&self) -> &str {
        self.spec.name
    }

    pub fn dim(&self) -> usize {
        self.spec.dim
    }

    pub fn embed_query(&self, text: &str) -> Result<Vec<f32>> {
        let input = match self.spec.selected {
            SelectedModel::RuriV3_310m => format!("{RURI_QUERY_PREFIX}{text}"),
            SelectedModel::Builtin(_) => text.to_string(),
        };
        let mut vectors = match self.spec.selected {
            SelectedModel::RuriV3_310m => self
                .model
                .embed(vec![input], None)
                .map_err(|e| Error::msg(format!("query embedding failed: {e}")))?,
            SelectedModel::Builtin(_) => self
                .model
                .query_embed(vec![input], None)
                .map_err(|e| Error::msg(format!("query embedding failed: {e}")))?,
        };
        vectors
            .pop()
            .ok_or_else(|| Error::msg("query embedding returned no vector"))
    }

    pub fn embed_passages(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        match self.spec.selected {
            SelectedModel::RuriV3_310m => {
                let prefixed: Vec<String> = texts
                    .iter()
                    .map(|text| format!("{RURI_PASSAGE_PREFIX}{text}"))
                    .collect();
                self.model
                    .embed(&prefixed, Some(8))
                    .map_err(|e| Error::msg(format!("passage embedding failed: {e}")))
            }
            SelectedModel::Builtin(_) => self
                .model
                .passage_embed(texts, Some(16))
                .map_err(|e| Error::msg(format!("passage embedding failed: {e}"))),
        }
    }
}

pub struct VectorRuntime {
    pub embedder: Embedder,
    pub provisions: Vec<(i64, Vec<f32>)>,
    pub issues: Vec<(String, Vec<f32>)>,
}

impl VectorRuntime {
    pub fn load(store: &Store, cache_dir: impl AsRef<Path>) -> Result<Self> {
        let model_name = store
            .current_embedding_model_name()?
            .unwrap_or_else(|| DEFAULT_MODEL_NAME.to_string());
        let embedder = Embedder::load_named(cache_dir, false, &model_name)?;
        let provisions = store.load_provision_vectors()?;
        let issues = store.load_issue_vectors()?;
        if provisions.is_empty() {
            return Err(Error::msg(
                "no provision vectors in the database; run `olk sync` first",
            ));
        }
        if let Some((_, vector)) = provisions.first() {
            if vector.len() != embedder.dim() {
                return Err(Error::msg(format!(
                    "stored vectors have dimension {}, but {} expects {}",
                    vector.len(),
                    embedder.model_name(),
                    embedder.dim()
                )));
            }
        }
        Ok(Self {
            embedder,
            provisions,
            issues,
        })
    }
}

pub fn index_embeddings(
    store: &mut Store,
    issues: Option<&IssueCatalog>,
    cache_dir: impl AsRef<Path>,
    model_name: &str,
) -> Result<()> {
    let embedder = Embedder::load_named(cache_dir, true, model_name)?;
    let model_id =
        store.upsert_embedding_model(embedder.model_name(), RUNTIME_VERSION, embedder.dim())?;

    let corpus = store.load_search_corpus(None)?;
    let texts: Vec<String> = corpus
        .iter()
        .map(|p| match &p.caption {
            Some(caption) if !caption.is_empty() => format!("{caption}\n{}", p.text),
            _ => p.text.clone(),
        })
        .collect();
    let vectors = embedder.embed_passages(&texts)?;
    if vectors.len() != corpus.len() {
        return Err(Error::msg("provision embedding count mismatch"));
    }
    store.replace_provision_vectors(
        model_id,
        corpus
            .iter()
            .zip(vectors.iter())
            .map(|(p, v)| (p.id, v.as_slice())),
    )?;

    if let Some(catalog) = issues {
        let issue_texts: Vec<String> = catalog.issues.iter().map(issue_passage).collect();
        let issue_vectors = embedder.embed_passages(&issue_texts)?;
        if issue_vectors.len() != catalog.issues.len() {
            return Err(Error::msg("issue embedding count mismatch"));
        }
        store.replace_issue_vectors(
            model_id,
            catalog
                .issues
                .iter()
                .zip(issue_texts.iter())
                .zip(issue_vectors.iter())
                .map(|((issue, text), vector)| {
                    (issue.id.as_str(), text.as_str(), vector.as_slice())
                }),
        )?;
    }
    Ok(())
}

pub fn issue_passage(issue: &crate::issues::IssueRecord) -> String {
    let mut parts = vec![issue.title.clone(), issue.summary.clone()];
    parts.extend(issue.triggers.iter().cloned());
    parts.join("\n")
}

fn load_builtin(cache_dir: &Path, builtin: BuiltinModel) -> Result<TextEmbedding> {
    let model = match builtin {
        BuiltinModel::MultilingualE5Base => EmbeddingModel::MultilingualE5Base,
        BuiltinModel::MultilingualE5Large => EmbeddingModel::MultilingualE5Large,
        BuiltinModel::BgeM3 => EmbeddingModel::BGEM3,
    };
    TextEmbedding::try_new(
        TextInitOptions::new(model)
            .with_cache_dir(cache_dir.to_path_buf())
            .with_show_download_progress(true),
    )
    .map_err(|e| Error::msg(format!("failed to load embedding model: {e}")))
}

fn load_ruri(cache_dir: &Path, allow_download: bool) -> Result<TextEmbedding> {
    let dir = cache_dir.join("ruri-v3-310m");
    fs::create_dir_all(&dir)?;
    let files = [
        (
            "https://huggingface.co/onnx-community/ruri-v3-310m-ONNX/resolve/main/onnx/model.onnx",
            dir.join("model.onnx"),
        ),
        (
            "https://huggingface.co/cl-nagoya/ruri-v3-310m/resolve/main/tokenizer.json",
            dir.join("tokenizer.json"),
        ),
        (
            "https://huggingface.co/cl-nagoya/ruri-v3-310m/resolve/main/config.json",
            dir.join("config.json"),
        ),
        (
            "https://huggingface.co/cl-nagoya/ruri-v3-310m/resolve/main/special_tokens_map.json",
            dir.join("special_tokens_map.json"),
        ),
        (
            "https://huggingface.co/cl-nagoya/ruri-v3-310m/resolve/main/tokenizer_config.json",
            dir.join("tokenizer_config.json"),
        ),
    ];
    for (url, path) in &files {
        if path.exists() && path.metadata().map(|m| m.len() > 0).unwrap_or(false) {
            continue;
        }
        if !allow_download {
            return Err(Error::msg(format!(
                "ruri model file missing at {}; run `olk sync --model cl-nagoya/ruri-v3-310m` first",
                path.display()
            )));
        }
        download_file(url, path)?;
    }

    let user_model = UserDefinedEmbeddingModel {
        onnx_file: fs::read(dir.join("model.onnx"))?,
        external_initializers: Vec::new(),
        tokenizer_files: TokenizerFiles {
            tokenizer_file: fs::read(dir.join("tokenizer.json"))?,
            config_file: fs::read(dir.join("config.json"))?,
            special_tokens_map_file: fs::read(dir.join("special_tokens_map.json"))?,
            tokenizer_config_file: fs::read(dir.join("tokenizer_config.json"))?,
        },
        pooling: Some(Pooling::Mean),
        quantization: QuantizationMode::None,
        output_key: None,
    };
    TextEmbedding::try_new_from_user_defined(user_model, InitOptionsUserDefined::default())
        .map_err(|e| Error::msg(format!("failed to load ruri-v3-310m: {e}")))
}

fn download_file(url: &str, dest: &Path) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = dest.with_extension("part");
    let response = reqwest::blocking::get(url)
        .map_err(|e| Error::msg(format!("failed to download {url}: {e}")))?;
    if !response.status().is_success() {
        return Err(Error::msg(format!(
            "failed to download {url}: HTTP {}",
            response.status()
        )));
    }
    let bytes = response
        .bytes()
        .map_err(|e| Error::msg(format!("failed to read {url}: {e}")))?;
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&bytes)?;
    fs::rename(&tmp, dest)?;
    Ok(())
}

fn cache_looks_populated(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|entries| entries.filter_map(|e| e.ok()).next().is_some())
        .unwrap_or(false)
}
