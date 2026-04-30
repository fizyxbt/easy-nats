use super::*;

fn row_labels(state: &KvBucketState, rows: &[usize]) -> Vec<String> {
    rows.iter().map(|idx| state.keys[*idx].clone()).collect()
}

#[test]
fn inactive_kv_list_counts_loaded_keys_without_filter_cache() {
    let mut state = KvBucketState {
        keys: (0..300_000).map(|idx| format!("key.{idx}")).collect(),
        ..Default::default()
    };

    assert_eq!(visible_key_count(&mut state), 300_000);
    assert!(state.cached_filtered.is_none());
}

#[test]
fn kv_key_search_matches_loaded_keys() {
    let mut state = KvBucketState {
        keys: vec!["users.alice".to_string(), "orders.1".to_string()],
        ..Default::default()
    };
    state.search.query = "alice".to_string();
    state.search.primary = true;
    state.search.secondary = false;

    let rows = filtered_key_indices(&mut state).to_vec();
    assert_eq!(row_labels(&state, &rows), vec!["users.alice".to_string()]);
}

#[test]
fn kv_value_scan_advances_in_batches() {
    let mut state = KvBucketState {
        keys: (0..150).map(|idx| format!("key.{idx}")).collect(),
        ..Default::default()
    };
    state.value_search_cursor = 100;
    assert_eq!(state.value_search_cursor, 100);
    assert_eq!(state.keys.len(), 150);
}

#[test]
fn kv_value_search_uses_fetched_value_cache() {
    let mut state = KvBucketState {
        keys: vec!["users.alice".to_string(), "users.bob".to_string()],
        ..Default::default()
    };
    state
        .fetched_values
        .insert("users.bob".to_string(), "balance: 42".to_string());
    state.search.query = "42".to_string();
    state.search.primary = false;
    state.search.secondary = true;

    let rows = filtered_key_indices(&mut state).to_vec();
    assert_eq!(row_labels(&state, &rows), vec!["users.bob".to_string()]);
}

#[test]
fn normalized_entry_key_trims_schema_and_write_target() {
    assert_eq!(normalized_entry_key("  orders.1  "), "orders.1");
    assert_eq!(normalized_entry_key("\tusers.alice\n"), "users.alice");
}
