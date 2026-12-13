// A relationship field whose type does not implement `RelationshipTarget` names
// no target type, so it must fail to compile rather than silently drop out of
// `TypeInfo.relationships`, unless it gives an explicit `type = "..."`.
use jsonapi_core::JsonApi;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Opaque {
    id: String,
}

#[derive(JsonApi)]
#[jsonapi(type = "articles")]
struct Article {
    #[jsonapi(id)]
    id: String,
    #[jsonapi(relationship)]
    author: Opaque,
}

fn main() {}
