use std::fmt::{Display, Write};

use sqlx::any::{AnyArguments, AnyRow};
use sqlx::query::QueryAs;
use sqlx::{Any, Arguments, Encode, FromRow, Type};

pub struct QueryBuilder<'args> {
    sql: String,
    arguments: AnyArguments<'args>,
    bound_count: usize,
}

impl<'args> QueryBuilder<'args> {
    pub fn new(initial_sql: impl Into<String>) -> Self {
        Self {
            sql: initial_sql.into(),
            arguments: AnyArguments::default(),
            bound_count: 0,
        }
    }

    pub fn push(&mut self, sql: impl Display) -> &mut Self {
        write!(self.sql, "{sql}").expect("writing to a String cannot fail");
        self
    }

    pub fn push_bind<T>(&mut self, value: T) -> &mut Self
    where
        T: 'args + Encode<'args, Any> + Type<Any>,
    {
        self.arguments.add(value).expect("query values can always be encoded");
        self.bound_count += 1;
        write!(self.sql, "${}", self.bound_count).expect("writing to a String cannot fail");
        self
    }

    pub fn push_bind_list<T>(&mut self, values: impl IntoIterator<Item = T>) -> &mut Self
    where
        T: 'args + Encode<'args, Any> + Type<Any>,
    {
        for (position, value) in values.into_iter().enumerate() {
            if position > 0 {
                self.push(", ");
            }
            self.push_bind(value);
        }
        self
    }

    pub fn build_query_as<T>(&mut self) -> QueryAs<'_, Any, T, AnyArguments<'_>>
    where
        T: for<'row> FromRow<'row, AnyRow>,
    {
        sqlx::query_as_with(&self.sql, std::mem::take(&mut self.arguments))
    }
}

pub fn numbered_placeholders(first_number: usize, count: usize) -> String {
    (first_number..first_number + count)
        .map(|number| format!("${number}"))
        .collect::<Vec<_>>()
        .join(", ")
}
