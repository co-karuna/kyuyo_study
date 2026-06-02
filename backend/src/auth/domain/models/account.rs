use uuid::Uuid;

#[derive(Debug)]
pub struct Account {
    pub id: Uuid,
    pub email: String,
    pub password_hash: Option<String>,
}
