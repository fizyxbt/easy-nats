use super::super::common::{matches_query, searchable_json_payload};
use super::super::types::{KvBucketState, SearchCacheKey};

pub(super) fn visible_key_count(state: &mut KvBucketState) -> usize {
    if state.search.is_active() {
        filtered_key_indices(state).len()
    } else {
        state.keys.len()
    }
}

pub(super) fn filtered_key_indices(state: &mut KvBucketState) -> &[usize] {
    if !state.search.is_active() {
        return &[];
    }

    let cache_key = SearchCacheKey::from_state(&state.search);
    let selected_key = if state.search.secondary {
        state.selected_key.clone()
    } else {
        None
    };
    let needs_refresh = match &state.cached_filtered {
        Some((generation, cached_key, cached_selected_key, _)) => {
            *generation != state.search_generation
                || *cached_key != cache_key
                || *cached_selected_key != selected_key
        }
        None => true,
    };

    if needs_refresh {
        let query = state.search.normalized_query();
        let rows = state
            .keys
            .iter()
            .enumerate()
            .filter_map(|(idx, key)| kv_key_matches(state, key, &query).then_some(idx))
            .collect();
        state.cached_filtered = Some((state.search_generation, cache_key, selected_key, rows));
    }

    state
        .cached_filtered
        .as_ref()
        .map(|(_, _, _, rows)| rows.as_slice())
        .unwrap_or(&[])
}

fn kv_key_matches(state: &KvBucketState, key: &str, query: &str) -> bool {
    if query.is_empty() || (!state.search.primary && !state.search.secondary) {
        return true;
    }
    let key_matches = state.search.primary && matches_query(key, query);
    let fetched_value_matches = state.search.secondary
        && state
            .fetched_values
            .get(key)
            .is_some_and(|value| matches_query(value, query));
    let history_matches = state.search.secondary
        && state.selected_key.as_deref() == Some(key)
        && state
            .history
            .iter()
            .any(|item| matches_query(&searchable_json_payload(item), query));
    key_matches || fetched_value_matches || history_matches
}
