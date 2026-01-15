/// Macro for defining strongly-typed ID wrapper types using UUIDv7
///
/// This macro generates a newtype wrapper around Uuid with the following:
/// - Serialization/Deserialization support (serde)
/// - Hash and equality comparisons
/// - Display formatting
/// - From<Uuid> conversion (both directions)
/// - new(), generate(), value() methods
///
/// # Example
/// ```
/// use common::define_id;
/// define_id!(UserId);
/// define_id!(TransactionId);
/// ```
#[macro_export]
macro_rules! define_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub struct $name(uuid::Uuid);

        impl $name {
            pub fn new(id: uuid::Uuid) -> Self {
                Self(id)
            }

            pub fn generate() -> Self {
                Self(uuid::Uuid::now_v7())
            }

            pub fn value(&self) -> uuid::Uuid {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<uuid::Uuid> for $name {
            fn from(id: uuid::Uuid) -> Self {
                Self(id)
            }
        }

        impl From<$name> for uuid::Uuid {
            fn from(id: $name) -> Self {
                id.0
            }
        }
    };
}
