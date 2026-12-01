//! Helix endpoints regarding EventSub
//!
//! # Implemented endpoints
//!
//! <!-- generate with "cargo xtask overview" (with a nightly toolchain) -->
//! <!-- BEGIN-OVERVIEW -->
//! <details open><summary style="cursor: pointer">Conduits 🟢 6/6</summary>
//!
//! | Endpoint | Helper | Module |
//! |---|---|---|
//! | [Get Conduits](https://dev.twitch.tv/docs/api/reference/conduits#get-conduits) | [`HelixClient::get_conduits`](crate::helix::HelixClient::get_conduits) | [`get_conduits`] |
//! | [Create Conduits](https://dev.twitch.tv/docs/api/reference/conduits#create-conduits) | [`HelixClient::create_conduit`](crate::helix::HelixClient::create_conduit) | [`create_conduit`] |
//! | [Update Conduits](https://dev.twitch.tv/docs/api/reference/conduits#update-conduits) | [`HelixClient::update_conduit`](crate::helix::HelixClient::update_conduit) | [`update_conduit`] |
//! | [Delete Conduit](https://dev.twitch.tv/docs/api/reference/conduits#delete-conduit) | [`HelixClient::delete_conduit`](crate::helix::HelixClient::delete_conduit) | [`delete_conduit`] |
//! | [Get Conduit Shards](https://dev.twitch.tv/docs/api/reference/conduits#get-conduit-shards) | [`HelixClient::get_conduit_shards`](crate::helix::HelixClient::get_conduit_shards) | [`get_conduit_shards`] |
//! | [Update Conduit Shards](https://dev.twitch.tv/docs/api/reference/conduits#update-conduit-shards) | [`HelixClient::update_conduit_shards`](crate::helix::HelixClient::update_conduit_shards) | [`update_conduit_shards`] |
//!
//! </details>
//!
//! <details open><summary style="cursor: pointer">EventSub 🟢 3/3</summary>
//!
//! | Endpoint | Helper | Module |
//! |---|---|---|
//! | [Get EventSub Subscriptions](https://dev.twitch.tv/docs/api/reference/eventsub#get-eventsub-subscriptions) | [`HelixClient::get_eventsub_subscriptions`](crate::helix::HelixClient::get_eventsub_subscriptions) | [`get_eventsub_subscriptions`] |
//! | [Create EventSub Subscription](https://dev.twitch.tv/docs/api/reference/eventsub#create-eventsub-subscription) | [`HelixClient::create_eventsub_subscription`](crate::helix::HelixClient::create_eventsub_subscription) | [`create_eventsub_subscription`] |
//! | [Delete EventSub Subscription](https://dev.twitch.tv/docs/api/reference/eventsub#delete-eventsub-subscription) | [`HelixClient::delete_eventsub_subscription`](crate::helix::HelixClient::delete_eventsub_subscription) | [`delete_eventsub_subscription`] |
//!
//! </details>
//!
//! <!-- END-OVERVIEW -->

use crate::{
    helix::{self, Request},
    types,
};
use serde_derive::{Deserialize, Serialize};
use std::borrow::Cow;

pub mod create_conduit;
pub mod create_eventsub_subscription;
pub mod delete_conduit;
pub mod delete_eventsub_subscription;
pub mod get_conduit_shards;
pub mod get_conduits;
pub mod get_eventsub_subscriptions;
pub mod update_conduit;
pub mod update_conduit_shards;

#[doc(inline)]
pub use create_conduit::{CreateConduitBody, CreateConduitRequest};
#[doc(inline)]
pub use create_eventsub_subscription::{
    CreateEventSubSubscription, CreateEventSubSubscriptionBody, CreateEventSubSubscriptionRequest,
};
#[doc(inline)]
pub use delete_conduit::{DeleteConduitRequest, DeleteConduitResponse};
#[doc(inline)]
pub use delete_eventsub_subscription::{
    DeleteEventSubSubscription, DeleteEventSubSubscriptionRequest,
};
#[doc(inline)]
pub use get_conduit_shards::{ConduitShards, GetConduitShardsRequest};
#[doc(inline)]
pub use get_conduits::GetConduitsRequest;
#[doc(inline)]
pub use get_eventsub_subscriptions::{EventSubSubscriptions, GetEventSubSubscriptionsRequest};
#[doc(inline)]
pub use update_conduit::{UpdateConduitBody, UpdateConduitRequest};
#[doc(inline)]
pub use update_conduit_shards::{
    UpdateConduitShardsBody, UpdateConduitShardsRequest, UpdateConduitShardsResponse,
};
