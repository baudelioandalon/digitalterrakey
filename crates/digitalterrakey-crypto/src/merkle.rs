use digitalterrakey_domain::{
    BuoyTickState, MerkleInclusionProof, MerkleProofStep, ARCHITECT_DOMAIN_PREFIX,
};

fn hash_leaf(state: &BuoyTickState) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:BUOY_LEAF").as_bytes());
    hasher.update(&(state.buoy_id.len() as u32).to_be_bytes());
    hasher.update(state.buoy_id.as_bytes());
    hasher.update(state.root_hex.as_bytes());
    hasher.update(state.current_fragment.as_str().as_bytes());
    hasher.update(&state.last_observed_at_ms.to_be_bytes());
    *hasher.finalize().as_bytes()
}

fn hash_node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(format!("{ARCHITECT_DOMAIN_PREFIX}:MERKLE_NODE").as_bytes());
    hasher.update(left);
    hasher.update(right);
    *hasher.finalize().as_bytes()
}

#[derive(Debug, Clone)]
pub struct BuoyMerkleTree {
    buoy_ids: Vec<String>,
    levels: Vec<Vec<[u8; 32]>>,
}

impl BuoyMerkleTree {
    pub fn from_buoy_states(states: &[BuoyTickState]) -> Self {
        let mut sorted: Vec<&BuoyTickState> = states.iter().collect();
        sorted.sort_by(|a, b| a.buoy_id.cmp(&b.buoy_id));

        if sorted.is_empty() {
            let empty_root = *blake3::hash(format!("{ARCHITECT_DOMAIN_PREFIX}:EMPTY_BUOYS").as_bytes()).as_bytes();
            return Self {
                buoy_ids: Vec::new(),
                levels: vec![vec![empty_root]],
            };
        }

        let buoy_ids: Vec<String> = sorted.iter().map(|s| s.buoy_id.clone()).collect();
        let leaves: Vec<[u8; 32]> = sorted.iter().map(|s| hash_leaf(s)).collect();
        let mut levels = vec![leaves];

        while levels.last().expect("non-empty").len() > 1 {
            let prev = levels.last().expect("non-empty");
            let mut next = Vec::with_capacity(prev.len().div_ceil(2));
            let mut idx = 0;
            while idx < prev.len() {
                let left = prev[idx];
                let right = if idx + 1 < prev.len() { prev[idx + 1] } else { left };
                next.push(hash_node(&left, &right));
                idx += 2;
            }
            levels.push(next);
        }

        Self { buoy_ids, levels }
    }

    pub fn root(&self) -> [u8; 32] {
        self.levels.last().expect("root level")[0]
    }

    pub fn proof_for_buoy(&self, tick_unix_sec: i64, buoy_id: &str) -> Option<MerkleInclusionProof> {
        let mut idx = self.buoy_ids.iter().position(|id| id == buoy_id)?;
        let leaf = self.levels[0][idx];
        let mut steps = Vec::new();

        for level in &self.levels[..self.levels.len() - 1] {
            let is_right = idx % 2 == 1;
            let sibling_idx = if is_right {
                idx - 1
            } else if idx + 1 < level.len() {
                idx + 1
            } else {
                idx
            };
            steps.push(MerkleProofStep {
                sibling_hex: hex::encode(level[sibling_idx]),
                is_left: is_right,
            });
            idx /= 2;
        }

        Some(MerkleInclusionProof {
            tick_unix_sec,
            buoy_id: buoy_id.to_string(),
            leaf_hex: hex::encode(leaf),
            root_hex: hex::encode(self.root()),
            steps,
        })
    }
}

pub fn verify_merkle_proof(proof: &MerkleInclusionProof) -> bool {
    let Ok(leaf_vec) = hex::decode(&proof.leaf_hex) else { return false };
    let Ok(root_vec) = hex::decode(&proof.root_hex) else { return false };
    let Ok(mut current): Result<[u8; 32], _> = leaf_vec.try_into() else { return false };
    let Ok(expected_root): Result<[u8; 32], _> = root_vec.try_into() else { return false };

    for step in &proof.steps {
        let Ok(sib_vec) = hex::decode(&step.sibling_hex) else { return false };
        let Ok(sibling): Result<[u8; 32], _> = sib_vec.try_into() else { return false };
        current = if step.is_left {
            hash_node(&sibling, &current)
        } else {
            hash_node(&current, &sibling)
        };
    }
    current == expected_root
}
