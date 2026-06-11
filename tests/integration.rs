//! Focused One 集成测试

#[test]
fn test_todo_add() {
    let mut store = focused_one::todo::TodoStore::default();
    let item = store.add("测试事项".to_string());
    assert_eq!(item.content, "测试事项");
    assert!(!item.completed);
    assert_eq!(store.items.len(), 1);
}

#[test]
fn test_todo_toggle() {
    let mut store = focused_one::todo::TodoStore::default();
    let item = store.add("测试".to_string());
    let id = item.id;

    assert!(store.toggle(id));
    assert!(store.items[0].completed);

    assert!(store.toggle(id));
    assert!(!store.items[0].completed);
}

#[test]
fn test_todo_remove() {
    let mut store = focused_one::todo::TodoStore::default();
    let item = store.add("测试".to_string());
    let id = item.id;

    assert!(store.remove(id));
    assert!(store.items.is_empty());
    assert!(!store.remove(id)); // 重复删除返回 false
}

#[test]
fn test_config_default() {
    let cfg = focused_one::config::AppConfig::default();
    assert!(cfg.mouse_pass_through);
    assert_eq!(cfg.position, "top-right");
    assert_eq!(cfg.monitor_index, 0);
}
