use sqlx::error::BoxDynError;
use sqlx::postgres::PgArguments;
use sqlx::{Arguments, Encode, Postgres, Type};

#[derive(Default)]
pub struct Params {
    args: PgArguments,
    count: usize,
    error: Option<BoxDynError>,
}

impl std::fmt::Debug for Params {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Params")
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

impl Params {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bind<'q, T>(&mut self, value: T) -> String
    where
        T: Encode<'q, Postgres> + Type<Postgres>,
    {
        if let Err(error) = self.args.add(value)
            && self.error.is_none()
        {
            self.error = Some(error);
        }
        self.count += 1;
        format!("${}", self.count)
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn finish(self) -> Result<PgArguments, BoxDynError> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(self.args),
        }
    }
}

pub fn and(predicates: &[String]) -> String {
    match predicates {
        [] => "true".to_owned(),
        [single] => single.clone(),
        many => format!("({})", many.join(" and ")),
    }
}

pub fn or(predicates: &[String]) -> String {
    match predicates {
        [] => "false".to_owned(),
        [single] => single.clone(),
        many => format!("({})", many.join(" or ")),
    }
}

pub fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_placeholders() {
        let mut params = Params::new();
        assert_eq!(params.bind(1_i32), "$1");
        assert_eq!(params.bind("x"), "$2");
        assert_eq!(params.len(), 2);
        assert!(params.finish().is_ok());
    }

    #[test]
    fn combines_predicates() {
        assert_eq!(and(&[]), "true");
        assert_eq!(and(&["a".to_owned()]), "a");
        assert_eq!(and(&["a".to_owned(), "b".to_owned()]), "(a and b)");
        assert_eq!(or(&["a".to_owned(), "b".to_owned()]), "(a or b)");
        assert_eq!(literal("it's"), "'it''s'");
    }
}
