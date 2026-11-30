#[derive(Debug)]
pub enum QueryError {
    NotFound(Object),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for QueryError {
    fn from(e: sqlx::Error) -> Self {
        Self::Db(e)
    }
}

#[derive(Debug)]
pub enum Object {
    Board(String),
    Thread(i64),
}
