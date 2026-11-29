//! No-op telemetry compatibility layer.
//!
//! Aaykra does not collect or send telemetry. This crate keeps the upstream
//! call sites compiling by accepting events and discarding them locally.
use futures::channel::mpsc;
pub use serde_json;
pub use telemetry_events::FlexibleEvent as Event;

/// Macro used by upstream call sites. The event is constructed and discarded.
#[macro_export]
macro_rules! event {
    ($name:expr) => {{
        let event = $crate::Event {
            event_type: $name.to_string(),
            event_properties: std::collections::HashMap::new(),
        };
        $crate::send_event(event);
    }};
    ($name:expr, $($key:ident $(= $value:expr)?),+ $(,)?) => {{
        let event = $crate::Event {
            event_type: $name.to_string(),
            event_properties: std::collections::HashMap::from([
                $(
                    (stringify!($key).to_string(),
                        $crate::serde_json::value::to_value(&$crate::serialize_property!($key $(= $value)?))
                            .unwrap_or_else(|_| $crate::serde_json::to_value(&()).unwrap())
                    ),
                )+
            ]),
        };
        $crate::send_event(event);
    }};
}

#[macro_export]
macro_rules! serialize_property {
    ($key:ident) => {
        $key
    };
    ($key:ident = $value:expr) => {
        $value
    };
}

pub fn send_event(_event: Event) {}

pub fn init(_tx: mpsc::UnboundedSender<Event>) {}
