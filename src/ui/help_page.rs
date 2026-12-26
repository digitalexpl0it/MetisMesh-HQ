//! In-app Help — operator desk guide + shareable radio-user signup steps.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dioxus::prelude::*;

use super::icons::{Icon, IconName};
use super::state;
use super::widgets::{Button, ButtonKind, PageHeading};
use crate::secrets::{CHANNEL_NAME, NET_CHANNEL_NAME};

#[derive(Clone, Copy, PartialEq, Eq)]
struct HelpTopic {
    id: &'static str,
    label: &'static str,
}

const TOPICS: &[HelpTopic] = &[
    HelpTopic {
        id: "help-what",
        label: "What HQ is",
    },
    HelpTopic {
        id: "help-radio-users",
        label: "For radio users",
    },
    HelpTopic {
        id: "help-connect",
        label: "Connect companion",
    },
    HelpTopic {
        id: "help-enroll",
        label: "Enrollment desk",
    },
    HelpTopic {
        id: "help-channels",
        label: "Channels",
    },
    HelpTopic {
        id: "help-messages",
        label: "Messages & Inbox",
    },
    HelpTopic {
        id: "help-live-rx",
        label: "Live RX check",
    },
    HelpTopic {
        id: "help-map",
        label: "Map, Tracker, Infra",
    },
    HelpTopic {
        id: "help-weather",
        label: "Weather & alerts",
    },
    HelpTopic {
        id: "help-local-api",
        label: "Local API",
    },
    HelpTopic {
        id: "help-cli-flasher",
        label: "CLI & Flasher",
    },
    HelpTopic {
        id: "help-guides",
        label: "Guides",
    },
    HelpTopic {
        id: "help-backup",
        label: "Backup",
    },
    HelpTopic {
        id: "help-offline",
        label: "Offline runbook",
    },
];

fn sanitize_help_id(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

fn scroll_help_section(id: &str) {
    let safe = sanitize_help_id(id);
    if safe.is_empty() {
        return;
    }
    // Instant scroll on the shared main pane (smooth + click-lock froze the TOC).
    let _ = document::eval(&format!(
        r#"const el = document.getElementById('{safe}');
const scroller = document.querySelector('.hq-main');
if (el && scroller) {{
  const top =
    el.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
  scroller.scrollTop = Math.max(0, top - 12);
}} else if (el) {{
  el.scrollIntoView({{ behavior: 'instant', block: 'start' }});
}}"#
    ));
}

fn help_topic_ids_js() -> String {
    TOPICS
        .iter()
        .map(|t| format!("\"{}\"", t.id))
        .collect::<Vec<_>>()
        .join(",")
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// One-shot probe: which Help section is under the reading marker in `.hq-main`.
async fn probe_help_active_section() -> Option<&'static str> {
    let ids = help_topic_ids_js();
    let js = format!(
        r#"(function() {{
  const ids = [{ids}];
  const scroller = document.querySelector('.hq-main');
  if (!scroller || !document.querySelector('.help-page')) return '';
  const scrollTop = scroller.scrollTop;
  const maxScroll = Math.max(0, scroller.scrollHeight - scroller.clientHeight);
  if (scrollTop <= 8) return ids[0];
  const origin = scroller.getBoundingClientRect().top;
  const viewH = scroller.clientHeight;
  // Do not hard-pin the last id near max scroll — short trailing sections
  // (CLI, Backup) were skipped. Deepen the marker as we approach the end
  // so each section can still win in order.
  const remain = maxScroll - scrollTop;
  let markerY = Math.min(120, Math.max(72, viewH * 0.2));
  if (remain < viewH) {{
    markerY = Math.min(viewH * 0.72, Math.max(markerY, viewH - remain * 0.85));
  }}
  const marker = origin + markerY;
  let best = ids[0];
  for (let i = 0; i < ids.length; i++) {{
    const el = document.getElementById(ids[i]);
    if (!el) continue;
    if (el.getBoundingClientRect().top <= marker) best = ids[i];
  }}
  return best;
}})()"#
    );
    let result = document::eval(&format!("return {js};")).await.ok()?;
    let id = match result {
        serde_json::Value::String(s) if !s.is_empty() => s,
        _ => return None,
    };
    TOPICS.iter().find(|t| t.id == id).map(|t| t.id)
}

