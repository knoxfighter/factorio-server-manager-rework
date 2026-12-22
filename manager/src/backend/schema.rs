// @generated automatically by Diesel CLI.

diesel::table! {
    instances (id) {
        id -> Integer,
        name -> Text,
        factorio_version -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Integer,
        username -> Text,
        password -> Text,
    }
}

diesel::allow_tables_to_appear_in_same_query!(instances, users,);
