//! The start page (`/`), the public lessons (`/learn`) and the permanent device set-up page
//! (`/setup`).
//!
//! The start page explains what MineDefender is and what the visitor gets from it, in the
//! visitor's own terms: a `?for=` word picks the wording ([`Persona`]), a logged-in user is
//! greeted and shown the one next step that applies to them ([`NextStep`]), and a small
//! script lists what the visitor's own browser discloses to any page. That script only
//! reads `navigator`, `screen` and `Intl` and writes into the page: nothing is sent to the
//! portal and nothing is stored (R116: nothing is gathered before login and activation).
//!
//! Hard rule 4 / R24 hold as in [`crate::views`]: the proxy password appears only on the
//! audited "show again" of [`setup_page`].

use crate::content::Content;
use crate::store::{Container, Plan, User};
use crate::views::{gate_footer, layout, plan_card, proxy_block};
use crate::SignupMode;
use maud::{html, Markup, PreEscaped};
use serde_json::Value;

/// The lessons shown on `/learn`: the same static file the LocalDefender serves to the
/// dashboard (`md-localdefender/assets/lessons.json`), embedded so the portal can show it
/// to someone who has no container yet.
pub const LESSONS_JSON: &str = include_str!("../../md-localdefender/assets/lessons.json");

/// Styles of the three pages, appended to the layout's stylesheet.
pub const CSS: &str = r#"
.start-hero{background:radial-gradient(120% 140% at 0% 0%,#12806a 0%,#0b5d4b 45%,#083f35 100%);color:#fff;border-radius:16px;padding:3rem 2.4rem;margin-bottom:1.6rem;position:relative;overflow:hidden}
.start-hero:after{content:"";position:absolute;right:-6rem;top:-6rem;width:22rem;height:22rem;border-radius:50%;background:rgba(255,255,255,.07)}
.start-hero .kicker{text-transform:uppercase;letter-spacing:.12em;font-size:.8rem;opacity:.85;margin:0 0 .6rem}
.start-hero h1{color:#fff;font-size:2.6rem;line-height:1.15;margin:0 0 .8rem;max-width:40rem}
.start-hero .lead{font-size:1.15rem;max-width:42rem;margin:0 0 1.4rem;opacity:.95}
.start-hero .btn{background:#fff;color:var(--brand);font-weight:600;margin:0 .5rem .5rem 0;position:relative;z-index:1}
.start-hero .btn.ghost{background:transparent;color:#fff;border:1px solid rgba(255,255,255,.6)}
.start-hero .fine{font-size:.9rem;opacity:.85;margin:.6rem 0 0;max-width:42rem}
.chips{display:flex;flex-wrap:wrap;gap:.5rem;align-items:center;margin:0 0 1.6rem}
.chips .q{font-weight:600;margin-right:.3rem}
.chip{display:inline-block;padding:.35rem .9rem;border-radius:999px;border:1px solid var(--line);background:#fff;color:var(--ink);text-decoration:none}
.chip:hover{border-color:var(--brand)}.chip.sel{background:var(--brand);border-color:var(--brand);color:#fff}
.band{background:#fff;border:1px solid var(--line);border-radius:14px;padding:1.6rem;margin-bottom:1.6rem}
.band h2{margin-top:0}.band.dark{background:#10261f;border-color:#10261f;color:#e7f3ef}.band.dark h2{color:#fff}.band.dark .muted{color:#a9c6bd}
.band.dark dl.kv dt{color:#8fd3bf}.band.dark dl.kv dd{font-family:ui-monospace,Menlo,Consolas,monospace;font-size:.9rem;word-break:break-word}
.trio{display:grid;grid-template-columns:repeat(auto-fit,minmax(15rem,1fr));gap:1.2rem}
.trio .n{display:inline-flex;align-items:center;justify-content:center;width:2.2rem;height:2.2rem;border-radius:50%;background:var(--brand);color:#fff;font-weight:700;margin-bottom:.5rem}
.trio h3,.benefit h3{margin:.2rem 0 .3rem;font-size:1.05rem}.trio p,.benefit p{margin:0;color:var(--muted)}
.benefits{display:grid;grid-template-columns:repeat(auto-fit,minmax(14rem,1fr));gap:1rem;margin-bottom:1.6rem}
.benefit{background:#fff;border:1px solid var(--line);border-radius:14px;padding:1.2rem}.benefit.first{border-color:var(--brand);box-shadow:0 0 0 2px rgba(11,93,75,.12)}
.benefit svg{width:2rem;height:2rem;stroke:var(--brand);fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
ul.never{list-style:none;padding:0;margin:0;display:grid;grid-template-columns:repeat(auto-fit,minmax(16rem,1fr));gap:.6rem 1.4rem}
ul.never li{padding-left:1.6rem;position:relative}ul.never li:before{content:"✕";position:absolute;left:0;color:var(--warn);font-weight:700}
.progress{display:flex;flex-wrap:wrap;gap:.5rem;margin:.4rem 0 1rem}.progress span{padding:.25rem .8rem;border-radius:999px;background:#e5e8eb;font-size:.9rem}
.progress span.done{background:#e8f5e9;color:var(--ok)}.progress span.cur{background:var(--brand);color:#fff}
.lesson{background:#fff;border:1px solid var(--line);border-radius:14px;padding:1.2rem 1.4rem;margin-bottom:1rem}.lesson h2{margin:0 0 .4rem}
@media (max-width:40rem){.start-hero{padding:2rem 1.3rem}.start-hero h1{font-size:1.9rem}}
"#;

/// Lists what the visitor's browser discloses to any page. Reads only; sends and stores nothing.
const REVEAL_JS: &str = r#"
(function(){var box=document.getElementById('reveal');if(!box)return;var dl=box.querySelector('dl');if(!dl)return;
var n=navigator,tz='';try{tz=Intl.DateTimeFormat().resolvedOptions().timeZone||''}catch(e){}
var rows=[['Browser and system',n.userAgent||'hidden'],['Languages',(n.languages&&n.languages.length?n.languages.join(', '):n.language)||'hidden'],
['Time zone',tz||'hidden'],['Screen',screen.width+' x '+screen.height+' pixels'],['Processor threads',n.hardwareConcurrency||'hidden'],
['Touch screen',n.maxTouchPoints>0?'yes':'no']];
dl.textContent='';rows.forEach(function(r){var dt=document.createElement('dt');dt.textContent=r[0];var dd=document.createElement('dd');dd.textContent=String(r[1]);dl.appendChild(dt);dl.appendChild(dd);});
var nojs=box.querySelector('.nojs');if(nojs)nojs.hidden=true;})();
"#;

const ICON_EYE: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/></svg>"#;
const ICON_BOOK: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z"/><path d="M4 21V5"/><path d="M9 8h6"/></svg>"#;
const ICON_SWITCH: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><rect x="2" y="7" width="20" height="10" rx="5"/><circle cx="16" cy="12" r="3"/></svg>"#;
const ICON_HOME: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 11l9-8 9 8"/><path d="M5 10v10h14V10"/><path d="M10 20v-6h4v6"/></svg>"#;

/// Who the start page is worded for (`/?for=<slug>`); unknown words fall back to `General`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Persona {
    /// No choice made.
    General,
    /// Someone looking after a household's devices.
    Family,
    /// Someone who already takes privacy measures.
    Privacy,
    /// Someone who wants to see what is known about them.
    Curious,
}

impl Persona {
    /// The three choices offered as chips.
    pub const CHOICES: [Persona; 3] = [Persona::Family, Persona::Privacy, Persona::Curious];

    /// Parse the `for` query word.
    pub fn parse(word: Option<&str>) -> Self {
        match word.map(str::trim) {
            Some("family") => Persona::Family,
            Some("privacy") => Persona::Privacy,
            Some("curious") => Persona::Curious,
            _ => Persona::General,
        }
    }

    /// The `?for=` word and the `for:` content variant.
    pub fn slug(self) -> &'static str {
        match self {
            Persona::General => "",
            Persona::Family => "family",
            Persona::Privacy => "privacy",
            Persona::Curious => "curious",
        }
    }

    fn chip(self) -> &'static str {
        match self {
            Persona::General => "Everyone",
            Persona::Family => "I look after my family's devices",
            Persona::Privacy => "I already guard my privacy",
            Persona::Curious => "I'm curious what is known about me",
        }
    }

    /// Every wording, general first.
    const ALL: [Persona; 4] = [Persona::General, Persona::Family, Persona::Privacy, Persona::Curious];

    fn headline(self) -> &'static str {
        match self {
            Persona::General => "Own your data footprint",
            Persona::Family => "See what your family's devices tell the internet",
            Persona::Privacy => "Check for yourself who your devices talk to",
            Persona::Curious => "Find out what the internet already knows about you",
        }
    }

    fn lead(self) -> &'static str {
        match self {
            Persona::General => "Every app and website your devices open leaves a trail: which servers were contacted, when, and how much data moved. Companies you have never heard of collect that trail. MineDefender shows you your own, and puts the switches in your hands.",
            Persona::Family => "Phones, tablets, consoles and smart TVs talk to hundreds of servers a day, most of them unseen. MineDefender shows you which ones, for every device you point at it, and lets you decide which kinds of connection are allowed.",
            Persona::Privacy => "You already block ads and trackers. MineDefender gives you the evidence: a record, kept in a container that is yours, of every host your devices reach. Metadata only, and no TLS interception, ever.",
            Persona::Curious => "Without reading a single message, a tracker can work out your routines from connection timing and destinations alone. MineDefender shows you the same picture a tracker would build: about you, for you.",
        }
    }

    /// Index (0..4) of the benefit shown first and highlighted.
    fn first_benefit(self) -> usize {
        match self {
            Persona::General | Persona::Curious => 0,
            Persona::Privacy => 3,
            Persona::Family => 2,
        }
    }
}

/// The one next step that applies to whoever is looking at the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextStep {
    /// Not logged in.
    Visitor,
    /// Logged in, no active subscription.
    ChoosePlan,
    /// Hosted plan paid, container not created yet.
    Activate,
    /// A LocalDefender plan is active and there is no hosted container.
    AwaitingBox,
    /// Container exists, onboarding not finished.
    Onboarding,
    /// Container exists and onboarding is finished.
    Dashboard,
}

impl NextStep {
    /// Every stage, for validating `state:` content variants.
    pub const ALL: [NextStep; 6] =
        [NextStep::Visitor, NextStep::ChoosePlan, NextStep::Activate, NextStep::AwaitingBox, NextStep::Onboarding, NextStep::Dashboard];

    /// The `state:` content variant of this stage.
    pub fn slug(self) -> &'static str {
        match self {
            NextStep::Visitor => "visitor",
            NextStep::ChoosePlan => "member",
            NextStep::Activate => "paid",
            NextStep::AwaitingBox => "awaiting",
            NextStep::Onboarding => "onboarding",
            NextStep::Dashboard => "active",
        }
    }

    /// How many of the four stages (account, plan, container, device) are complete.
    fn done(self) -> usize {
        match self {
            NextStep::Visitor => 0,
            NextStep::ChoosePlan => 1,
            NextStep::Activate | NextStep::AwaitingBox => 2,
            NextStep::Onboarding => 3,
            NextStep::Dashboard => 4,
        }
    }

    fn sentence(self) -> &'static str {
        match self {
            NextStep::Visitor => "",
            NextStep::ChoosePlan => "You have an account. Choose a plan to get your own hosted container; nothing is collected about you until you have one and switch it on.",
            NextStep::Activate => "Your plan is paid. Create your hosted container to receive your private proxy settings.",
            NextStep::AwaitingBox => "Your LocalDefender plan is active. Your account page shows what happens when the box arrives.",
            NextStep::Onboarding => "Your container is ready. Point a browser, phone or laptop at it to start seeing your own footprint.",
            NextStep::Dashboard => "You are set up. Your dashboard shows your connections, your switches and what a tracker would see.",
        }
    }

    fn buttons(self) -> Markup {
        html! {
            @match self {
                NextStep::Visitor => { a.btn href="/signup" { "Get started" } a.btn.ghost href="/login" { "Log in" } a.btn.ghost href="/learn" { "Learn first" } }
                NextStep::ChoosePlan => { a.btn href="#plans" { "Choose a plan" } a.btn.ghost href="/learn" { "Read the lessons" } }
                NextStep::Activate => { a.btn href="/activate" { "Create my hosted LocalDefender" } a.btn.ghost href="/learn" { "Read the lessons" } }
                NextStep::AwaitingBox => { a.btn href="/account" { "Open your account" } a.btn.ghost href="/learn" { "Read the lessons" } }
                NextStep::Onboarding => { a.btn href="/onboarding" { "Set up your first device" } a.btn.ghost href="/learn" { "Read the lessons" } }
                NextStep::Dashboard => { a.btn href="/app" { "Open your dashboard" } a.btn.ghost href="/my" { "Set up another device" } }
            }
        }
    }
}

/// Built-in kicker of the start page for a logged-in person.
const KICKER_LOGGED_IN: &str = "Welcome back, {first_name}";
/// Built-in kicker of the start page for a visitor.
const KICKER_VISITOR: &str = "MineDefender · your data, your switches";

/// The slots whose built-in text is not one string: what each shows for a content `variant`
/// when the variant selects one wording (for the editor). `None` when it does not.
pub fn builtin_for_variant(slot: &str, variant: &str) -> Option<String> {
    let persona = || match variant.strip_prefix("for:") {
        Some(a) => Some(Persona::parse(Some(a))).filter(|p| *p != Persona::General),
        None => (variant == "default").then_some(Persona::General),
    };
    match slot {
        "START-HERO-HEADLINE" => persona().map(|p| p.headline().to_owned()),
        "START-HERO-LEAD" => persona().map(|p| p.lead().to_owned()),
        "START-HERO-KICKER" => match variant {
            "state:visitor" => Some(KICKER_VISITOR.to_owned()),
            v if v.starts_with("state:") || v.starts_with("user:") => Some(KICKER_LOGGED_IN.to_owned()),
            _ => None,
        },
        "NEXT-STEP-BODY" => NextStep::ALL.iter().find(|n| variant.strip_prefix("state:") == Some(n.slug())).map(|n| n.sentence().to_owned()),
        _ => None,
    }
}

/// Every wording of a slot whose built-in text varies, labelled by who sees it.
pub fn builtin_variants(slot: &str) -> Vec<(String, String)> {
    let persona_label = |p: Persona| if p == Persona::General { "everyone (default)".to_owned() } else { format!("for:{}", p.slug()) };
    match slot {
        "START-HERO-HEADLINE" => Persona::ALL.iter().map(|p| (persona_label(*p), p.headline().to_owned())).collect(),
        "START-HERO-LEAD" => Persona::ALL.iter().map(|p| (persona_label(*p), p.lead().to_owned())).collect(),
        "START-HERO-KICKER" => vec![("a visitor (state:visitor)".to_owned(), KICKER_VISITOR.to_owned()), ("a logged-in person (any other state:)".to_owned(), KICKER_LOGGED_IN.to_owned())],
        "NEXT-STEP-BODY" => NextStep::ALL.iter().map(|n| (format!("state:{}", n.slug()), n.sentence().to_owned())).collect(),
        _ => Vec::new(),
    }
}

fn progress(next: NextStep) -> Markup {
    let done = next.done();
    let stages = ["1 · Account", "2 · Plan", "3 · Your container", "4 · Your first device"];
    html! {
        div.progress {
            @for (i, label) in stages.iter().enumerate() {
                span class=(if i < done { "done" } else if i == done { "cur" } else { "" }) { (label) @if i < done { " ✓" } }
            }
        }
    }
}

/// The "your next step" panel for a logged-in user; nothing for a visitor.
pub fn next_step_panel(next: NextStep, c: &Content) -> Markup {
    html! {
        @if next != NextStep::Visitor {
            section.band {
                h2 { "Your next step" }
                (progress(next))
                p { (c.line("NEXT-STEP-BODY", next.sentence())) }
            }
        }
    }
}

fn benefits(persona: Persona, c: &Content) -> Markup {
    let all = [ICON_EYE, ICON_BOOK, ICON_SWITCH, ICON_HOME];
    let first = persona.first_benefit();
    let order = std::iter::once(first).chain((0..all.len()).filter(move |i| *i != first));
    html! {
        div.benefits {
            @for i in order {
                div class=(if i == first { "benefit first" } else { "benefit" }) {
                    (PreEscaped(all[i]))
                    h3 { (c.slot_line(&format!("START-BENEFIT-{}-TITLE", i + 1))) }
                    p { (c.slot_line(&format!("START-BENEFIT-{}-BODY", i + 1))) }
                }
            }
        }
    }
}

/// `/` — the start page: what MineDefender is and what the visitor gets, then the plans.
pub fn start_page(
    plans: &[Plan],
    user: Option<&User>,
    csrf: Option<&str>,
    mode: SignupMode,
    persona: Persona,
    next: NextStep,
    c: &Content,
) -> Markup {
    layout(
        "Own your data footprint",
        user,
        csrf,
        html! {
            section.start-hero {
                p.kicker {
                    (c.line("START-HERO-KICKER", if user.is_some() { KICKER_LOGGED_IN } else { KICKER_VISITOR }))
                }
                h1 { (c.line("START-HERO-HEADLINE", persona.headline())) }
                p.lead { (c.line("START-HERO-LEAD", persona.lead())) }
                (next.buttons())
                p.fine { "Connection metadata only. MineDefender never looks inside your traffic: no TLS interception, ever (R4). Nothing is collected until you switch it on (R41)." }
            }

            (next_step_panel(next, c))

            @if user.is_none() {
                div.chips {
                    span.q { "What brings you here?" }
                    @for p in Persona::CHOICES {
                        a class=(if p == persona { "chip sel" } else { "chip" }) href=(format!("/?for={}", p.slug())) { (p.chip()) }
                    }
                    @if persona != Persona::General { a.chip href="/" { "Show the general page" } }
                }
            }

            section.band.dark id="reveal" {
                h2 { (c.slot_line("START-REVEAL-TITLE")) }
                p.muted { (c.slot_line("START-REVEAL-INTRO")) }
                p.muted { "They were read by a script in your own browser to show you; this page did not send them anywhere or store them." }
                dl.kv {}
                p.nojs.muted { "Scripts are off in your browser, so there is nothing to show here. That is itself a privacy choice." }
                p.muted { (c.slot_line("START-REVEAL-OUTRO")) }
                script { (PreEscaped(REVEAL_JS)) }
            }

            section.band id="how" {
                h2 { (c.slot_line("START-HOW-TITLE")) }
                div.trio {
                    div { span.n { "1" } h3 { (c.slot_line("START-HOW-1-TITLE")) } p { (c.slot_line("START-HOW-1-BODY")) } }
                    div { span.n { "2" } h3 { (c.slot_line("START-HOW-2-TITLE")) } p { (c.slot_line("START-HOW-2-BODY")) } }
                    div { span.n { "3" } h3 { (c.slot_line("START-HOW-3-TITLE")) } p { (c.slot_line("START-HOW-3-BODY")) } }
                }
            }

            h2 { (c.slot_line("START-BENEFITS-TITLE")) }
            (benefits(persona, c))

            section.band {
                h2 { "What MineDefender never does" }
                ul.never {
                    li { "Read inside your traffic or install a certificate on your devices." }
                    li { "Collect anything before you are logged in, activated and have switched it on." }
                    li { "Sell your data on the hosted plan." }
                    li { "Keep the hosted copy after you move home to a LocalDefender." }
                }
            }

            h2 id="plans" { (c.slot_line("START-PLANS-TITLE")) }
            div.cards { @for p in plans { (plan_card(p, user.is_some())) } }
            (gate_footer(mode))
        },
    )
}

/// `/learn` — the lessons, for anyone.
pub fn learn_page(user: Option<&User>, csrf: Option<&str>, lessons: &Value, c: &Content) -> Markup {
    let list = lessons.get("lessons").and_then(Value::as_array).cloned().unwrap_or_default();
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
    layout(
        "Learn",
        user,
        csrf,
        html! {
            h1 { (c.slot_line("LEARN-TITLE")) }
            p.muted { (c.slot_line("LEARN-INTRO")) }
            @if list.is_empty() { p.err { "Lessons unavailable right now." } }
            @for l in &list {
                article.lesson {
                    h2 {
                        (l.get("id").and_then(Value::as_u64).unwrap_or(0)) ". " (text(l, "title"))
                        @if text(l, "counsel_review") == "pending" { span.tag { "counsel review pending" } }
                    }
                    p { (text(l, "body")) }
                }
            }
            @if user.is_none() { p { a.btn href="/signup" { "Get started" } " " a.btn.secondary href="/" { "Back to the start page" } } }
            @else { p { a.btn.secondary href="/" { "Back to the start page" } } }
        },
    )
}

/// Where to type the proxy settings, per system and browser. Shared by onboarding step 1
/// and [`setup_page`].
pub fn device_instructions() -> Markup {
    html! {
        h2 { "Where to type it" }
        details { summary { "macOS" } p { "System Settings → Network → your connection → Details… → Proxies. Turn on \"Web proxy (HTTP)\" and \"Secure web proxy (HTTPS)\", enter the host and port, tick \"Proxy server requires password\" and enter the username and password." } }
        details { summary { "Windows" } p { "Settings → Network & internet → Proxy → Manual proxy setup → On. Enter the host as the address and the port. Windows asks for the username and password on the first connection." } }
        details { summary { "iPhone / iPad" } p { "Settings → Wi-Fi → the (i) next to your network → Configure Proxy → Manual. Enter Server and Port, turn Authentication on, enter the username and password." } }
        details { summary { "Android" } p { "Settings → Wi-Fi → long-press your network → Modify → Advanced options → Proxy: Manual. Enter the hostname and port; the browser asks for the username and password." } }
        details { summary { "Firefox (this browser only)" } p { "Settings → General → Network Settings → Settings… → Manual proxy configuration. Enter the host and port under HTTP Proxy and tick \"Also use this proxy for HTTPS\". Firefox asks for the username and password on the first page you open." } }
        details { summary { "Chrome, Edge and Safari" } p { "These browsers use the system proxy. Follow the macOS or Windows steps above; the browser then asks for the username and password." } }
        details { summary { "Linux / command line" } p { "Export " code { "https_proxy=http://USERNAME:PASSWORD@HOST:PORT" } " (and " code { "http_proxy" } ") in the shell, or set the same in your desktop's network proxy settings." } }
        p.muted { "On a phone the proxy applies to that Wi-Fi network only, not to mobile data, and some apps ignore it. To stop using MineDefender on a device, turn the proxy setting off again." }
        p.muted { "The proxy only ever sees which host you connect to, when, and how many bytes move; it never reads inside the connection (R4, R21)." }
    }
}

/// `/setup` — the proxy settings and the per-device instructions, always reachable once a
/// container exists. The password only after the audited "show again".
pub fn setup_page(user: &User, csrf: &str, c: &Container, revealed_password: Option<&str>, content: &Content) -> Markup {
    layout(
        "Set up a device",
        Some(user),
        Some(csrf),
        html! {
            h1 { "Set up a device" }
            p { (content.slot_line("SETUP-INTRO")) }
            div.panel {
                h2 { "Your proxy settings" }
                (proxy_block(c, revealed_password))
                @if revealed_password.is_some() {
                    div.notice { "The password is shown again just this once; this reveal was recorded in your account's audit trail." }
                } @else {
                    p.muted { "The password was shown once at activation." }
                    form.inline method="post" action="/setup/reveal" {
                        input type="hidden" name="csrf" value=(csrf);
                        button.btn.secondary.small type="submit" { "Show the password again (audited)" }
                    }
                }
                (device_instructions())
            }
            div.panel {
                h2 { "Then check it works" }
                p { "Open any web page on the device. The first request is refused on purpose: every kind of connection starts switched off. It then appears on your dashboard, where you allow it." }
                p { a.btn href="/app" { "Open your dashboard" } " " a.btn.secondary href="/learn" { "Read the lessons" } }
            }
        },
    )
}
