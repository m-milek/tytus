use super::*;
use crate::test_support;

const PASSPHRASE: &str = "correct horse battery staple";
const NEW_PASSPHRASE: &str = "another long passphrase";

fn secret(passphrase: &str) -> Zeroizing<String> {
    Zeroizing::new(passphrase.to_owned())
}

fn has_master_key(node_service: &NodeService) -> bool {
    node_service.master_key.read().unwrap().is_some()
}

async fn stored_passphrase_works(node_repository: &NodeRepository, passphrase: &str) -> bool {
    let node_record = node_repository.find_own_record().await.unwrap().unwrap();
    node_record.unwrap_master_key(passphrase).is_ok()
}

#[tokio::test]
async fn set_up_creates_record_and_key_file() {
    let (node_service, node_repository, _dir) = test_support::node_service().await;

    node_service
        .set_up("alice".into(), secret(PASSPHRASE))
        .await
        .unwrap();

    let node_record = node_repository.find_own_record().await.unwrap().unwrap();
    assert_eq!(node_record.name, "alice");
    let (key_file_node_id, _) = key_file::read(&node_service.key_file_path)
        .unwrap()
        .unwrap();
    assert_eq!(key_file_node_id, node_record.id);
    assert!(has_master_key(&node_service));
}

#[tokio::test]
async fn set_up_rejects_second_setup() {
    let (node_service, _node_repository, _dir) = test_support::node_service().await;
    node_service
        .set_up("alice".into(), secret(PASSPHRASE))
        .await
        .unwrap();

    let result = node_service
        .set_up("bob".into(), secret(NEW_PASSPHRASE))
        .await;
    assert!(matches!(result, Err(NodeError::AlreadyExists)));
}

#[tokio::test]
async fn set_up_rejects_invalid_name() {
    let (node_service, node_repository, _dir) = test_support::node_service().await;

    let result = node_service
        .set_up("alice smith".into(), secret(PASSPHRASE))
        .await;

    assert!(matches!(result, Err(NodeError::Invalid(_))));
    assert!(node_repository.find_own_record().await.unwrap().is_none());
}

#[tokio::test]
async fn log_in_stores_master_key() {
    let (node_service, _node_repository, _dir) =
        test_support::set_up_node_service(PASSPHRASE).await;

    node_service.log_in(secret(PASSPHRASE)).await.unwrap();

    assert!(has_master_key(&node_service));
    assert!(node_service.key_file_path.exists());
}

#[tokio::test]
async fn log_in_rejects_wrong_passphrase() {
    let (node_service, _node_repository, _dir) =
        test_support::set_up_node_service(PASSPHRASE).await;

    let result = node_service
        .log_in(secret("wrong horse battery staple"))
        .await;

    assert!(matches!(result, Err(NodeError::WrongPassphrase)));
    assert!(!has_master_key(&node_service));
}

#[tokio::test]
async fn log_in_needs_setup() {
    let (node_service, _node_repository, _dir) = test_support::node_service().await;
    let result = node_service.log_in(secret(PASSPHRASE)).await;
    assert!(matches!(result, Err(NodeError::NotSetUp)));
}

#[tokio::test]
async fn log_in_is_busy_during_other_check() {
    let (node_service, _node_repository, _dir) =
        test_support::set_up_node_service(PASSPHRASE).await;
    let _held_argon2_permit = node_service.try_argon2_permit().unwrap();

    let result = node_service.log_in(secret(PASSPHRASE)).await;
    assert!(matches!(result, Err(NodeError::Busy)));
}

#[tokio::test]
async fn change_passphrase_rewraps_master_key() {
    let (node_service, node_repository, _dir) = test_support::set_up_node_service(PASSPHRASE).await;

    node_service
        .change_passphrase(secret(PASSPHRASE), secret(NEW_PASSPHRASE))
        .await
        .unwrap();

    assert!(stored_passphrase_works(&node_repository, NEW_PASSPHRASE).await);
    assert!(!stored_passphrase_works(&node_repository, PASSPHRASE).await);
}

#[tokio::test]
async fn change_passphrase_rejects_wrong_old_passphrase() {
    let (node_service, node_repository, _dir) = test_support::set_up_node_service(PASSPHRASE).await;

    let result = node_service
        .change_passphrase(secret("wrong horse battery staple"), secret(NEW_PASSPHRASE))
        .await;

    assert!(matches!(result, Err(NodeError::WrongPassphrase)));
    assert!(stored_passphrase_works(&node_repository, PASSPHRASE).await);
}

#[tokio::test]
async fn change_passphrase_rejects_short_new_passphrase() {
    let (node_service, node_repository, _dir) = test_support::set_up_node_service(PASSPHRASE).await;

    let result = node_service
        .change_passphrase(secret(PASSPHRASE), secret("too short"))
        .await;

    assert!(matches!(result, Err(NodeError::Invalid(_))));
    assert!(stored_passphrase_works(&node_repository, PASSPHRASE).await);
}

#[tokio::test]
async fn loads_key_file_of_own_node() {
    let (node_service, node_repository, _dir) = test_support::node_service().await;
    let (node_record, master_key) = NodeRecord::new("alice".into(), PASSPHRASE);
    node_repository
        .insert_own_record(&node_record)
        .await
        .unwrap();
    key_file::write(&node_service.key_file_path, node_record.id, &master_key).unwrap();

    node_service.load_key_file().await.unwrap();
    assert!(has_master_key(&node_service));
}

#[tokio::test]
async fn starts_locked_without_key_file() {
    let (node_service, _node_repository, _dir) = test_support::node_service().await;
    node_service.load_key_file().await.unwrap();
    assert!(!has_master_key(&node_service));
}

#[tokio::test]
async fn rejects_key_file_of_other_node() {
    let (node_service, node_repository, _dir) = test_support::node_service().await;
    let (node_record, _) = NodeRecord::new("alice".into(), PASSPHRASE);
    node_repository
        .insert_own_record(&node_record)
        .await
        .unwrap();
    let other_node_id = Uuid::new_v4();
    key_file::write(
        &node_service.key_file_path,
        other_node_id,
        &MasterKey::generate(),
    )
    .unwrap();

    let result = node_service.load_key_file().await;
    assert!(matches!(result, Err(NodeError::KeyFileOfOtherNode(_))));
}

#[tokio::test]
async fn rejects_key_file_without_setup() {
    let (node_service, _node_repository, _dir) = test_support::node_service().await;
    key_file::write(
        &node_service.key_file_path,
        Uuid::new_v4(),
        &MasterKey::generate(),
    )
    .unwrap();

    let result = node_service.load_key_file().await;
    assert!(matches!(result, Err(NodeError::KeyFileWithoutSetup(_))));
}
