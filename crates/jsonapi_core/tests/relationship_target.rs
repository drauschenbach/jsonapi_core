//! The derive infers a relationship's target type through `RelationshipTarget`,
//! for `Relationship<T>`, wrappers of it, and other crates' relationship types.
#![cfg(feature = "derive")]

use jsonapi_core::{
    JsonApi, Relationship, RelationshipTarget, ResourceIdentifier, ResourceObject, ResourceType,
};
use serde::{Deserialize, Serialize};
use std::marker::PhantomData;

/// A relationship type of another crate, like a data framework's `BelongsTo<T>`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct BelongsTo<T> {
    data: Option<ResourceIdentifier>,
    #[serde(skip)]
    target: PhantomData<T>,
}

impl<T: ResourceType> RelationshipTarget for BelongsTo<T> {
    type Target = T;
}

#[derive(Clone, Debug, PartialEq, JsonApi)]
#[jsonapi(type = "people")]
struct Person {
    #[jsonapi(id)]
    id: String,
}

#[derive(Clone, Debug, PartialEq, JsonApi)]
#[jsonapi(type = "tags")]
struct Tag {
    #[jsonapi(id)]
    id: String,
}

#[derive(Clone, Debug, PartialEq, JsonApi)]
#[jsonapi(type = "articles", case = "camelCase")]
struct Article {
    #[jsonapi(id)]
    id: String,
    #[jsonapi(relationship)]
    author: Relationship<Person>,
    #[jsonapi(relationship)]
    reviewer: Option<Relationship<Person>>,
    #[jsonapi(relationship)]
    tags: Vec<Relationship<Tag>>,
    #[jsonapi(relationship)]
    boxed_editor: Box<Relationship<Person>>,
    #[jsonapi(relationship)]
    owner: BelongsTo<Person>,
    #[jsonapi(relationship)]
    co_owner: Option<BelongsTo<Person>>,
    #[jsonapi(relationship, type = "labels")]
    labels: Vec<Relationship<Tag>>,
}

#[test]
fn infers_the_targets_of_relationships_through_relationship_target() {
    assert_eq!(
        Article::type_info().relationships,
        &[
            ("author", "people"),
            ("reviewer", "people"),
            ("tags", "tags"),
            ("boxedEditor", "people"),
            ("owner", "people"),
            ("coOwner", "people"),
            ("labels", "labels"),
        ]
    );
}
