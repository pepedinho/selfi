use crate::models::{Channel, Guild, Message, Presence, User};

pub trait EventHandler: Send + Sync {
    /// Called when the client is ready
    fn ready(&self, _user: User) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a message is created
    fn message_create(&self, _message: Message) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a message is updated
    fn message_update(
        &self,
        _old_message: Option<Message>,
        _new_message: Message,
    ) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a messages is deleted
    fn message_delete(
        &self,
        _channel_id: crate::utils::SnowFlake,
        _message_id: crate::utils::SnowFlake,
    ) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a guild is created (bot joined)
    fn guild_create(&self, _guild: Guild) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a guild is deleted (bot left)
    fn guild_delete(&self, _guild: Guild) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a channel is created
    fn channel_create(&self, _channel: Channel) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Called when a channel is deleted
    fn channel_delete(&self, _channel: Channel) -> impl Future<Output = ()> + Send {
        async {}
    }

    fn presence_update(&self, _presence: Presence) -> impl Future<Output = ()> + Send {
        async {}
    }
}