#[component]
pub fn HelpPage() -> Element {
    let mut active = use_signal(|| TOPICS[0].id);
    // After a TOC click, hold the highlight briefly while scroll settles.
    let mut hold_until_ms = use_signal(|| 0u128);
    let alive = use_hook(|| Arc::new(AtomicBool::new(true)));
    {
        let alive = alive.clone();
        use_drop(move || {
            alive.store(false, Ordering::SeqCst);
        });
    }
    {
        let alive = alive.clone();
        let mut active_spy = active;
        let hold_until_ms = hold_until_ms;
        let mut started = use_signal(|| false);
        if !started() {
            started.set(true);
            spawn(async move {
                tokio::time::sleep(Duration::from_millis(50)).await;
                while alive.load(Ordering::SeqCst) {
                    if now_ms() >= hold_until_ms() {
                        if let Some(id) = probe_help_active_section().await {
                            if active_spy() != id {
                                active_spy.set(id);
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            });
        }
    }
    let info_name = state()
        .db
        .info_channel_name()
        .unwrap_or_else(|_| CHANNEL_NAME.into());
    let net_name = state()
        .db
        .net_channel_name()
        .unwrap_or_else(|_| NET_CHANNEL_NAME.into());
    rsx! {
        div { class: "mx-auto flex w-full max-w-5xl flex-col gap-4",
            PageHeading { icon: IconName::Help, title: "Help".to_string(),
                "How to run this headquarters and how radio users join your channels. Share the radio-user section with volunteers. Channel names below match Settings → Private channels."
            }
            div { class: "help-page",
                nav { class: "help-toc", aria_label: "Help topics",
                    p { class: "help-toc-title", "Topics" }
                    div { class: "help-toc-list",
                        for topic in TOPICS.iter().copied() {
                            {
                                let id = topic.id;
                                let is_active = active() == id;
                                rsx! {
                                    button {
                                        key: "{id}",
                                        r#type: "button",
                                        class: if is_active {
                                            "help-toc-item help-toc-item-active"
                                        } else {
                                            "help-toc-item"
                                        },
                                        onclick: move |_| {
                                            active.set(id);
                                            hold_until_ms.set(now_ms() + 450);
                                            scroll_help_section(id);
                                        },
                                        "{topic.label}"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "help-articles",
                    section { id: "help-what", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Dashboard, size: 16 }
                            "What HQ is"
                        }
                        p { "Metis Mesh HQ is a local app on this computer. It owns the MeshCore companion link, roster, private channel secrets, and bot — no cloud login." }
                        p { "Communities stay isolated until both headquarters later choose to link. Direct messages, the roster, and GPS tracks stay local." }
                        p { "Do not present HQ messages as FEMA, NWS, or law enforcement." }
                    }

                    section { id: "help-radio-users", class: "help-section help-section-share",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Radio, size: 16 }
                            "For radio users (share this)"
                        }
                        p { class: "help-callout",
                            "Give these steps to people with a MeshCore phone or companion. They talk to your HQ radio, not to this laptop’s UI."
                        }
                        ol { class: "help-steps",
                            li {
                                "In MeshCore, open a "
                                strong { "direct message" }
                                " to this headquarters’ companion (the radio HQ is connected to)."
                            }
                            li {
                                "Send "
                                code { "!signup" }
                                " or "
                                code { "!signup YourName" }
                                " (name optional, short). The "
                                code { "!" }
                                " marks a command — plain chat is ignored."
                            }
                            li { "Wait for an operator to Approve you in HQ Inbox. You should get a reply that you are pending, then two approval messages." }
                            li {
                                "Each approval DM names a private channel and a secret. On your radio, "
                                strong { "add those private channels" }
                                ": "
                                code { "{info_name}" }
                                " (bot / info) and "
                                code { "{net_name}" }
                                " (peer traffic)."
                            }
                            li {
                                "Send "
                                code { "!status" }
                                " anytime to check enrollment. Bot commands like "
                                code { "!weather" }
                                " work only after you are enrolled, on "
                                code { "{info_name}" }
                                " — not as a signup DM."
                            }
                        }
                        p { class: "help-muted",
                            "HQ never shows the raw secret in its message list (it shows “[secret sent]”). Read the secret from the DM on your MeshCore device."
                        }
                    }

                    section { id: "help-connect", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Bluetooth, size: 16 }
                            "Connect the companion"
                        }
                        p { "Settings → Connect. One pool supports Bluetooth, USB serial, and TCP (Wi-Fi / Ethernet companions, default port 5000)." }
                        ul { class: "help-bullets",
                            li { "Bluetooth: phone app must disconnect from that radio first; enter the six-digit companion PIN when asked. If HQ stops with Companion busy, free the radio on the phone (or other client), then Connect again — HQ will not reconnect forever while the link is held. Linux needs BlueZ (wizard Install works with apt, pacman, or dnf)." }
                            li { "USB: pick the port; sticky identity survives OS renumbering when possible. Linux: membership in dialout or uucp (log out after wizard Install)." }
                            li { "TCP: host + port; no PIN." }
                            li {
                                "Linux AppImage: host "
                                code { "webkit2gtk-4.1" }
                                " required (see About). Deb packages pull WebKit via Depends."
                            }
                            li {
                                strong { "Companion tools" }
                                " — Settings → Device → Identity: "
                                strong { "Advert zero-hop" }
                                " / "
                                strong { "Advert flood" }
                                ". Network → "
                                strong { "Discover nearby" }
                                " for zero-hop neighbor scan. Contact "
                                strong { "Advert path" }
                                " (Messages / Map) is a local path cache, not an advert send."
                            }
                        }
                        p { "Pick a "
                            strong { "primary" }
                            " companion. Enrollment secrets, bot replies, and operator DMs transmit from that radio only."
                        }
                    }

                    section { id: "help-enroll", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Inbox, size: 16 }
                            "Enrollment desk"
                        }
                        p { "Heard nodes appear on Roster automatically. They stay “heard” until they DM "
                            code { "!signup" }
                            "."
                        }
                        ul { class: "help-bullets",
                            li {
                                strong { "Inbox → Approve" }
                                " — enrolls them and queues two DMs with the "
                                code { "{info_name}" }
                                " and "
                                code { "{net_name}" }
                                " secrets."
                            }
                            li {
                                strong { "Deny" }
                                " — no secret sent. They may "
                                code { "!signup" }
                                " again later (back to pending)."
                            }
                            li {
                                strong { "Roster → Revoke" }
                                " — sets them denied, "
                                strong { "rotates both" }
                                " "
                                code { "{info_name}" }
                                " and "
                                code { "{net_name}" }
                                " secrets, and re-sends the new secrets only to nodes still enrolled."
                            }
                        }
                        p { "Approve only people you trust. Secrets never belong in screenshots or chat logs." }
                    }

                    section { id: "help-channels", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Key, size: 16 }
                            "Channels HQ controls"
                        }
                        ul { class: "help-bullets",
                            li {
                                code { "{info_name}" }
                                " — bot home: weather, quake, amber/alerts, "
                                code { "!help" }
                                ". Scheduled and operator-confirmed relays post here. Rename under Settings → Private channels."
                            }
                            li {
                                code { "{net_name}" }
                                " — peer / human private traffic. No HQ bot on this channel. Rename under Settings → Private channels."
                            }
                            li {
                                "Extra private channels — create under Settings / Roster, then "
                                strong { "Add channel" }
                                " on Roster to invite an enrolled node (sends that channel’s secret by DM)."
                            }
                        }
                        p { "A "
                            code { "!" }
                            " name on the mesh is a bot command, not a hash-channel id."
                        }
                    }

                    section { id: "help-messages", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Messages, size: 16 }
                            "Messages & Inbox"
                        }
                        ul { class: "help-bullets",
                            li {
                                strong { "Messages" }
                                " — Channels / DMs / Contacts rail. Contacts groups are "
                                strong { "Favorites" }
                                " (starred), "
                                strong { "Saved" }
                                " (added without a star), and "
                                strong { "Discovered" }
                                " (heard nodes not yet saved); enrollment invite/claim stay under nav "
                                strong { "Roster" }
                                ". Channel traffic tracks who posted this session under each channel name (collapsed by default; cleared when HQ restarts). Direct threads need a public key from a contact card (`meshcore://contact/add` or phone-app `<pubkey:type:name>`) or a synced companion contact — channel display names alone are not enough. "
                                strong { "Follow newest" }
                                " (channel/DM header, default on) always scrolls to live traffic; turn off to keep position when reading history (jump chip / New messages marker still jumps to latest). "
                                strong { "Delete" }
                                " / "
                                strong { "Select" }
                                " / "
                                strong { "Clear history" }
                                " remove messages from this HQ only (other radios keep their copies). "
                                strong { "Advert path" }
                                " / "
                                strong { "Ping" }
                                " live on DM bubbles, contact menus, and Map (not channel chat). Advert path only reads this companion’s local advert-path cache — it does not pull a route over the air. Ping needs a unicast route (direct or hop bytes) first. Channel messages you send from HQ may show "
                                strong { "Heard" }
                                " repeater pills when the companion overhears flood echoes and can match path hashes to known nodes."
                            }
                            li {
                                strong { "Inbox" }
                                " — operator queue: pending signups and held service alerts (when auto-relay is off)."
                            }
                            li {
                                strong { "Spellcheck" }
                                " — OS dictionary on channel, DM, and Broadcast compose (default on; compose is a textarea so underlines show). Linux WebKit needs hunspell dictionaries installed (e.g. hunspell-en-us). Right-click a flagged word for suggestions. Turn off under Settings → Preferences → Compose. Callsigns, "
                                code { "!weather" }
                                ", and hex may false-positive."
                            }
                        }
                        p { "Ordinary DMs live under Messages → DMs (or Contacts with a known key), not Inbox." }
                    }

                    section { id: "help-live-rx", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Radio, size: 16 }
                            "Live RX check — field matrix"
                        }
                        p {
                            "Confirm incoming mesh text appears in HQ within about two seconds "
                            strong { "without restarting" }
                            ". Canonical copy for GitHub / print: "
                            code { "docs/RADIO_LIVE_RX.md" }
                            "."
                        }
                        h4 { class: "help-subhead", "Pass criteria" }
                        ul { class: "help-bullets",
                            li { "Companion shows Connected / Companion ready." }
                            li { "Channel and DM traffic from another device lands in Messages within ~2s while HQ stays open." }
                            li { "Compose and Device CLI stay usable while messages arrive (send while receiving)." }
                        }
                        h4 { class: "help-subhead", "Matrix" }
                        table { class: "help-table",
                            thead {
                                tr {
                                    th { "Transport" }
                                    th { "Idle channel" }
                                    th { "Idle DM" }
                                    th { "Send while RX" }
                                }
                            }
                            tbody {
                                tr {
                                    td { "USB" }
                                    td { "☐" }
                                    td { "☐" }
                                    td { "☐" }
                                }
                                tr {
                                    td { "Bluetooth" }
                                    td { "☐" }
                                    td { "☐" }
                                    td { "☐" }
                                }
                                tr {
                                    td { "TCP" }
                                    td { "☐" }
                                    td { "☐" }
                                    td { "☐" }
                                }
                            }
                        }
                        h4 { class: "help-subhead", "Soak (quick)" }
                        ol { class: "help-steps",
                            li { "Leave HQ connected on one transport above." }
                            li { "From a phone / T-Deck: send ~10 short channel messages, then 2 DMs to this HQ." }
                            li { "While those arrive, send one channel message from HQ Compose and one short CLI (or Device) command." }
                            li { "All RX should show in Messages without restart; HQ send/CLI should complete." }
                        }
                        h4 { class: "help-subhead", "Optional logs" }
                        p {
                            "Run with "
                            code { "--dev" }
                            " and look for "
                            code { "sync ready" }
                            ", "
                            code { "MessagesWaiting" }
                            ", "
                            code { "msg drain cleared" }
                            " / "
                            code { "drain deferred" }
                            ", and "
                            code { "radio lock: … wait Nms" }
                            " (operator lock stalls). Soft status may show “Receiving… radio busy, retrying.” — Compose stays open."
                        }
                    }

                    section { id: "help-map", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Map, size: 16 }
                            "Map, Tracker, Infrastructure"
                        }
                        ul { class: "help-bullets",
                            li {
                                strong { "Map" }
                                " — pins from self-reported GPS (ignore 0,0). HQ site pin is separate (Settings). Pin detail "
                                strong { "Ping" }
                                " (pin detail) is status over the air when HQ already has a unicast route; beam grows HQ→target (via hop pins when known). "
                                strong { "Advert path" }
                                " reads the companion path cache first when Ping is hidden. Trace (tracked/claimed, toolbar) is the map path highlight. Traffic overlay weights overheard edges in the time window (passive). "
                                strong { "Live Stream" }
                                " (toolbar) animates overheard packet paths hop-by-hop from a session-only RAM buffer (always collected while a companion is connected; cleared when HQ exits). Live only follows the tip; uncheck to scrub/replay."
                            }
                            li {
                                strong { "Tracker" }
                                " — operator whitelist of nodes expected to share location; trails stay local."
                            }
                            li {
                                strong { "Infrastructure" }
                                " — Claimed vs Claim tabs; verify admin over LoRa through the primary companion. Status refresh + Settings mirror the MeshCore app (position, clock, ACL, passwords, regions, TX). Claimed nodes are not pool companions."
                            }
                            li {
                                strong { "Overview → Repeaters" }
                                " — appears once infrastructure is claimed. Fleet tiles, card grid, and a Details for dropdown for KPIs/charts from LoRa status samples (sparse probes). Detail charts use a 15m–7d window; Battery and Queue tiles can switch Chart / Gauge / Numeric. Star KPI tiles to pin them first (saved preference). Charts hide hard-gate / Hampel outliers for scale; latest tile values stay raw. Refresh all / Refresh node on the page; auto-probe interval, sweep size, sample cap, and status purge under Settings → Preferences → Claimed infrastructure."
                            }
                        }
                    }

                    section { id: "help-weather", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Weather, size: 16 }
                            "Weather & alerts"
                        }
                        p {
                            "Enrolled nodes use bot commands on "
                            code { "{info_name}" }
                            " ("
                            code { "!weather" }
                            ", "
                            code { "!quake" }
                            ", "
                            code { "!amber" }
                            ", "
                            code { "!alert" }
                            "). Settings → Services configures ZIP schedules, NWS / Amber polls, MQTT or Ecowitt stations, and auto-relay vs Inbox confirm. For Home Assistant / scripts, see "
                            strong { "Local API" }
                            " below."
                        }
                        p { "Label source and time. Mesh text stays plain — never treat it as an official agency product." }
                    }

                    section { id: "help-local-api", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Settings, size: 16 }
                            "Local API"
                        }
                        p {
                            "Opt-in read-only JSON (API v2) under Settings → Services → "
                            strong { "Local API" }
                            ". Default "
                            code { "127.0.0.1:8787" }
                            " with path prefix "
                            code { "/api/v1" }
                            ". Bearer token required on data routes ("
                            code { "/health" }
                            ", status, nodes, chat, infra, …). "
                            code { "/docs" }
                            " and "
                            code { "/openapi.json" }
                            " are open without a token so the browser can load the try-it UI (stored as "
                            code { "data/local-api.token" }
                            ", mode 0600)."
                        }
                        p {
                            strong { "Readable: " }
                            "status, roster, channels metadata, channel/DM message history, claimed infra + samples, "
                            code { "/stats" }
                            " / "
                            code { "/metrics" }
                            ". "
                            strong { "Never exposed: " }
                            "channel secrets, keyring, Compose/send, enroll/approve/deny, radio CLI, or GPS trails. Forbidden roots return "
                            code { "403" }
                            ". Message and sample routes use a tighter per-minute heavy-route limit."
                        }
                        p { class: "help-muted",
                            "Prefer loopback. Binding to the LAN means anyone with the token can read chat and infra status on that network."
                        }
                        h4 { class: "help-subtitle", "OpenAPI / docs" }
                        p {
                            "Machine-readable spec: "
                            code { "GET /api/v1/openapi.json" }
                            ". Offline try-it UI: Settings → Local API → "
                            strong { "Open API docs" }
                            " (or "
                            code { "http://127.0.0.1:8787/api/v1/docs" }
                            ") and paste the bearer token."
                        }
                        h4 { class: "help-subtitle", "curl" }
                        pre { class: "help-pre",
                            {"TOKEN=…   # paste from Settings → Local API → Copy token\ncurl -sS -H \"Authorization: Bearer $TOKEN\" \\\n  http://127.0.0.1:8787/api/v1/health\ncurl -sS -H \"Authorization: Bearer $TOKEN\" \\\n  http://127.0.0.1:8787/api/v1/metrics\ncurl -sS -H \"Authorization: Bearer $TOKEN\" \\\n  http://127.0.0.1:8787/api/v1/channels/Public/messages?limit=20\ncurl -sS -H \"Authorization: Bearer $TOKEN\" \\\n  \"http://127.0.0.1:8787/api/v1/infra/<pubkey>/samples?limit=100\""}
                        }
                        h4 { class: "help-subtitle", "Home Assistant (REST)" }
                        p { class: "help-muted",
                            "Replace "
                            code { "YOUR_TOKEN" }
                            ". Infra sensors use the first claimed row ("
                            code { "$[0].latest…" }
                            "); adjust the JSON path if you have several claims."
                        }
                        pre { class: "help-pre",
                            {"# configuration.yaml (or a package)\nsensor:\n  - platform: rest\n    name: Metis companion state\n    resource: http://127.0.0.1:8787/api/v1/status\n    headers:\n      Authorization: Bearer YOUR_TOKEN\n    value_template: \"{{ value_json.companion.state }}\"\n    json_attributes_path: \"$.companion\"\n    json_attributes:\n      - connected_name\n      transport\n\n  - platform: rest\n    name: Metis enrolled count\n    resource: http://127.0.0.1:8787/api/v1/stats\n    headers:\n      Authorization: Bearer YOUR_TOKEN\n    value_template: \"{{ value_json.enrollment.enrolled }}\"\n\n  - platform: rest\n    name: Metis repeater battery mV\n    resource: http://127.0.0.1:8787/api/v1/infra\n    headers:\n      Authorization: Bearer YOUR_TOKEN\n    value_template: \"{{ value_json[0].latest.battery_mv }}\"\n    unit_of_measurement: mV\n\n  - platform: rest\n    name: Metis repeater noise\n    resource: http://127.0.0.1:8787/api/v1/infra\n    headers:\n      Authorization: Bearer YOUR_TOKEN\n    value_template: \"{{ value_json[0].latest.noise_floor }}\"\n    unit_of_measurement: dBm\n\n  - platform: rest\n    name: Metis repeater probed at\n    resource: http://127.0.0.1:8787/api/v1/infra\n    headers:\n      Authorization: Bearer YOUR_TOKEN\n    value_template: \"{{ value_json[0].latest.probed_at }}\""}
                        }
                        h4 { class: "help-subtitle", "Webhooks (mesh → automation)" }
                        p {
                            "Opt-in under Settings → Services → "
                            strong { "Webhooks" }
                            " (separate from Local API). Add "
                            strong { "connections" }
                            " — each has its own POST URL, Detection (kinds / channels / enrollment / optional allowed sender pubkeys / text prefix), and Payload (full event, text, command, or custom Name → Value fields with HQ tokens like "
                            code { "{{command}}" }
                            " / "
                            code { "{{text}}" }
                            "). Optional HTTP / secret headers per connection. Wizard tabs: Detection / Payload / Raw JSON. When "
                            em { "live" }
                            " mesh RX matches a connection, HQ POSTs to that connection’s URL. Channel messages you send from HQ also match (the companion does not echo your own TX). Connect-queue history is never forwarded. Text prefixes match the message body (after "
                            code { "Name:" }
                            "), so "
                            code { "#snore" }
                            " works on channel traffic. Page-level Enable, max posts/minute, POST timeout (3–60s, default 12), and optional HMAC ("
                            code { "data/webhook.hmac" }
                            ", "
                            code { "X-Metis-Signature: sha256=…" }
                            "). Use "
                            strong { "Test" }
                            " / "
                            strong { "Send test POST" }
                            " to fire a sample without mesh traffic (bypasses Enable and the rate limit). Recent deliveries stay in memory for this HQ session. Overview shows a "
                            strong { "Webhooks" }
                            " chip that opens this tab. Connections and HMAC are included in Settings → Data → Backup."
                        }
                        p { class: "help-muted",
                            "Prefer a loopback or LAN URL you control. Rate-limit posts. Mesh text is untrusted — never pass it to a shell."
                        }
                        pre { class: "help-pre",
                            {"# Example event (abridged)\n{\n  \"type\": \"message.received\",\n  \"api_version\": 1,\n  \"kind\": \"channel\",\n  \"channel\": \"METIS-INFO\",\n  \"from\": { \"enrollment\": \"enrolled\", \"name\": \"Ada\" },\n  \"text\": \"!gate open\",\n  \"body\": \"!gate open\",\n  \"rule\": { \"id\": \"bot-cmds\" }\n}\n\n# Verify HMAC (Python sketch)\n# import hmac, hashlib\n# sig = request.headers[\"X-Metis-Signature\"].removeprefix(\"sha256=\")\n# expect = hmac.new(secret, body, hashlib.sha256).hexdigest()"}
                        }
                        h4 { class: "help-subtitle", "Home Assistant (MQTT discovery)" }
                        p {
                            "Opt-in under Settings → Services → Local API → "
                            strong { "Home Assistant MQTT discovery" }
                            " (separate from Weather MQTT). HQ publishes retained discovery under your discovery prefix (default "
                            code { "homeassistant" }
                            ") and state under the state prefix (default "
                            code { "metis_mesh_hq" }
                            "). Same six entities as the REST examples: companion online/state, enrolled count, first claimed repeater battery/noise/probe time. Password file: "
                            code { "data/ha-mqtt.pass" }
                            " (0600)."
                        }
                        p { class: "help-muted",
                            "Enable the MQTT integration in Home Assistant and set its discovery prefix to match HQ. Example Mosquitto on the LAN:"
                        }
                        pre { class: "help-pre",
                            {"# mosquitto.conf (minimal LAN example)\nlistener 1883\nallow_anonymous true\n# Or set a user/password and enter them in HQ Settings.\n\n# HA → Settings → Devices & services → MQTT\n# Discovery prefix: homeassistant  (must match HQ)"}
                        }
                    }

                    section { id: "help-guides", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Book, size: 16 }
                            "Guides"
                        }
                        ul { class: "help-bullets",
                            li {
                                strong { "Guides" }
                                " — offline survival and reference packs under "
                                code { "data/guides/" }
                                " (separate from "
                                code { "metis.db" }
                                "). Install from Marketplace while online; search and read with no internet."
                            }
                            li {
                                "Bundled sample pack "
                                strong { "HQ Basics" }
                                " installs without a download. Seeded Marketplace packs (Ready.gov / FEMA sheets, Gutenberg fieldcraft/knots, unrestricted Army FMs, USDA canning, Nuclear War Survival Skills) download "
                                strong { "directly from canonical HTTPS hosts" }
                                " with sha256 checks — HQ does not host those files. Filter by category on Guides and Marketplace."
                            }
                            li {
                                "Reader shows Markdown/HTML with local images only; PDFs open in your system viewer. Export an article as "
                                strong { "Markdown" }
                                " or a simple "
                                strong { "PDF" }
                                ". Packs never enroll devices or send mesh traffic."
                            }
                            li { class: "help-muted",
                                "Community reference only — not medical or legal advice, and not FEMA, NWS, or law enforcement."
                            }
                        }
                    }

                    section { id: "help-cli-flasher", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Terminal, size: 16 }
                            "CLI & Flasher"
                        }
                        ul { class: "help-bullets",
                            li {
                                strong { "CLI" }
                                " — run MeshCore CLI on this companion or a remote repeater / room / sensor (role-aware command list). Local companion CLI needs protocol v14+ (opcode 66); older companions still handle Messages and enrollment — update firmware under Settings → Flasher. Remote repeater/room CLI is separate."
                            }
                            li {
                                strong { "RX log" }
                                " — CLI page tab that shows overheard RF frames (SNR / RSSI / route / type). Subscribes companion LogData only while that tab is open (map upload may keep LogData if enabled)."
                            }
                            li {
                                strong { "Flasher" }
                                " — sync MeshCore community firmware while online; Manage selects boards/roles; wait for "
                                strong { "Ready for outage" }
                                "; Export / Import a "
                                code { ".zip" }
                                " pack for USB sticks. USB flash shows a live percent bar and flasher log while the write runs. Flash is blocked if a checksum fails. Sync lists releases via GitHub (60 requests/hour without a token). Optional "
                                strong { "GitHub token" }
                                " under Settings → Flasher raises that limit; release pages are ETag-cached to cut repeat calls. Rate-limit errors say when to retry."
                            }
                            li {
                                strong { "LAN flash locker" }
                                " — opt-in under Settings → Flasher. HQ serves an HTTPS page (self-signed cert) so other laptops on Wi‑Fi unlock with a room PIN, download synced builds, and flash via Web Serial (Chrome/Edge): ESP SLIP "
                                code { ".bin" }
                                " and nRF Adafruit DFU "
                                code { ".zip" }
                                ". Also: Download menu (firmware / erase / OTAFIX), Enter DFU, Custom local files (not HQ-verified), and in-locker Help. Default HTTPS port "
                                code { "443" }
                                "; HTTP "
                                code { "80" }
                                " redirects. On Linux, HQ can request permission once via a system dialog (or "
                                strong { "Allow ports 80 / 443" }
                                "); after approval HQ restarts. Or use "
                                code { "8443" }
                                ". PIN hash and TLS key stay under "
                                code { "data/" }
                                " (0600). Does not flash USB plugged into the HQ box; does not expose radio, secrets, or enroll."
                            }
                            li {
                                strong { "OTAFIX / nRF bootloader" }
                                " — some repeater and room boards need the OTAFIX UF2 before Bluetooth OTA works. Sync pulls bootloader "
                                code { ".uf2" }
                                " / "
                                code { ".zip" }
                                " and erase images for selected boards; on the locker use Download or the OTAFIX banner, then drag the UF2 onto the drive (double-reset / Enter DFU). See "
                                a {
                                    href: "https://blog.meshcore.io/2026/04/06/otafix-bootloader",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "the MeshCore OTAFIX guide"
                                }
                                "."
                            }
                            li {
                                strong { "Repeater / room setup" }
                                " — after flashing those roles on the locker, use "
                                strong { "Setup repeater" }
                                " / "
                                strong { "Setup room server" }
                                " to run the USB serial CLI wizard (name, passwords, optional map coords). Claiming the node over LoRa for HQ Infra stays on the desktop app."
                            }
                        }
                    }

                    section { id: "help-backup", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Key, size: 16 }
                            "Backup"
                        }
                        p { "Settings → Data → Backup: encrypted "
                            code { ".metisbak" }
                            " (passphrase) of the database, channel secrets, and Integration extras such as "
                            code { "data/webhook.hmac" }
                            ". Prefer that over copying files by hand."
                        }
                        p {
                            "Separate "
                            strong { "Node identity kits" }
                            " ("
                            code { ".metisnode" }
                            ") back up a companion or repeater "
                            code { "prv.key" }
                            " over USB serial only — never LoRa. Use before erase/reflash; Flasher and the LAN locker prompt to back up / restore. Kits are not inside the HQ "
                            code { ".metisbak" }
                            "."
                        }
                        p { "Live files are "
                            code { "metis.db" }
                            " plus optional "
                            code { "metis.db-wal" }
                            " and "
                            code { "metis.db-shm" }
                            ". If you copy the data folder cold, include all three — or stop HQ first so SQLite can checkpoint."
                        }
                    }

                    section { id: "help-offline", class: "help-section",
                        h3 { class: "help-section-title",
                            Icon { name: IconName::Clock, size: 16 }
                            "Offline runbook — first hour without Internet"
                        }
                        p {
                            "One-page guide for church / community volunteers when the WAN is down. Keep this Help topic open on the HQ laptop (or print the screen)."
                        }

                        h4 { class: "help-subhead", "Before the outage (do this while online)" }
                        ol { class: "help-steps",
                            li { "Install Metis Mesh HQ and finish the setup wizard (Bluetooth / USB dialout / private channel names / optional flashers)." }
                            li { "Connect the MeshCore companion radio (BLE, USB, or TCP)." }
                            li {
                                strong { "Settings → Flasher → Manage firmware" }
                                ": select the boards and roles you actually own → "
                                strong { "Save & sync" }
                                ". Sync also pulls OTAFIX bootloader / erase images for selected nRF boards when the catalog lists them. For boards you may reflash later, use Settings → Data → Node identity kits (USB) before erase."
                            }
                            li {
                                "Wait until Flasher says "
                                strong { "Ready for outage" }
                                ". Optionally "
                                strong { "Check integrity" }
                                ", then "
                                strong { "Export pack" }
                                " to a "
                                code { "MetisMeshHQ-firmware-*.zip" }
                                " on a USB stick."
                            }
                            li {
                                "Optional: enable the "
                                strong { "LAN flash locker" }
                                " (Settings → Flasher) for other laptops on Wi‑Fi — room PIN over HTTPS; Web Serial needs Chrome/Edge; OTAFIX remains UF2 drag-drop."
                            }
                            li { "Leave the laptop on UPS or wall power; disable sleep while HQ is the desk radio." }
                        }

                        h4 { class: "help-subhead", "First hour offline" }
                        ol { class: "help-steps",
                            li {
                                strong { "Power" }
                                " — laptop on AC or UPS; companion radio powered. Do not let the OS sleep."
                            }
                            li {
                                strong { "Open HQ" }
                                " — start Metis Mesh HQ from the desktop / Start menu (no cloud login)."
                            }
                            li {
                                strong { "Radio" }
                                " — Settings → Connect: confirm the companion shows connected. If USB moved ports, Refresh ports and reconnect."
                            }
                            li {
                                strong { "Map" }
                                " — open Map; confirm local pins / last-heard nodes (self-reported GPS only). Optional Live Stream animates overheard paths for this session only (not saved across restarts)."
                            }
                            li {
                                strong { "Channel" }
                                " — open Messages → Channels; post a short check-in on your community channel so volunteers know HQ is live. Speakers who post are listed under the channel for this session only (collapsed by default — expand the chevron to see them). Your own channel posts may show Heard repeater pills when flood echoes resolve."
                            }
                            li {
                                strong { "Roster / Contacts" }
                                " — approve pending enrollments on nav Roster only for people you trust; secrets are never shown in the log. Messages → Contacts is Favorites / Saved / Discovered for chat. DMs need a contact card or companion contact key — not a channel display name alone."
                            }
                            li {
                                strong { "Flash only from cache" }
                                " — Settings → Flasher on the HQ machine, or the LAN locker page from a PIN session. USB flash on HQ shows a live percent bar and flasher log. Indexed flash is blocked if a file fails checksum. Custom local files on the LAN page are operator-supplied (not HQ-verified). If the locker is empty, "
                                strong { "Import pack" }
                                " and pick the USB "
                                code { ".zip" }
                                "."
                            }
                        }

                        h4 { class: "help-subhead", "What the HQ computer needs on battery / UPS" }
                        table { class: "help-table",
                            thead {
                                tr {
                                    th { "Need" }
                                    th { "Guidance" }
                                }
                            }
                            tbody {
                                tr {
                                    td { "Runtime" }
                                    td { "Size the UPS for laptop + USB radio (often 2–4 hours minimum for a desk shift)." }
                                }
                                tr {
                                    td { "Sleep" }
                                    td { "Turn off suspend/hibernate while HQ is on duty." }
                                }
                                tr {
                                    td { "Display" }
                                    td { "Dim the screen to save power; keep the window open so status stays visible." }
                                }
                                tr {
                                    td { "Network" }
                                    td { "Internet is optional once firmware is synced. Mesh traffic is radio-local." }
                                }
                                tr {
                                    td { "Heat / dust" }
                                    td { "Keep vents clear; a closed closet kills laptops on UPS." }
                                }
                            }
                        }

                        h4 { class: "help-subhead", "Do / don’t" }
                        ul { class: "help-bullets",
                            li {
                                strong { "Do" }
                                " treat HQ as the local system of record (roster, map, bot, audit log)."
                            }
                            li {
                                strong { "Do" }
                                " flash only indexed, verified firmware from this machine’s locker."
                            }
                            li {
                                strong { "Don’t" }
                                " present HQ messages as FEMA, NWS, or law enforcement."
                            }
                            li {
                                strong { "Don’t" }
                                " share channel secrets in chat or screenshots."
                            }
                        }

                        h4 { class: "help-subhead", "Where things live" }
                        p {
                            "About shows version and the data folder path ("
                            code { "~/.MetisMeshHQ" }
                            " on Linux). The live database is "
                            code { "metis.db" }
                            " plus optional "
                            code { "metis.db-wal" }
                            " / "
                            code { "metis.db-shm" }
                            " — use Settings → Backup for a consistent copy, or include all three if you copy the folder cold."
                        }
                        p {
                            "App updates: HQ checks GitHub Releases on startup and every 6 hours (Settings → Preferences → App updates; default on). A banner offers Install / Quit and update only after you confirm — never silent. Offline checks stay quiet."
                        }
                        p { class: "help-muted",
                            "This Help topic is the operator copy shipped in the app."
                        }
                        div { class: "help-actions",
                            Button {
                                kind: ButtonKind::Ghost,
                                onclick: move |_| {
                                    active.set("help-radio-users");
                                    hold_until_ms.set(now_ms() + 450);
                                    scroll_help_section("help-radio-users");
                                },
                                "Jump to radio-user steps"
                            }
                        }
                    }
                }
            }
        }
    }
}
