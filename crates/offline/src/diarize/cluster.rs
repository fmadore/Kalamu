//! Speaker-embedding clustering: L2 normalisation and average-linkage (UPGMA) Agglomerative
//! Hierarchical Clustering on cosine distance.
//!
//! Runs over the whole recording piece at once so speaker labels stay consistent across every
//! 10-second segmentation window of a piece. When the researcher specifies the expected number
//! of speakers (`SetupOptions::speakers`), clustering merges down to that count; otherwise it
//! stops once the closest pair of clusters exceeds [`DEFAULT_COSINE_THRESHOLD`].

/// Cosine distance (`1 - cos_sim`) above which two clusters stay separate when the speaker count
/// is not given. Matches pyannote 3.1's `0.70` operating point on WeSpeaker ResNet34-LM
/// embeddings (verified on `samples/interview-two-speakers.wav`: intra-speaker ≤ 0.62,
/// inter-speaker 0.78).
pub(super) const DEFAULT_COSINE_THRESHOLD: f32 = 0.70;

/// Normalises `v` to unit L2 length in place; leaves a near-zero vector untouched.
pub(super) fn l2_normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-12 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

/// Cosine distance in `[0, 2]` between two unit-length vectors.
fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    1.0 - dot.clamp(-1.0, 1.0)
}

/// Clusters unit-length `embeddings` with average-linkage AHC, returning a `0..num_clusters`
/// label for each embedding.
///
/// - When `expected_speakers` is `Some(k)` (with `k >= 1`), merges until at most `k` clusters
///   remain regardless of distance.
/// - Otherwise merges while the closest cluster pair's average cosine distance is at most
///   `threshold`.
pub(super) fn agglomerative(
    embeddings: &[Vec<f32>],
    threshold: f32,
    expected_speakers: Option<u32>,
) -> Vec<usize> {
    let n = embeddings.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![0];
    }
    let target_clusters = expected_speakers
        .filter(|&k| k >= 1)
        .map(|k| usize::try_from(k).unwrap_or(1));
    if target_clusters == Some(1) {
        return vec![0; n];
    }

    let mut dist = vec![vec![0.0f32; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let d = cosine_distance(&embeddings[i], &embeddings[j]);
            dist[i][j] = d;
            dist[j][i] = d;
        }
    }

    let mut clusters: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
    while clusters.len() > 1 {
        if target_clusters.is_some_and(|k| clusters.len() <= k) {
            break;
        }
        let mut best_dist = f32::INFINITY;
        let mut best_pair = (0usize, 1usize);
        for i in 0..clusters.len() {
            for j in (i + 1)..clusters.len() {
                let mut sum = 0.0f32;
                for &a in &clusters[i] {
                    for &b in &clusters[j] {
                        sum += dist[a][b];
                    }
                }
                let avg = sum / (clusters[i].len() * clusters[j].len()) as f32;
                if avg < best_dist {
                    best_dist = avg;
                    best_pair = (i, j);
                }
            }
        }
        if target_clusters.is_none() && best_dist > threshold {
            break;
        }
        let (first, second) = best_pair;
        let merged = clusters.remove(second);
        clusters[first].extend(merged);
    }

    let mut labels = vec![0usize; n];
    for (cluster_id, members) in clusters.iter().enumerate() {
        for &member in members {
            labels[member] = cluster_id;
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(mut v: Vec<f32>) -> Vec<f32> {
        l2_normalize(&mut v);
        v
    }

    #[test]
    fn separates_orthogonal_groups_automatically() {
        let embs = vec![
            unit(vec![1.0, 0.05, 0.0]),
            unit(vec![0.98, -0.04, 0.02]),
            unit(vec![0.0, 1.0, 0.03]),
            unit(vec![-0.02, 0.99, -0.05]),
            unit(vec![0.01, 0.0, 1.0]),
        ];
        let labels = agglomerative(&embs, DEFAULT_COSINE_THRESHOLD, None);
        assert_eq!(labels[0], labels[1]);
        assert_eq!(labels[2], labels[3]);
        assert_ne!(labels[0], labels[2]);
        assert_ne!(labels[0], labels[4]);
        assert_ne!(labels[2], labels[4]);
    }

    #[test]
    fn explicit_speaker_count_overrides_threshold() {
        let embs = vec![
            unit(vec![1.0, 0.0, 0.0]),
            unit(vec![0.0, 1.0, 0.0]),
            unit(vec![0.0, 0.0, 1.0]),
        ];
        let two = agglomerative(&embs, DEFAULT_COSINE_THRESHOLD, Some(2));
        let distinct: std::collections::HashSet<usize> = two.into_iter().collect();
        assert_eq!(distinct.len(), 2);

        let one = agglomerative(&embs, DEFAULT_COSINE_THRESHOLD, Some(1));
        assert_eq!(one, [0, 0, 0]);
    }

    #[test]
    fn empty_and_singleton_inputs_do_not_panic() {
        assert!(agglomerative(&[], DEFAULT_COSINE_THRESHOLD, None).is_empty());
        assert_eq!(
            agglomerative(&[unit(vec![1.0, 0.0])], DEFAULT_COSINE_THRESHOLD, None),
            [0]
        );
    }
}
