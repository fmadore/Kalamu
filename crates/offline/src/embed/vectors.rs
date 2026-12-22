//! The vectors read from what `llama-server` answers, a text's and an image's alike, and made
//! ready to be compared.

use kalamu_core::ProviderError;
use serde_json::Value;

use crate::llama_server::Reply;

/// Reads the single vector returned by `llama-server` `POST /embedding`, handling both the
/// pooled `[{"embedding": [[f32, …]]}]` and flat `[{"embedding": [f32, …]}]` shapes.
pub(super) fn vector(reply: &Reply, engine: &str) -> Result<Vec<f32>, ProviderError> {
    if reply.status != 200 {
        let detail = String::from_utf8_lossy(&reply.body);
        return Err(ProviderError::Other(format!(
            "The {engine} failed ({}): {}",
            reply.status,
            detail.trim()
        )));
    }
    let parsed: Value = serde_json::from_slice(&reply.body).map_err(|e| {
        ProviderError::Other(format!(
            "The {engine} sent an unreadable embedding answer: {e}"
        ))
    })?;
    let entry = parsed
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|v| v.get("embedding"))
        .ok_or_else(|| {
            ProviderError::Other(format!("The {engine} returned no embedding vector"))
        })?;
    let numbers = if let Some(nested) = entry
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_array)
    {
        nested
    } else if let Some(flat) = entry.as_array() {
        flat
    } else {
        return Err(ProviderError::Other(format!(
            "The {engine} returned an unexpected embedding shape"
        )));
    };
    let mut out = Vec::with_capacity(numbers.len());
    for v in numbers {
        let Some(f) = v.as_f64() else {
            return Err(ProviderError::Other(format!(
                "The {engine} returned a non-numeric vector element"
            )));
        };
        #[allow(clippy::cast_possible_truncation)]
        out.push(f as f32);
    }
    Ok(out)
}

/// The vectors checked against what was asked, cut to `dimensions` and each made of length 1:
/// one for each of `count` texts, each of the model's own length, every number finite.
/// EmbeddingGemma 2 was trained so that its first dimensions carry the most (Matryoshka); a cut
/// vector is no longer of length 1, so it is normalised after the cut.
pub(super) fn finish(
    vectors: Vec<Vec<f32>>,
    count: usize,
    native: usize,
    dimensions: usize,
) -> Result<Vec<Vec<f32>>, ProviderError> {
    if vectors.len() != count {
        return Err(ProviderError::Other(format!(
            "The offline embedding model gave {} vectors for {count} texts",
            vectors.len()
        )));
    }
    vectors
        .into_iter()
        .map(|mut vector| {
            if vector.len() != native {
                return Err(ProviderError::Other(format!(
                    "The offline embedding model gave a vector of {} numbers, not {native}",
                    vector.len()
                )));
            }
            vector.truncate(dimensions);
            let norm = vector
                .iter()
                .map(|x| f64::from(*x) * f64::from(*x))
                .sum::<f64>()
                .sqrt();
            if !norm.is_finite() || norm == 0.0 {
                return Err(ProviderError::Other(
                    "The offline embedding model gave a vector that cannot be used".into(),
                ));
            }
            for x in &mut vector {
                // Back to single precision after dividing in double.
                #[allow(clippy::cast_possible_truncation)]
                let unit = (f64::from(*x) / norm) as f32;
                *x = unit;
            }
            Ok(vector)
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn embedding_reply_reads_both_nested_and_flat_arrays() {
        let nested = Reply {
            status: 200,
            body: br#"[{"index":0,"embedding":[[0.25,-0.5,0.75]]}]"#.to_vec(),
        };
        assert_eq!(vector(&nested, "engine").unwrap(), vec![0.25, -0.5, 0.75]);

        let flat = Reply {
            status: 200,
            body: br#"[{"index":0,"embedding":[0.5,0.5]}]"#.to_vec(),
        };
        assert_eq!(vector(&flat, "engine").unwrap(), vec![0.5, 0.5]);

        let bad = Reply {
            status: 500,
            body: b"Failed to tokenize prompt".to_vec(),
        };
        assert!(vector(&bad, "engine").is_err());
    }

    #[test]
    fn vectors_are_counted_measured_cut_and_normalised() {
        let unit = finish(vec![vec![3.0, 4.0, 0.0, 0.0]], 1, 4, 4).unwrap();
        assert_eq!(unit, [vec![0.6, 0.8, 0.0, 0.0]]);
        // Cut to two numbers, then of length 1 again.
        let cut = finish(vec![vec![0.0, 2.0, 5.0, 5.0]], 1, 4, 2).unwrap();
        assert_eq!(cut, [vec![0.0, 1.0]]);
        let norm: f32 = finish(vec![vec![0.1, 0.2, 0.3, 0.4]], 1, 4, 4).unwrap()[0]
            .iter()
            .map(|x| x * x)
            .sum();
        assert!((norm - 1.0).abs() < 1e-6, "{norm}");
        assert!(matches!(
            finish(vec![vec![1.0; 4]], 2, 4, 4),
            Err(ProviderError::Other(m)) if m.contains("1 vectors for 2 texts")
        ));
        assert!(matches!(
            finish(vec![vec![1.0; 3]], 1, 4, 4),
            Err(ProviderError::Other(m)) if m.contains("3 numbers, not 4")
        ));
        assert!(finish(vec![vec![0.0; 4]], 1, 4, 4).is_err());
        assert!(finish(vec![vec![f32::INFINITY, 0.0, 0.0, 0.0]], 1, 4, 4).is_err());
    }
}
